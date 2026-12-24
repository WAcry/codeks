// codeks 0055: let a host hide multi-environment tools until a turn can use them.

use codex_exec_server::LOCAL_ENVIRONMENT_ID;

use crate::environment_selection::TurnEnvironmentSnapshot;
use crate::environment_selection::TurnEnvironmentState;

/// Whether this step should offer `wait_for_environment` and its guidance.
///
/// Hosts opt in to hiding them. A local environment can also be starting, so only
/// a selection of ready local environments makes them unnecessary.
pub(crate) fn wait_for_environment_needed(environments: &TurnEnvironmentSnapshot) -> bool {
    if std::env::var("CODEKS_HIDE_IDLE_REMOTE_TOOLS").as_deref() != Ok("1") {
        return true;
    }
    environments.environments.iter().any(|state| {
        matches!(state, TurnEnvironmentState::Starting(_))
            || state.selection().environment_id != LOCAL_ENVIRONMENT_ID
    })
}
