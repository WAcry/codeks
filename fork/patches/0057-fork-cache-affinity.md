# 0057 分叉线程沿用父会话的提示缓存路由

```toml
watch_paths = ["codex-rs/core/src/agent/control/spawn.rs", "codex-rs/core/src/agent/host/spawn.rs", "codex-rs/core/src/thread_manager.rs", "codex-rs/history/src/lib.rs", "codex-rs/thread-store/src/local/model_context.rs", "codex-rs/app-server/src/request_processors/thread_processor.rs", "codex-rs/core/tests/suite/prompt_cache_key.rs"]
watch_regex = ["session_derived_cache_key|responses_session_id|session_id_override|forked_from_id|attach_to_source|prompt_cache_key"]
backport_of = []
upstream = ["https://github.com/openai/codex/pull/44862", "https://github.com/openai/codex/issues/64145", "https://github.com/openai/codex/issues/21796"]
ci_skip = []
```

## 背景

上游 #44862 让临时分叉继承父会话的提示缓存路由。普通分叉和附属侧聊即使保留相同的请求前缀，也会使用新会话的路由，可能无法复用已有缓存。嵌套分叉如果只取直接父会话的身份，也会偏离父会话实际使用的路由。分叉中创建的子代理共享分叉的真实会话 ID，仍需单独继承该分叉的路由。

## 改动

- `codex-rs/core/src/session/mod.rs` 注册 `codex-rs/core/src/session/fork_cache.rs`。创建独立根分叉时优先直接读取来源头部。冷恢复校验当前线程自己的头部。嵌套和恢复通过线程存储按逻辑 `forked_from_id` 回溯，允许读取已归档来源的元数据。忽略物理历史基址和代理父子关系。遇到循环或头部身份不符时放弃覆盖，来源不可读时用最后一个已知来源线程 ID 作为路由，允许正常启动。
- `codex-rs/core/src/session/session.rs` 在存储刷新历史后为独立根线程选择缓存路由，取消仅限临时分叉的条件。继续使用原有 Responses 覆盖入口，同时覆盖默认请求体 `prompt_cache_key` 和 HTTP、WebSocket 的 `session-id`。保留审查会话的优先规则、其他内部任务行为、显式 Custom/Omit 请求体策略、真实会话和线程 ID、模型别名映射及持久化方式。
- `codex-rs/core/src/agent/control/runtime.rs` 让同一代理树共享根会话 ID 及所选路由。新建和重载的 ThreadSpawn 子代理按所属会话继承路由，独立冷恢复时可从存储重建。`codex-rs/core/src/client.rs` 让这些子代理的 Responses 路由头遵循相同的覆盖值，其他非根来源仍沿用真实会话 ID。
- `codex-rs/core/tests/suite/mod.rs` 注册 `codex-rs/core/tests/suite/fork_cache.rs`，对分页历史连续创建普通、附属和临时分叉，核对请求路由、身份、工具。另在普通和附属分叉内调用默认的 spawn_agent，检查子代理保留两层输入及分叉所属身份。更新 `codex-rs/core/tests/suite/snapshots/all__suite__scenarios__attached_side_chat_preserves_model_context_on_cold_resume.snap`，移除原先仅因缓存键变化而重复显示的窗口，保留侧聊指令和恢复后的完整增量。

- `codex-rs/tui/src/app/tests/snapshots/codex_tui__app__tests__safety_buffering__safety_recourse_request_history.snap` 保留改写分叉在第 03 项的输入差异，移除缓存键变化的旧预期。原有拦截和输入替换逻辑不变。

## 必要性

需要直接使用客户端时也能复用父级前缀。客户端持有分叉来源和恢复信息，在创建模型客户端时即可统一处理。配置无法自动追踪分叉关系，代理层改写请求还需跟踪不同传输和线程生命周期。根会话在启动时解析，子代理正常从共享状态读取，无需新增存储字段或改变服务端接口。

`fork_turns="none"` 仍然不继承输入历史，共用路由不代表有可复用前缀。临时分页分叉默认派生全历史子代理时，上游可能因没有持久化历史而在发出请求前失败。本补丁不更改历史加载、线程存储或工具权限。

## 何时扩展

上游改变 `fork_prepared_thread`、历史头部、分叉来源或独立传输的缓存路由时，复核普通分叉、附属侧聊、临时分叉及冷恢复。若上游提供可持久化的独立缓存路由，优先读取该值以减少对祖先元数据的依赖。

## 何时移除

上游为三种分叉及恢复流程提供等效的缓存路由继承，并保留各自真实身份时移除。

## 冲突处理

沿用上游的来源校验、历史恢复、工具和推理强度策略。仅为独立根分叉及其工作子代理继承路由。不要修改会话所有权、旧历史、线程标识或代理权限。

## 验证

CI 运行 `nested_forks_share_cache_routing_but_keep_distinct_sessions`、`fork_worker_shares_cache_route_but_belongs_to_fork`、`attached_side_chat_preserves_model_context_on_cold_resume` 和已有缓存策略测试。用模拟 Responses 服务分别检查同一父线程的三类分叉、嵌套分叉和重启恢复的请求。默认缓存键与会话路由头应等于根会话路由，回合元数据和线程头保留各自身份。独立新线程应使用自己的路由。实际命中还依赖模型、请求前缀、服务端路由和缓存有效期，需通过真实响应的缓存用量确认。

## 记录

- 2026-12-30 @ rust-v0.180.0：统一独立分叉及其子代理的提示缓存路由并在冷恢复时重建。
