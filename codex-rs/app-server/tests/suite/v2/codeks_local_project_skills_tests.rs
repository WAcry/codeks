// codeks 0056: a second executor must not hide the host's project skills.
use super::*;
use core_test_support::exec_server::ExecServerProcess;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn explicit_project_skill_reaches_the_model_with_two_environments() -> Result<()> {
    let model = responses::start_mock_server().await;
    let host = TempDir::new()?;
    let project = TempDir::new()?;
    let cwd = project.path().canonicalize()?;
    std::fs::create_dir(cwd.join(".git"))?;
    let skill = cwd.join(".agents/skills/project-check/SKILL.md");
    std::fs::create_dir_all(cwd.join(".agents/skills/project-check"))?;
    std::fs::write(
        &skill,
        "---\nname: project-check\ndescription: Check the project.\n---\nLOCAL_PROJECT_BODY\n",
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
        .build_initialized_with_timeout(DEFAULT_READ_TIMEOUT)
        .await?;
    let thread_id = start_thread(&mut app, /*selected_capability_roots*/ None).await?;
    let params: TurnStartParams = serde_json::from_value(json!({
        "threadId": thread_id,
        "input": [
            {"type": "text", "text": "Use $project-check", "text_elements": []},
            {"type": "skill", "name": "project-check", "path": skill}
        ],
        "environments": [
            {"environmentId": EXECUTOR_ID, "cwd": host.path()},
            {"environmentId": "local", "cwd": cwd}
        ],
    }))?;
    let response = responses::mount_sse_once(&model, responses::sse_completed("check")).await;
    timeout(
        DEFAULT_READ_TIMEOUT,
        app.start_turn_and_wait_for_completion(params),
    )
    .await??;
    assert!(
        response
            .single_request()
            .message_input_texts("user")
            .iter()
            .any(|input| input.contains("LOCAL_PROJECT_BODY"))
    );
    Ok(())
}
