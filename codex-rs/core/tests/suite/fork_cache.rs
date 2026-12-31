// codeks 0057: exercise both headers and model requests on a paginated fork tree.
use std::time::Duration;

use anyhow::Result;
use codex_features::Feature;
use codex_protocol::protocol::ThreadHistoryMode;
use codex_thread_store::ForkBoundary;
use codex_thread_store::InheritedHistoryVisibility;
use codex_thread_store::PrepareForkParams;
use core_test_support::responses::ev_assistant_message;
use core_test_support::responses::ev_completed;
use core_test_support::responses::ev_function_call_with_namespace;
use core_test_support::responses::ev_response_created;
use core_test_support::responses::mount_sse_once;
use core_test_support::responses::mount_sse_once_match;
use core_test_support::responses::mount_sse_sequence;
use core_test_support::responses::sse;
use core_test_support::responses::start_mock_server;
use core_test_support::skip_if_no_network;
use core_test_support::test_codex::test_codex;
use pretty_assertions::assert_eq;
use serde_json::Value;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nested_forks_share_cache_routing_but_keep_distinct_sessions() -> Result<()> {
    skip_if_no_network!(Ok(()));
    let server = start_mock_server().await;
    let mock = mount_sse_sequence(
        &server,
        ["root", "ordinary", "attached", "ephemeral"]
            .into_iter()
            .map(|id| sse(vec![ev_assistant_message(id, "OK"), ev_completed(id)]))
            .collect(),
    )
    .await;
    let mut test = test_codex()
        .with_history_mode(ThreadHistoryMode::Paginated)
        .build_with_auto_env(&server)
        .await?;
    test.submit_text_turn("root").await?;
    let root = test.session_configured.session_id.to_string();
    let mut parent = test.session_configured.thread_id;
    for (name, attached, ephemeral) in [
        ("ordinary", false, false),
        ("attached", true, false),
        ("ephemeral", false, true),
    ] {
        test.codex.flush_rollout().await?;
        let prepared = test
            .thread_store
            .prepare_fork(PrepareForkParams {
                thread_id: parent,
                boundary: ForkBoundary::Latest,
            })
            .await?;
        let mut options = test.start_thread_options().await;
        options.attached_thread = attached;
        options.config.ephemeral = ephemeral;
        let child = test
            .thread_manager
            .fork_prepared_thread(options, prepared, InheritedHistoryVisibility::Full)
            .await?;
        assert_ne!(child.thread_id, parent);
        let identity = child.session_configured.session_id.to_string();
        assert_ne!(identity, root);
        parent = child.thread_id;
        test.codex = child.thread;
        test.submit_text_turn(name).await?;
        let requests = mock.requests();
        let request = requests.last().expect("fork request");
        let body = request.body_json();
        let metadata: Value = serde_json::from_str(
            body["client_metadata"]["x-codex-turn-metadata"]
                .as_str()
                .expect("turn metadata"),
        )?;
        assert_eq!(body["prompt_cache_key"], root);
        assert_eq!(request.header("session-id").as_ref(), Some(&root));
        assert_eq!(metadata["session_id"], identity);
        assert_eq!(request.header("thread-id"), Some(parent.to_string()));
        assert_eq!(
            request.header("x-client-request-id"),
            Some(parent.to_string())
        );
        let original = requests[0].body_json();
        assert_eq!(body["tools"], original["tools"]);
        assert_eq!(body["instructions"], original["instructions"]);
    }
    Ok(())
}

#[test_case::test_case(false; "ordinary fork")]
#[test_case::test_case(true; "attached fork")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fork_worker_shares_cache_route_but_belongs_to_fork(attached: bool) -> Result<()> {
    skip_if_no_network!(Ok(()));
    let server = start_mock_server().await;
    let mut test = test_codex()
        .with_history_mode(ThreadHistoryMode::Paginated)
        .with_config(|config| {
            for feature in [Feature::Collab, Feature::MultiAgentV2] {
                config.features.enable(feature).expect("enable agent tools");
            }
        })
        .build_with_auto_env(&server)
        .await?;
    let root_request = mount_sse_once(
        &server,
        sse(vec![
            ev_assistant_message("brief", "Noted."),
            ev_completed("root"),
        ]),
    )
    .await;
    test.submit_text_turn("Remember the original project brief.")
        .await?;
    test.codex.flush_rollout().await?;
    let root = test.session_configured.session_id.to_string();
    let prepared = test
        .thread_store
        .prepare_fork(PrepareForkParams {
            thread_id: test.session_configured.thread_id,
            boundary: ForkBoundary::Latest,
        })
        .await?;
    let mut options = test.start_thread_options().await;
    options.attached_thread = attached;
    let fork = test
        .thread_manager
        .fork_prepared_thread(options, prepared, InheritedHistoryVisibility::Full)
        .await?;
    let fork_session = fork.session_configured.session_id.to_string();
    assert_ne!(fork_session, root);
    test.codex = fork.thread;

    // Omit fork_turns to exercise the default full-history spawn.
    let fork_request = mount_sse_once(
        &server,
        sse(vec![
            ev_response_created("delegate"),
            ev_function_call_with_namespace(
                "spawn-worker",
                "collaboration",
                "spawn_agent",
                r#"{"task_name":"worker","message":"Review the brief."}"#,
            ),
            ev_completed("delegate"),
        ]),
    )
    .await;
    let worker_request = mount_sse_once_match(
        &server,
        wiremock::matchers::header("x-openai-subagent", "collab_spawn"),
        sse(vec![
            ev_assistant_message("review", "Reviewed."),
            ev_completed("worker"),
        ]),
    )
    .await;
    mount_sse_once(
        &server,
        sse(vec![
            ev_assistant_message("reply", "Delegated."),
            ev_completed("done"),
        ]),
    )
    .await;
    test.submit_text_turn("Delegate the review from this branch.")
        .await?;
    let worker =
        tokio::time::timeout(Duration::from_secs(10), worker_request.wait_for_request(0)).await?;
    assert!(worker.body_contains_text("Remember the original project brief."));
    assert!(worker.body_contains_text("Delegate the review from this branch."));
    let worker_id = worker.header("thread-id").expect("worker thread ID");
    assert_ne!(worker_id, root);
    assert_ne!(worker_id, fork_session);
    for (request, session, thread) in [
        (root_request.single_request(), &root, &root),
        (fork_request.single_request(), &fork_session, &fork_session),
        (worker, &fork_session, &worker_id),
    ] {
        let body = request.body_json();
        let metadata: Value = serde_json::from_str(
            body["client_metadata"]["x-codex-turn-metadata"]
                .as_str()
                .expect("turn metadata"),
        )?;
        assert_eq!(body["prompt_cache_key"], root);
        assert_eq!(request.header("session-id").as_ref(), Some(&root));
        assert_eq!(metadata["session_id"].as_str(), Some(session.as_str()));
        assert_eq!(request.header("thread-id").as_ref(), Some(thread));
        assert_eq!(request.header("x-client-request-id").as_ref(), Some(thread));
    }
    Ok(())
}
