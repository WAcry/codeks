// codeks 0055: multi-environment tools follow each turn's selected environments.
use super::*;
use core_test_support::exec_server::ExecServerProcess;
use core_test_support::responses::ResponsesRequest;
use pretty_assertions::assert_eq;

const REMOTE_TOOLS: [&str; 4] = [
    "wait_for_environment",
    "skills.list",
    "skills.read",
    "skills.installations",
];

fn remote_tools(request: &ResponsesRequest) -> Vec<&'static str> {
    let body = request.body_json();
    REMOTE_TOOLS
        .into_iter()
        .filter(|name| match name.split_once('.') {
            Some((namespace, tool)) => request.tool_by_name(namespace, tool).is_some(),
            None => body["tools"]
                .as_array()
                .is_some_and(|tools| tools.iter().any(|tool| tool["name"] == *name)),
        })
        .collect()
}

fn has_environment_guidance(request: &ResponsesRequest) -> bool {
    request
        .message_input_texts("developer")
        .iter()
        .any(|text| text.contains("<environments_instructions>"))
}

async fn run_turn(app: &mut TestAppServer, thread_id: &str, environments: Value) -> Result<()> {
    let params: TurnStartParams = serde_json::from_value(json!({
        "threadId": thread_id,
        "input": [{"type": "text", "text": "Check the workspace.", "text_elements": []}],
        "environments": environments,
    }))?;
    timeout(
        DEFAULT_READ_TIMEOUT,
        app.start_turn_and_wait_for_completion(params),
    )
    .await??;
    Ok(())
}

async fn check_tools(hide_idle_tools: bool) -> Result<()> {
    let model = responses::start_mock_server().await;
    let host = TempDir::new()?;
    let skill = host.path().join("skills/build-report");
    std::fs::create_dir_all(&skill)?;
    std::fs::write(
        skill.join("SKILL.md"),
        "---\nname: build-report\ndescription: Read a build report.\n---\nInspect the log.\n",
    )?;
    let executor =
        ExecServerProcess::start_with_version_and_home("0.164.0", TempDir::new()?).await?;
    MockResponsesConfig::new(&model.uri())
        .with_sandbox_mode("danger-full-access")
        .enable_feature(Feature::DeferredExecutor)
        .enable_feature(Feature::ExecutorCapabilityDiscoveryV2)
        .enable_feature(Feature::HostSkillsRead)
        .write(host.path())?;
    std::fs::write(
        host.path().join("environments.toml"),
        format!(
            "default = \"local\"\ninclude_local = true\n[[environments]]\nid = \"{EXECUTOR_ID}\"\nurl = \"{}\"\n",
            executor.websocket_url,
        ),
    )?;
    let mut app = TestAppServer::builder()
        .with_codex_home(host.path())
        .without_auto_env()
        .with_env_overrides(&[(
            "CODEKS_HIDE_IDLE_REMOTE_TOOLS",
            hide_idle_tools.then_some("1"),
        )])
        .build_initialized_with_timeout(DEFAULT_READ_TIMEOUT)
        .await?;
    let thread_id = start_thread(&mut app, /*selected_capability_roots*/ None).await?;
    let local = json!({"environmentId": "local", "cwd": host.path()});
    let remote = json!({"environmentId": EXECUTOR_ID, "cwd": host.path()});
    let idle_tools = if hide_idle_tools {
        Vec::new()
    } else {
        REMOTE_TOOLS.to_vec()
    };

    let response = responses::mount_sse_once(&model, responses::sse_completed("local")).await;
    // Omitting the selection inherits every configured environment, including the executor.
    run_turn(&mut app, &thread_id, json!([local])).await?;
    let request = response.single_request();
    assert_eq!(remote_tools(&request), idle_tools, "local environment only");
    assert_eq!(has_environment_guidance(&request), !hide_idle_tools);

    // Waiting makes the executor's inventory available to the second request.
    let response = responses::mount_sse_sequence(
        &model,
        vec![
            responses::sse(vec![
                responses::ev_function_call(
                    "wait",
                    "wait_for_environment",
                    &json!({"environment_id": EXECUTOR_ID}).to_string(),
                ),
                responses::ev_completed("wait"),
            ]),
            responses::sse_completed("remote"),
        ],
    )
    .await;
    run_turn(&mut app, &thread_id, json!([local, remote])).await?;
    let requests = response.requests();
    assert_eq!(requests.len(), 2);
    assert!(remote_tools(&requests[0]).contains(&"wait_for_environment"));
    assert_eq!(remote_tools(&requests[1]), REMOTE_TOOLS.to_vec());
    assert!(has_environment_guidance(&requests[1]));

    let response = responses::mount_sse_once(&model, responses::sse_completed("detached")).await;
    run_turn(&mut app, &thread_id, json!([local])).await?;
    assert_eq!(
        remote_tools(&response.single_request()),
        idle_tools,
        "after the remote environment is deselected"
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn host_can_hide_remote_tools_until_an_executor_is_selected() -> Result<()> {
    check_tools(/*hide_idle_tools*/ true).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn remote_tools_stay_visible_without_the_host_option() -> Result<()> {
    check_tools(/*hide_idle_tools*/ false).await
}
