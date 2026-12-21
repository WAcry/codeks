# 0053 按执行环境控制技能和 MCP 发现

```toml
watch_paths = ["codex-rs/exec-server/src/environment_config.rs", "codex-rs/core/src/session/mcp.rs", "codex-rs/exec-server/src/capability_discovery_v2_cache.rs", "codex-rs/ext/skills/src/provider/executor/**"]
watch_regex = ["discover_mcp_servers|discover_capabilities_v2|resolve_selected_capability_roots|ExecutorCapabilityDiscovery|EnvironmentSetDiscovery|TaskStartedExecutorDiscovery"]
backport_of = []
upstream = ["https://github.com/openai/codex/pull/64052", "https://github.com/openai/codex/issues/30967", "https://github.com/openai/codex/pull/39941"]
ci_skip = []
```

## 背景

多个执行环境经常预装相同的技能、插件和 MCP 服务。客户端有时只需访问其中一些机器的命令和文件。上游可以配置单个插件或技能，但没有同时排除某次注册的技能目录、插件清单和普通 MCP 配置的选项。只过滤客户端列表仍会在推理时自动提供这些能力。

## 改动

- `codex-rs/app-server-protocol/src/protocol/v2/environment.rs`、`codex-rs/app-server-protocol/src/protocol/common.rs` 和 `codex-rs/app-server-protocol/schema/precomputed/app-server-exports-experimental.json.zst` 增加实验方法 `environment/setDiscovery`，参数为 environmentId 和 enabled。它只修改当前注册，重新注册后由客户端重新应用偏好。默认开启以保留已有客户端行为。
- `codex-rs/app-server/src/message_processor.rs` 和 `codex-rs/app-server/src/request_processors/environment_processor.rs` 在已有环境写入队列上处理请求，拒绝不存在的环境和本机。`codex-rs/exec-server/src/environment.rs` 将开关保存在注册对象上，已加载的线程和断线恢复后的连接读取同一个值。更改开关无需替换执行器或中断当前命令。
- `codex-rs/core/src/session/executor_discovery.rs` 在预热和每步取得 V2 清单之前检查开关，避免使用上一轮缓存的技能和插件。`codex-rs/exec-server/src/resolved_capability.rs` 同时排除旧版的选定能力根。`codex-rs/app-server/src/request_processors/catalog_processor/executor_skill_catalog.rs` 对关闭的来源返回空技能目录。
- `codex-rs/core/src/session/mcp_runtime.rs` 在普通配置发现入口跳过关闭的执行环境，覆盖 HTTP 和 stdio。保留任务开始时的刷新，使关闭前发布的工具在下一轮正常撤下。已发送的消息、正在执行的工具、本机声明和执行环境本身的权限配置不变。开关只控制自动发现，仍能显式操作远端文件。
- `codex-rs/app-server/tests/suite/v2/executor_mcp.rs` 注册 `codex-rs/app-server/tests/suite/v2/executor_discovery_setting_tests.rs`，在同一会话中验证默认开启、关闭和重新开启时的技能目录与 MCP 工具。

## 必要性

下游需要按机器选择来源，同时保留现有的连接、工作目录和任务。上游插件开关不控制独立技能和普通 MCP，改远端用户配置又会影响其他客户端。要求远端升级无法覆盖现有服务。选择由控制端在原生发现入口过滤，模型适配层无需解析工具、权限或提示，客户端自行决定默认偏好。已检查上游 main，尚无等价开关。

## 何时扩展

留意新发现协议、预取路径、已加载会话的 MCP 更新、显式技能目录和旧执行器的能力根回退。如果新的自动发现入口绕开了注册对象，在读取或使用缓存清单之前检查同一开关。不要跳过执行所需的策略读取。

## 何时移除

上游提供按执行环境热切换技能、插件和 MCP 来源的配置后移除。旧式能力根路径被移除时同步删去对应过滤。

## 冲突处理

保留上游连接恢复、策略应用与任务刷新机制。在最新的注册对象和发现入口上恢复开关。保持实验协议的上游生成流程，重新生成预计算导出。合并技能与 MCP 补丁时分别验证普通配置和插件入口。

## 验证

按实验接口重新生成协议导出并核对稳定协议。CI 运行新增的应用服务测试。客户端连接两台执行器，分别开启和关闭发现，对照目录、模型可见技能和同名 MCP 服务。已有聊天再次发送消息时检查工具是否更新。关闭发现后仍应能在指定机器执行命令、读写文件，另一台机器的能力保持可用。

## 记录

- 2026-12-21 @ rust-v0.179.0：新增按注册切换自动发现的实验接口，兼容现有执行服务。
