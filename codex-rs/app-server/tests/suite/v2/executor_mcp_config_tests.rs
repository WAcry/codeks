// codeks 0042: ordinary executor MCP config uses native stdio with executor-owned context.

use super::super::mcp_tool::start_mcp_server_with_tools;
use super::*;
use codex_app_server_protocol::TurnEnvironmentParams;
use core_test_support::exec_server::ExecServerProcess;
use pretty_assertions::assert_eq;
use test_case::test_case;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ordinary_executor_stdio_preserves_cwd_credentials_and_host_precedence() -> Result<()> {
    let responses_server = responses::start_mock_server().await;
    let host_home = TempDir::new()?;
    let executor_home = TempDir::new()?;
    let workspace = executor_home.path().join("workspace");
    let server_cwd = workspace.join("server");
    std::fs::create_dir_all(&server_cwd)?;
    let command = toml::Value::String(stdio_server_bin()?).to_string();
    MockResponsesConfig::new(&responses_server.uri())
        .with_sandbox_mode("danger-full-access")
        .with_root_config(&format!(
            "[mcp_servers.shared]\ncommand = {command}\nenv = {{ MCP_EXECUTOR_MARKER = \"host-config\" }}\n"
        ))
        .write(host_home.path())?;
    std::fs::write(
        executor_home.path().join("config.toml"),
        format!(
            r#"
[mcp_servers.executor_stdio]
command = {command}
cwd = "server"
env_vars = ["MCP_EXECUTOR_MARKER"]

[mcp_servers.default_cwd]
command = {command}
env = {{ MCP_EXECUTOR_MARKER = "executor-literal" }}

[mcp_servers.shared]
command = "must-not-replace-host-server"

[mcp_servers.disabled_stdio]
command = "must-not-start-disabled-server"
enabled = false
"#,
        ),
    )?;
    let mut executor = Command::new(codex_utils_cargo_bin::cargo_bin("codex")?)
        .args(["exec-server", "--listen", "ws://127.0.0.1:0"])
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .env("CODEX_HOME", executor_home.path())
        .env(EXECUTOR_ENV_NAME, EXECUTOR_ENV_VALUE)
        .spawn()?;
    let mut lines =
        BufReader::new(executor.stdout.take().expect("executor stdout is piped")).lines();
    let executor_url = timeout(DEFAULT_READ_TIMEOUT, lines.next_line())
        .await??
        .expect("executor emits its websocket URL");
    std::fs::write(
        host_home.path().join("environments.toml"),
        format!(
            "include_local = true\n[[environments]]\nid = \"{EXECUTOR_ID}\"\nurl = \"{executor_url}\"\n"
        ),
    )?;
    let mut app_server = TestAppServer::builder()
        .with_codex_home(host_home.path())
        .with_env_overrides(&[(EXECUTOR_ENV_NAME, Some("host-only-canary"))])
        .without_auto_env()
        .build_initialized_with_timeout(DEFAULT_READ_TIMEOUT)
        .await?;
    let request_id = app_server
        .send_thread_start_request(ThreadStartParams {
            model: Some("mock-model".to_string()),
            environments: Some(vec![
                TurnEnvironmentParams {
                    environment_id: "local".to_string(),
                    cwd: PathUri::from_host_native_path(host_home.path())?.into(),
                    runtime_workspace_roots: None,
                },
                TurnEnvironmentParams {
                    environment_id: EXECUTOR_ID.to_string(),
                    cwd: PathUri::from_host_native_path(&workspace)?.into(),
                    runtime_workspace_roots: None,
                },
            ]),
            ..Default::default()
        })
        .await?;
    let ThreadStartResponse { thread, .. } =
        timeout(DEFAULT_READ_TIMEOUT, app_server.read_response(request_id)).await??;

    async fn call(
        app_server: &mut TestAppServer,
        thread_id: &str,
        server: &str,
        tool: &str,
        arguments: Value,
    ) -> Result<Value> {
        let request_id = app_server
            .send_mcp_server_tool_call_request(McpServerToolCallParams {
                thread_id: thread_id.to_string(),
                server: server.to_string(),
                environment_id: None,
                tool: tool.to_string(),
                arguments: Some(arguments),
                meta: None,
            })
            .await?;
        let response: McpServerToolCallResponse =
            timeout(DEFAULT_READ_TIMEOUT, app_server.read_response(request_id)).await??;
        Ok(response
            .structured_content
            .expect("fixture returns structured output"))
    }

    let echo = json!({"message": "ordinary config", "env_var": EXECUTOR_ENV_NAME});
    assert_eq!(
        call(
            &mut app_server,
            &thread.id,
            "executor_stdio",
            "echo",
            echo.clone()
        )
        .await?,
        json!({"echo": "ECHOING: ordinary config", "env": EXECUTOR_ENV_VALUE})
    );
    for (server, expected) in [("executor_stdio", &server_cwd), ("default_cwd", &workspace)] {
        let result = call(&mut app_server, &thread.id, server, "cwd", json!({})).await?;
        let actual = result["cwd"].as_str().expect("fixture returns its cwd");
        assert_eq!(
            std::fs::canonicalize(actual)?,
            std::fs::canonicalize(expected)?
        );
    }
    assert_eq!(
        call(
            &mut app_server,
            &thread.id,
            "default_cwd",
            "echo",
            echo.clone()
        )
        .await?,
        json!({"echo": "ECHOING: ordinary config", "env": "executor-literal"})
    );
    assert_eq!(
        call(&mut app_server, &thread.id, "shared", "echo", echo).await?,
        json!({"echo": "ECHOING: ordinary config", "env": "host-config"})
    );
    let servers = mcp_server_statuses(&mut app_server, thread.id).await?;
    assert!(
        servers
            .iter()
            .any(|server| server.name == "disabled_stdio" && server.tools.is_empty())
    );
    Ok(())
}

#[test_case(false; "direct reads")]
#[test_case(true; "cached attachment inputs")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn existing_thread_refreshes_executor_mcp_servers_on_next_turn(reuse: bool) -> Result<()> {
    let model = responses::start_mock_server().await;
    let (http_url, http_server) =
        start_mcp_server_with_tools(&["echo"], /*sensitive_action*/ None).await?;
    let host_home = TempDir::new()?;
    let executor_home = TempDir::new()?;
    let config_path = executor_home.path().join("config.toml");
    let pid_file = executor_home.path().join("mcp.pid");
    let pid_path = toml::Value::String(pid_file.to_string_lossy().into_owned());
    let command = toml::Value::String(stdio_server_bin()?);
    let write_config = |stdio_enabled: bool, http_enabled: bool| {
        std::fs::write(
            &config_path,
            format!(
                r#"[mcp_servers.executor_stdio]
command = {command}
required = true
env = {{ MCP_TEST_PID_FILE = {pid_path} }}
enabled = {stdio_enabled}

[mcp_servers.executor_http]
url = "{http_url}/mcp"
required = true
enabled = {http_enabled}
"#,
            ),
        )
    };
    write_config(true, true)?;
    let executor = ExecServerProcess::start_with_version_and_home("0.164.0", executor_home).await?;
    MockResponsesConfig::new(&model.uri())
        .with_sandbox_mode("danger-full-access")
        .enable_feature(Feature::ExecutorCapabilityDiscovery)
        .enable_feature(Feature::ExecutorCapabilityDiscoveryV2)
        .with_features(&std::collections::BTreeMap::from([(
            Feature::ReuseExecutorConfigForMcp,
            reuse,
        )]))
        .write(host_home.path())?;
    std::fs::write(
        host_home.path().join("environments.toml"),
        format!(
            "default = \"{EXECUTOR_ID}\"\ninclude_local = false\n[[environments]]\nid = \"{EXECUTOR_ID}\"\nurl = \"{}\"\n",
            executor.websocket_url,
        ),
    )?;
    let mut app_server = TestAppServer::builder()
        .with_codex_home(host_home.path())
        .without_auto_env()
        .build_initialized_with_timeout(DEFAULT_READ_TIMEOUT)
        .await?;
    let thread_id = start_thread(&mut app_server, None).await?;
    let mut check_turn =
        async |turn: &str, stdio_enabled: bool, http_enabled: bool| -> Result<()> {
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
                app_server.start_turn_and_wait_for_completion(TurnStartParams {
                    thread_id: thread_id.clone(),
                    input: vec![UserInput::Text {
                        text: turn.to_string(),
                        text_elements: Vec::new(),
                    }],
                    ..Default::default()
                }),
            )
            .await??;
            let request = response.single_request();
            for (namespace, enabled) in [
                ("mcp__executor_stdio", stdio_enabled),
                ("mcp__executor_http", http_enabled),
            ] {
                assert_eq!(
                    request.tool_by_name(namespace, "echo").is_some(),
                    enabled,
                    "{namespace} visibility on turn {turn}",
                );
            }
            Ok(())
        };

    check_turn("initial", true, true).await?;
    let initial_pid = std::fs::read_to_string(&pid_file)?;
    check_turn("unchanged", true, true).await?;
    assert_eq!(std::fs::read_to_string(&pid_file)?, initial_pid);

    write_config(true, false)?;
    check_turn("http-disabled", true, false).await?;
    write_config(false, false)?;
    check_turn("stdio-disabled", false, false).await?;
    http_server.abort();
    Ok(())
}
