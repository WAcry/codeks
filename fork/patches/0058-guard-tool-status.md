# 0058 阻止显式未完成的工具调用进入执行队列

```toml
watch_paths = [
  "codex-rs/codex-api/src/sse/responses.rs",
  "codex-rs/protocol/src/models.rs",
  "codex-rs/core/src/stream_events_utils.rs",
  "codex-rs/core/src/client/response_delivery.rs",
  "codex-rs/core/src/guardian/response_resampling.rs",
]
watch_regex = [
  "build_tool_call|handle_output_item_done|ResponseEvent::OutputItemDone",
  "ResponseItem::(FunctionCall|CustomToolCall|ToolSearchCall)",
]
backport_of = []
upstream = []
ci_skip = []
```

## 背景

Responses 流里的 `response.output_item.done` 表示这个输出项的传输结束。工具项自身还有可选的 `status`。上游路由忽略这个字段，即使服务端明确标记 `incomplete` 也可能执行参数恰好合法的工具。后续响应失败不能撤销已产生的副作用。仅收到参数增量或失败终态里的部分输出不会触发这条路径。

## 改动

`codex-rs/core/src/tools/router.rs` 的 `ToolRouter::build_tool_call` 在解析参数和分配任务前检查函数、自定义工具及有调用 ID 的客户端工具检索。省略状态、空值或 `completed` 沿用原行为。其他显式状态返回 `FunctionCallError::Fatal`，终止本轮，不写入该调用和虚构的工具结果，不触发自动重试。服务端检索保持原处理。错误信息不包含工具参数。

`codex-rs/core/src/tools/codeks_tool_status_tests.rs` 覆盖三类调用的状态边界及服务端检索。

## 必要性

网关可以在收到失败终态后丢弃缓存的调用，但直连服务也可能发送状态矛盾的事件。`after_complete_response` 会延迟文字和工具，并可能在整体成功时放行显式未完成的项。用户要求在客户端确有执行缺口时一并修正。统一在调度入口检查，保留流式显示和合法调用的并行行为，无需逐个配置上游。

检查限于调用自身的状态。上游把截断参数标成成功或省略状态时，客户端无法凭内容还原原意。整轮随后失败也无法撤销此前已执行的完整调用。

## 何时扩展

出现绕开 `build_tool_call` 的客户端调度路径或新的可执行工具项时复核。若上游明确允许另一种完成状态，核对协议和实际流量后增加对应测试。

## 何时移除

上游在全部执行入口统一拒绝显式未完成的工具，并保留省略状态的兼容性时移除。

## 冲突处理

保留上游的工具解析、命名空间与权限逻辑。在调用进入历史和执行队列前检查状态。不要拦截 `output_item.added` 的进行中状态。

## 验证

从 `handle_output_item_done` 核对错误分支早于持久化和派发。CI 跑 `only_completed_or_unmarked_client_calls_reach_dispatch`。用本地模拟上游分别发送显式未完成、已完成和省略状态的合法工具调用，检查前者终止、无工具输出和重试，后两者仍可正常调度。

## 记录

- 2026-12-31 @ rust-v0.180.0：新增。
