//! codeks 0049: a delivered task has the same public identity live and in cold history.

use anyhow::Context;
use anyhow::Result;
use app_test_support::MockResponsesConfig;
use app_test_support::TestAppServer;
use app_test_support::write_models_cache;
use codex_app_server_protocol::ClientRequest;
use codex_app_server_protocol::ItemCompletedNotification;
use codex_app_server_protocol::ItemStartedNotification;
use codex_app_server_protocol::ThreadHistoryMode;
use codex_app_server_protocol::ThreadItemPayload;
use codex_app_server_protocol::ThreadItemsListParams;
use codex_app_server_protocol::ThreadItemsListResponse;
use codex_app_server_protocol::ThreadReadParams;
use codex_app_server_protocol::ThreadReadResponse;
use codex_app_server_protocol::ThreadStartParams;
use codex_app_server_protocol::TurnStartParams;
use codex_app_server_protocol::UserInput;
use core_test_support::responses;
use pretty_assertions::assert_eq;
use serde_json::json;
use std::time::Duration;
use tempfile::TempDir;
use tokio::time::timeout;

#[test_case::test_case(ThreadHistoryMode::Legacy; "legacy")]
#[test_case::test_case(ThreadHistoryMode::Paginated; "paginated")]
#[tokio::test]
async fn received_task_survives_app_server_restart(history_mode: ThreadHistoryMode) -> Result<()> {
    const PROMPT: &str = "Start a worker.";
    const TASK: &str = "Inspect the first file.\nKeep the second line.";
    const CALL_ID: &str = "spawn-worker";

    let provider = responses::start_mock_server().await;
    let home = TempDir::new()?;
    let traces = TempDir::new()?;
    MockResponsesConfig::new(&provider.uri())
        .with_model("gpt-5.5")
        .with_extra_config("[features.multi_agent_v2]\nenabled = true\ntool_namespace = 'agents'")
        .write(home.path())?;
    write_models_cache(home.path()).await?;
    let mut app = TestAppServer::builder()
        .with_codex_home(home.path())
        .with_env_overrides(&[("CODEX_ROLLOUT_TRACE_ROOT", traces.path().to_str())])
        .build_initialized()
        .await?;
    let parent = app
        .start_thread(ThreadStartParams {
            history_mode: Some(history_mode),
            ..Default::default()
        })
        .await?
        .thread;

    let parent_id = parent.id.clone();
    let requests = responses::mount_response_handler(&provider, move |request| {
        let is_parent = request.header("thread-id").as_deref() == Some(parent_id.as_str());
        let event = if is_parent && !request.body_contains_text(CALL_ID) {
            responses::ev_function_call_with_namespace(
                CALL_ID,
                "agents",
                "spawn_agent",
                &json!({"message": TASK, "task_name": "worker", "fork_turns": "none"}).to_string(),
            )
        } else {
            responses::ev_assistant_message("answer", "Done.")
        };
        responses::sse_response(responses::sse(vec![event, responses::ev_completed("done")]))
    })
    .await;

    let wait = Duration::from_secs(30);
    timeout(
        wait,
        app.start_turn_and_wait_for_completion(TurnStartParams {
            thread_id: parent.id.clone(),
            input: vec![UserInput::Text {
                text: PROMPT.into(),
                text_elements: Vec::new(),
            }],
            ..Default::default()
        }),
    )
    .await??;
    let completed = timeout(
        wait,
        app.read_stream_until_matching_notification("received task in the worker", |n| {
            n.method == "item/completed"
                && n.params.as_ref().is_some_and(|p| {
                    p["item"]["type"] == "agentMessageReceived" && p["item"]["kind"] == "newTask"
                })
        }),
    )
    .await??;
    let live: ItemCompletedNotification =
        serde_json::from_value(completed.params.context("item/completed params")?)?;
    timeout(
        wait,
        app.read_stream_until_matching_notification("worker turn completed", |n| {
            n.method == "turn/completed"
                && n.params.as_ref().is_some_and(|p| {
                    p["threadId"] == live.thread_id && p["turn"]["id"] == live.turn_id
                })
        }),
    )
    .await??;
    assert_ne!(live.thread_id, parent.id);
    let started = timeout(
        wait,
        app.read_stream_until_matching_notification("same receipt started", |notification| {
            notification.method == "item/started"
                && notification
                    .params
                    .as_ref()
                    .is_some_and(|params| params["item"]["id"] == live.item.id())
        }),
    )
    .await??;
    let started: ItemStartedNotification =
        serde_json::from_value(started.params.context("item/started params")?)?;
    assert_eq!(started.thread_id, live.thread_id);
    assert_eq!(started.turn_id, live.turn_id);
    assert_eq!(started.item.payload, live.item.payload);
    let request = requests
        .requests()
        .into_iter()
        .find(|request| request.header("thread-id").as_deref() == Some(live.thread_id.as_str()))
        .context("worker model request")?;
    let messages = request.inputs_of_type("agent_message");
    let [message] = messages.as_slice() else {
        anyhow::bail!("expected one delivered task, got {messages:?}")
    };
    assert_eq!(
        serde_json::to_value(&live.item.payload)?,
        json!({
            "type": "agentMessageReceived",
            "id": message["id"].as_str().context("agent message ID")?,
            "senderAgentPath": "/root",
            "recipientAgentPath": "/root/worker",
            "kind": "newTask",
            "text": TASK
        })
    );
    assert!(started.started_at_ms > 0);
    assert!(live.completed_at_ms >= started.started_at_ms);
    assert!(timeout(wait, app.shutdown_gracefully()).await??.success());

    // The public receipt and the single recorded acceptance refer to the same delivery.
    let mut accepted_calls = Vec::new();
    for bundle in std::fs::read_dir(traces.path())? {
        let log = std::fs::read_to_string(bundle?.path().join("trace.jsonl"))?;
        for line in log.lines() {
            let event: serde_json::Value = serde_json::from_str(line)?;
            let payload = &event["payload"];
            if payload["type"] == "history_item_accepted" && payload["item_id"] == live.item.id() {
                assert_eq!(event["thread_id"], live.thread_id);
                assert_eq!(event["codex_turn_id"], live.turn_id);
                accepted_calls.push(payload["source_tool_call_id"].clone());
            }
        }
    }
    assert_eq!(accepted_calls, vec![json!(CALL_ID)]);

    let mut reader = TestAppServer::builder()
        .with_codex_home(home.path())
        .build_initialized()
        .await?;
    let items = match history_mode {
        ThreadHistoryMode::Paginated => {
            let page: ThreadItemsListResponse = reader
                .request(|request_id| ClientRequest::ThreadItemsList {
                    request_id,
                    params: ThreadItemsListParams {
                        thread_id: live.thread_id.clone(),
                        defer_images: false,
                        turn_id: Some(live.turn_id.clone()),
                        cursor: None,
                        limit: None,
                        sort_direction: None,
                        defer_output: None,
                    },
                })
                .await?;
            page.data.into_iter().map(|entry| entry.item).collect()
        }
        ThreadHistoryMode::Legacy => {
            let saved: ThreadReadResponse = reader
                .request(|request_id| ClientRequest::ThreadRead {
                    request_id,
                    params: ThreadReadParams {
                        thread_id: live.thread_id,
                        include_turns: true,
                    },
                })
                .await?;
            saved
                .thread
                .turns
                .into_iter()
                .find(|turn| turn.id == live.turn_id)
                .context("saved worker turn")?
                .items
        }
    };
    let receipts = items
        .into_iter()
        .map(|item| item.payload)
        .filter(|item| matches!(item, ThreadItemPayload::AgentMessageReceived { .. }))
        .collect::<Vec<_>>();
    assert_eq!(receipts, vec![live.item.payload]);
    Ok(())
}
