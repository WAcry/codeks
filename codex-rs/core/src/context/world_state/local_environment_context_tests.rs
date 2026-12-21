// codeks 0052: the shared policy belongs to the selected host, regardless of ID order.
use super::*;
use crate::environment_selection::ResolveEnvError;
use codex_exec_server::Environment;
use codex_exec_server::LOCAL_ENVIRONMENT_ID;
use pretty_assertions::assert_eq;

#[tokio::test]
async fn host_owns_shared_policy_without_becoming_an_implicit_tool_target() {
    let (_session, turn) = crate::session::tests::make_session_and_context().await;
    let mut snapshot = turn.initial_environments.clone();
    let local = snapshot.resolve_env(Some(LOCAL_ENVIRONMENT_ID)).unwrap();
    let remote = TurnEnvironment::new(
        codex_protocol::protocol::TurnEnvironmentSelection {
            environment_id: "build".to_string(),
            ..local.selection.clone()
        },
        local.config_origin,
        Arc::new(Environment::create_for_tests(Some("ws://127.0.0.1:8765".to_string())).unwrap()),
        /*shell*/ None,
    );
    snapshot
        .environments
        .insert(0, TurnEnvironmentState::Ready(remote));
    let owner = |snapshot: &TurnEnvironmentSnapshot| {
        EnvironmentsState::legacy_display_environment(snapshot)
            .map(|env| env.selection.environment_id.clone())
    };
    assert_eq!(owner(&snapshot).as_deref(), Some(LOCAL_ENVIRONMENT_ID));
    assert_eq!(
        snapshot.resolve_env(/*target*/ None).unwrap_err(),
        ResolveEnvError::TargetRequired
    );
    let local = snapshot.environments.pop().unwrap();
    snapshot.environments.push(TurnEnvironmentState::Failed {
        selection: local.selection().clone(),
        required_skills: Vec::new(),
        error: "configuration unavailable".to_string(),
    });
    assert_eq!(owner(&snapshot), None);
    let _ = snapshot.environments.pop();
    assert_eq!(owner(&snapshot).as_deref(), Some("build"));
}
