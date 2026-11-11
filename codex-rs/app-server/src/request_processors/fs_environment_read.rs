// codeks 0043: read native paths through an existing named executor connection.
use super::map_fs_error;
use crate::error_code::invalid_request;
use codex_app_server_protocol::FsReadFileBytes;
use codex_app_server_protocol::JSONRPCErrorError;
use codex_exec_server::EnvironmentManager;
use codex_utils_path_uri::LegacyAppPathString;
use codex_utils_path_uri::PathUri;

pub(super) async fn read_file(
    environments: &EnvironmentManager,
    environment_id: &str,
    path: LegacyAppPathString,
) -> Result<FsReadFileBytes, JSONRPCErrorError> {
    let environment = environments
        .get_environment(environment_id)
        .ok_or_else(|| invalid_request(format!("unknown environment id `{environment_id}`")))?;
    let path = PathUri::try_from(path).map_err(|error| invalid_request(error.to_string()))?;
    let data = environment
        .get_filesystem()
        .read_file(&path, Default::default(), /*sandbox*/ None)
        .await
        .map_err(map_fs_error)?;
    Ok(FsReadFileBytes { data })
}
