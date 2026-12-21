// codeks 0053: catalog and model-facing MCP use the same live registration policy.
use super::*;
use app_test_support::to_response;
use codex_app_server_protocol::SkillsCatalogResponse;
use core_test_support::exec_server::ExecServerProcess;
use pretty_assertions::assert_eq;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn toggling_discovery_preserves_the_loaded_thread() -> Result<()> {
    let model = responses::start_mock_server().await;
    let host = TempDir::new()?;
    let home = TempDir::new()?;
    let skill = home.path().join("skills/build-report");
    std::fs::create_dir_all(&skill)?;
    std::fs::write(
        skill.join("SKILL.md"),
        "---\nname: build-report\ndescription: Read a build report.\n---\nInspect the log.\n",
    )?;
    let command = toml::Value::String(stdio_server_bin()?);
    std::fs::write(
        home.path().join("config.toml"),
        format!("[mcp_servers.executor_stdio]\ncommand = {command}\nrequired = true\n"),
    )?;
    let executor = ExecServerProcess::start_with_version_and_home("0.164.0", home).await?;
    MockResponsesConfig::new(&model.uri())
        .with_sandbox_mode("danger-full-access")
        .enable_feature(Feature::ExecutorCapabilityDiscovery)
        .enable_feature(Feature::ExecutorCapabilityDiscoveryV2)
        .write(host.path())?;
    std::fs::write(
        host.path().join("environments.toml"),
        format!(
            "default = \"{EXECUTOR_ID}\"\ninclude_local = false\n[[environments]]\nid = \"{EXECUTOR_ID}\"\nurl = \"{}\"\n",
            executor.websocket_url,
        ),
    )?;
    let mut app = TestAppServer::builder()
        .with_codex_home(host.path())
        .without_auto_env()
        .build_initialized_with_timeout(DEFAULT_READ_TIMEOUT)
        .await?;
    let thread_id = start_thread(&mut app, None).await?;
    for (turn, enabled) in [("initial", true), ("off", false), ("on", true)] {
        if turn != "initial" {
            let id = app
                .send_raw_request(
                    "environment/setDiscovery",
                    Some(json!({"environmentId": EXECUTOR_ID, "enabled": enabled})),
                )
                .await?;
            timeout(
                DEFAULT_READ_TIMEOUT,
                app.read_stream_until_response_message(RequestId::Integer(id)),
            )
            .await??;
        }
        let id = app
            .send_raw_request(
                "skills/catalog",
                Some(json!({
                    "environments": [{"environmentId": EXECUTOR_ID, "cwd": host.path()}]
                })),
            )
            .await?;
        let catalog: SkillsCatalogResponse = to_response(
            timeout(
                DEFAULT_READ_TIMEOUT,
                app.read_stream_until_response_message(RequestId::Integer(id)),
            )
            .await??,
        )?;
        assert!(catalog.data[0].errors.is_empty());
        assert_eq!(
            catalog.data[0]
                .skills
                .iter()
                .any(|skill| skill.name == "build-report"),
            enabled,
            "catalog on turn {turn}",
        );
        let response = responses::mount_sse_once(
            &model,
            responses::sse(vec![
                responses::ev_assistant_message(&format!("reply-{turn}"), "Done"),
                responses::ev_completed(turn),
            ]),
        )
        .await;
        timeout(
            DEFAULT_READ_TIMEOUT,
            app.start_turn_and_wait_for_completion(TurnStartParams {
                thread_id: thread_id.clone(),
                input: vec![UserInput::Text {
                    text: turn.to_string(),
                    text_elements: Vec::new(),
                }],
                ..Default::default()
            }),
        )
        .await??;
        assert_eq!(
            response
                .single_request()
                .tool_by_name("mcp__executor_stdio", "echo")
                .is_some(),
            enabled,
            "MCP on turn {turn}",
        );
    }
    Ok(())
}
