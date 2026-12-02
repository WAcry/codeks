# 0050 按显式模型目录启用逐次推理强度调整

```toml
watch_paths = ["codex-rs/models-manager/src/manager.rs", "codex-rs/model-provider/src/provider.rs"]
watch_regex = ["supports_reasoning_effort_updates|reasoning_effort_override_enabled|allows_catalog_effort_updates"]
backport_of = []
upstream = []
ci_skip = []
```

## 背景

Responses 的 `configuration_update` 可以为下一次生成选择推理强度，保留请求顶层的原始强度与已有输入前缀。上游同时检查模型目录能力和提供方名称。即使兼容服务已在模型条目声明支持，普通会话仍会修改顶层参数，`thread/sample` 则会丢弃调用方指定的强度。

## 改动

- `codex-rs/core/src/config/mod.rs` 判断可用于推理强度调整的目录来源。OpenAI 沿用现有目录选择，其他提供方需要显式指定 `model_catalog_url` 或本地 `model_catalog_json`。
- `codex-rs/core/src/session/session.rs` 在建立会话时把这个条件计入已有功能开关。`codex-rs/core/src/client.rs` 继续逐个模型检查 `supports_reasoning_effort_updates`，该字段缺省为假。
- `codex-rs/app-server/src/thread_sample.rs` 按相同条件接受采样请求的 `effort`。
- `codex-rs/app-server/tests/suite/v2/thread_sample.rs` 通过 HTTP 目录和静态目录分别验证自定义提供方的采样请求，并保留模型不支持时的断言。`codex-rs/core/tests/suite/reasoning_effort_override.rs` 验证仅使用内置目录的自定义提供方继续采用顶层推理强度。

- `codex-rs/cli/tests/remote_exec.rs` 通过远程 CLI、app-server 和模拟推理端核对支持与不支持逐次调整的两种模型。
- `codex-rs/core/tests/suite/snapshots/all__suite__scenarios__world_state_prefix__extension_window_prefix_local.snap` 记录使用显式模型目录的本地压缩场景首轮递交的推理强度。

## 必要性

桥接器可以声明能力、转译请求，却无法恢复采样入口已丢弃的强度。复用现有目录和模型能力字段即可区分兼容的路由。仅配置服务地址时，内置模型的能力不能代表该服务也支持同一协议。

## 何时扩展

若上游增加模型目录来源或独立的采样入口，核对它如何确定实际提供方的能力，以及请求构造和历史回放是否采用同一条件。

## 何时移除

上游会话和采样都能直接采用兼容提供方明确声明的模型能力时，删除本补丁。

## 冲突处理

沿用上游最新的模型能力、功能开关和专用会话限制。显式 HTTP 目录当前只匹配提供方返回的条目。如果上游允许它回退到内置目录，改为在选择模型时核对条目来源。

## 验证

远端 CI 运行上述两个测试套件。本地可检查声明支持的模型在 `thread/sample` 中保留父请求的顶层强度，输入末尾包含采样选择的 `configuration_update`。切换为没有声明能力的模型后检查请求副本中已滤掉旧的调整项。

## 记录

- 2026-12-01 @ rust-v0.172.0：允许显式 HTTP 和静态模型目录为兼容提供方声明逐次推理强度调整能力。
- 2026-12-02 @ rust-v0.173.0：更新本地压缩场景的请求快照，保留首轮推理强度调整项。
- 2026-12-10 @ rust-v0.177.0：远端 CLI 测试分别声明支持与不支持逐次调整的模型，核对固定的顶层强度和末次 configuration_update 的实际选择。
