// codeks 0058: complete-looking arguments must not override an unfinished tool status.
use std::sync::Arc;

use crate::function_tool::FunctionCallError;
use crate::session::step_context::StepContext;
use crate::session::tests::make_session_and_context;
use codex_protocol::models::ResponseItem;
use serde_json::json;

#[tokio::test]
async fn only_completed_or_unmarked_client_calls_reach_dispatch() -> anyhow::Result<()> {
    let (_, turn) = make_session_and_context().await;
    let step = StepContext::for_test(Arc::new(turn));
    let router = &step.tool_router;
    for mut call in [
        json!({"type": "function_call", "call_id": "f", "name": "lookup", "arguments": "{}"}),
        json!({"type": "custom_tool_call", "call_id": "c", "name": "exec", "input": "text(1)"}),
        json!({"type": "tool_search_call", "call_id": "s", "execution": "client", "arguments": {"query": "search"}}),
    ] {
        let unmarked: ResponseItem = serde_json::from_value(call.clone())?;
        assert!(router.build_tool_call(&unmarked)?.is_some());
        for status in [
            "incomplete",
            "in_progress",
            "failed",
            "cancelled",
            "unknown",
        ] {
            call["status"] = json!(status);
            let item: ResponseItem = serde_json::from_value(call.clone())?;
            assert!(matches!(
                router.build_tool_call(&item),
                Err(FunctionCallError::Fatal(_))
            ));
        }
        call["status"] = json!("completed");
        let complete: ResponseItem = serde_json::from_value(call)?;
        assert!(router.build_tool_call(&complete)?.is_some());
    }
    let hosted: ResponseItem = serde_json::from_value(json!({
        "type": "tool_search_call", "execution": "server", "call_id": "hosted",
        "status": "incomplete", "arguments": {}
    }))?;
    assert!(router.build_tool_call(&hosted)?.is_none());
    Ok(())
}
