# 0051 采样时复用工具声明并关闭 MCP 服务

```toml
watch_paths = ["codex-rs/core/src/context/world_state/top_level_tools.rs", "codex-rs/core/src/session/world_state.rs"]
watch_regex = ["disable_mcp|McpServersDisabled|last_inference_tools|preserve_parent_tool_declarations"]
backport_of = []
upstream = ["https://github.com/openai/codex/pull/55463", "https://github.com/openai/codex/pull/57287"]
ci_skip = []
```

## 背景

`thread/sample` 会截取模型响应，不执行其中的工具调用。但在普通 Responses 布局或来源历史没有增量工具声明时，即使请求明确设置 `disableMcp: true`，采样线程仍会启动 MCP 服务并列举其工具。源线程已经完成推理并知道模型看到的声明。

## 改动

- `codex-rs/app-server-protocol/src/protocol/v2/thread_sample.rs` 与 `codex-rs/app-server/src/thread_sample.rs` 让显式关闭 MCP 对所有采样布局生效，在创建临时线程前安装已有的 MCP 禁用标记。
- `codex-rs/core/src/client/sample_tools.rs`、`codex-rs/core/src/client.rs` 和 `codex-rs/core/src/session/turn.rs` 在现有工具变化检测中记住所用轮次、模型和请求的工具定义。同一轮次、同一模型的采样借用只读声明及来源线程的临时前缀项 ID 命名空间，不借用 MCP 连接或处理器。
- `codex-rs/core/src/session/session.rs` 与 `codex-rs/core/src/session/mod.rs` 把匹配的声明用于该子线程，并保留来源历史中的增量工具声明。跨模型、加载旧线程后尚未推理，以及没有匹配来源请求时，采样使用其自身可用的工具，MCP 仍关闭。
- `codex-rs/core/src/client_tests.rs` 保留常规工具变化检测的断言。`codex-rs/app-server/tests/suite/v2/thread_sample.rs` 覆盖普通和增量布局的 MCP 请求数、输入前缀、顶层工具，以及样本和预测分支各自的行为。

## 必要性

只省略 MCP 工具会改变此前发给模型的声明，使推理缓存的前缀发生变化。代理层可以改写网络请求，但无法阻止本地采样会话启动 MCP 服务。把定义保留在来源会话的已有内存快照中，可以同时覆盖直接访问提供方和经过兼容服务的请求，无需保存完整工具目录到磁盘。

## 何时扩展

只处理显式关闭 MCP 的单响应采样。历史回放能恢复工具声明的原文时，可以评估让新加载的线程也复用原始请求。普通轮、预测分支和工具执行权限各走现有路径。

## 何时移除

上游的采样 API 能在关闭 MCP 连接的同时复用已发给模型的声明和输入前缀时移除。

## 冲突处理

检查父轮实际上送出的工具及前缀项，使用上游的推理请求构建路径复用这些值。分别验证标准和增量布局。

## 验证

运行 app-server 的 `sample_blocks_mcp_execution_without_changing_parent_tools` 各布局用例。用 stdio 测试服务记录进程启动、初始化、工具列举和调用，检查父轮能调用工具，采样中这些计数均不增加，后续父轮仍可调用。检查采样请求的工具及父输入前缀逐项一致，包括临时前缀项的 ID。

## 记录

- 2026-12-02 @ rust-v0.173.0：新增。
