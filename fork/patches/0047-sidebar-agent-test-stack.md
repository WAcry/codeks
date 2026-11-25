# 0047 为侧栏子代理会话和命令中心重连测试分配独立栈

```toml
watch_paths = ["codex-rs/core/src/config/mod.rs"]
watch_regex = ["opens_agent_transcript_beside_parent_and_returns_to_chooser|reconnect_daemon_command_center_after_socket_replacement_without_a_conversation|load_config_with_layer_stack"]
backport_of = []
upstream = ["https://github.com/openai/codex/pull/63336"]
ci_skip = []
```

## 背景

同步至 `rust-v0.172.0` 后，Linux CI 的 TUI 调试测试在 8 MiB 的测试线程上运行。子代理会话测试启动内嵌 app-server，加载、恢复并切换多个会话。在用例的两次尝试中，渲染父会话后都因线程栈溢出中止。

`rust-v0.173.0` 的命令中心重连测试替换 daemon 的 Unix socket，并验证没有可用会话时的导航恢复。此用例在同一 CI 配置下也因栈溢出中止。

## 改动

- `codex-rs/tui/src/app/sidebar_agent_status_tests.rs`：`opens_agent_transcript_beside_parent_and_returns_to_chooser` 使用 16 MiB 测试线程和单线程 Tokio runtime，沿用相邻侧栏文档测试的执行方式。测试名、场景和断言维持原样。
- `codex-rs/tui/src/app/tests/navigation_reconnect_tests.rs`：命令中心重连用例在相同大小的独立栈上运行，保留四组初始会话、权限和概览状态组合，以及重连后的导航和请求断言。

## 必要性

独立线程将更大的栈限制在发生溢出的用例，同时保留完整的侧栏导航和 daemon 重连场景。

## 何时扩展

同类真实服务测试如果出现栈溢出，先确认失败发生在哪个线程，再复用对应测试的线程设置。

## 何时移除

某个用例在原有 8 MiB CI 配置下通过后，即可移除它的独立线程。所有用例都通过后移除此补丁。

## 冲突处理

保留上游最新测试场景及断言。只有确认默认测试线程仍会栈溢出时才保留独立线程。

## 验证

在 `codeks-ci` 的 `codex-tui` 分组确认两个用例都实际运行并通过。

## 记录

- 2026-11-24 @ rust-v0.172.0：为侧栏子代理会话的集成测试分配独立栈。
- 2026-12-02 @ rust-v0.173.0：为发生栈溢出的命令中心重连测试分配 16 MiB 独立栈。
