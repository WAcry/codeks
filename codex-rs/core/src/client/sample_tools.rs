// codeks 0051: keep sample request declarations independent of its MCP runtime.
use super::ModelClient;
use super::ModelClientSession;
use crate::CodexThread;
use crate::McpServersDisabled;
use codex_extension_api::ExtensionDataInit;
use codex_protocol::ThreadId;
use codex_tools::ToolSpec;
use std::sync::Arc;

#[derive(Debug)]
pub(super) struct InferenceTools {
    turn_id: String,
    model: String,
    visible: Arc<[ToolSpec]>,
    declared: Arc<[ToolSpec]>,
}

#[derive(Debug)]
pub(crate) struct SampleMcpPolicy {
    pub(crate) parent: Option<SampleToolDeclarations>,
}

#[derive(Debug)]
pub(crate) struct SampleToolDeclarations {
    pub(super) source_thread_id: ThreadId,
    pub(crate) tools: Arc<[ToolSpec]>,
}

impl ModelClient {
    pub(crate) fn with_sample_mcp(mut self, policy: Option<Arc<SampleMcpPolicy>>) -> Self {
        self.sample_mcp = policy;
        self
    }

    pub(super) fn sample_mcp_policy(&self, turn_id: &str, model: &str) -> SampleMcpPolicy {
        let last = self
            .state
            .last_inference_tools
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let parent = last
            .as_ref()
            .filter(|last| last.turn_id == turn_id && last.model == model)
            .map(|last| SampleToolDeclarations {
                source_thread_id: self.state.thread_id,
                tools: Arc::clone(&last.declared),
            });
        SampleMcpPolicy { parent }
    }
}

impl ModelClientSession {
    pub(crate) fn inference_tools_changed(
        &self,
        turn_id: &str,
        model: &str,
        visible: &Arc<[ToolSpec]>,
        declared: &Arc<[ToolSpec]>,
    ) -> bool {
        let next = InferenceTools {
            turn_id: turn_id.to_owned(),
            model: model.to_owned(),
            visible: Arc::clone(visible),
            declared: Arc::clone(declared),
        };
        let previous = self
            .client
            .state
            .last_inference_tools
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .replace(next);
        previous.is_some_and(|last| last.visible != *visible)
    }
}

impl CodexThread {
    /// Disable sample MCP startup and reuse declarations from a matching parent request.
    pub fn disable_sample_mcp(&self, init: &mut ExtensionDataInit, turn_id: &str, model: &str) {
        init.insert(McpServersDisabled);
        let policy = self
            .session
            .services
            .model_client
            .sample_mcp_policy(turn_id, model);
        init.insert(policy);
    }
}
