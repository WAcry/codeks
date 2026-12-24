# 0055 没有远端执行环境时按需隐藏多环境工具

```toml
watch_paths = ["codex-rs/core/src/tools/handlers/wait_for_environment.rs", "codex-rs/core/src/session/executor_discovery.rs", "codex-rs/core/src/context/world_state/environments_instructions.rs", "codex-rs/ext/skills/src/tools/mod.rs"]
watch_regex = ["WaitForEnvironmentHandler|EnvironmentsInstructionsState|Feature::DeferredExecutor|Feature::HostSkillsRead|executor_capability_discovery_v2"]
backport_of = []
upstream = []
ci_skip = []
```

## 背景

下游为了支持随时加入的远端执行环境，在进程启动时打开 `deferred_executor`、`executor_capability_discovery_v2` 和 `host_skills_read`。发现功能在线程加载时初始化，所以不能等到环境接入时再打开开关，否则已加载的线程发现不了新环境里的技能和 MCP。

上游只看开关，不看当前有没有远端环境。只用本机的用户也会收到 `wait_for_environment`、一段执行环境说明，以及 `skills.list`、`skills.read`、`skills.installations`。这些内容对他们没有用，还会影响模型选择工具。仅关闭 V2 没有用：`host_skills_read` 会单独带出 `list` 和 `read`，`wait_for_environment` 则来自 `deferred_executor`。

## 改动

宿主用进程环境变量 `CODEKS_HIDE_IDLE_REMOTE_TOOLS=1` 开启。变量未设或取其他值时，行为和上游一致。开启后，每次模型请求前按当前选中的环境判断，不改变开关、环境选择、发现和权限。

- `codex-rs/core/src/codeks_remote_tools.rs`（新文件，在 `codex-rs/core/src/lib.rs` 声明）：选中了非本机环境，或者有任何环境仍在启动时，才需要 `wait_for_environment`。本机环境切换工作区时也可能短暂处于启动状态，所以不能只看有没有远端。连接失败的远端仍算选中，避免工具随连接状态反复增减。
- `codex-rs/core/src/tools/spec_plan.rs` 和 `codex-rs/core/src/session/world_state.rs`：注册工具和加入执行环境说明时使用同一判断。
- `codex-rs/ext/skills/src/preparation.rs`：V2 已启用但清单为空，同时没有 Cloud 技能和已选能力根时，不提供技能工具，也不启用本机技能读取。远端关闭了自动发现（补丁 0053）时清单同样为空。V2 未启用时保留上游的本机技能读取行为。
- `codex-rs/app-server/tests/suite/v2/codeks_idle_remote_tools_tests.rs`（新文件，在 `codex-rs/app-server/tests/suite/v2/executor_mcp.rs` 挂载）：在同一线程里依次验证只有本机、接入远端、取消远端三种情况，并验证未设变量时的上游行为。

远端加入或离开会改变工具列表，提示词缓存会因此失效一次。取消远端后再次选中，执行环境说明会重新加入一次，历史里可能有重复内容。

`multi_environment_mcp` 给 MCP 资源工具增加的可选参数不在范围内。它的路由在线程加载时确定，需要一直开启。

## 必要性

用户希望只用本机时不增加工具，同时保留聊天中途接入远端的能力。比较过的方案：

- 下游按线程或进程切换开关：已加载的线程无法发现后来接入的环境，或者需要重启进程并中断任务。
- 直接改变默认行为：上游有多个测试明确要求只有本机时也提供这些工具，需要改写或跳过它们，也会影响其他客户端。
- 按进程显式开启：改动小，不影响上游默认行为，和补丁 0054 的方式一致。

用户同意只有本机时也隐藏 `skills.list` 和 `skills.read`。代价是模型看不到技能描述时，需要按路径打开 `SKILL.md`。

## 何时扩展

上游为多执行环境增加新的工具或说明，并且只按开关决定是否提供时，先与维护者确认是否纳入。

## 何时移除

上游自己按选中的环境决定是否提供这些工具，或者允许已加载的线程切换相关开关时，与维护者确认后移除补丁和调用方设置。

## 冲突处理

以上游的工具注册和技能准备流程为准，只在原有条件上重新加入判断。`wait_for_environment` 和执行环境说明必须使用同一判断。不要改成修改开关或过滤环境选择。

## 验证

打开背景中的三个开关并设置变量。只选本机时，模型请求里不应有四个工具和 `<environments_instructions>`。同一线程选中可用的远端环境后，应出现 `wait_for_environment` 和说明；远端允许自动发现时还应出现三个技能工具。取消远端后，工具应再次消失。启用延迟加载（补丁 0054）时，技能工具从 `ALL_TOOLS` 查看。

## 记录

- 2026-12-24 @ rust-v0.179.0：增加按进程显式开启的隐藏选项。
- 2026-12-25 @ rust-v0.179.0：测试首轮显式只选本机。省略环境列表会继承所有已配置的环境，包括为下一轮准备的远端。
