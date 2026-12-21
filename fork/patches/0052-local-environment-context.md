# 0052 共享环境上下文优先使用本机

```toml
watch_paths = ["codex-rs/core/src/session/world_state.rs", "codex-rs/core/src/environment_selection.rs"]
watch_regex = ["legacy_display_environment|legacy_designation|PerEnvironmentContext|primary=|local_selection"]
backport_of = []
upstream = ["https://github.com/openai/codex/pull/61494", "https://github.com/openai/codex/pull/65434"]
ci_skip = []
```

## 背景

上游在共享提示中用环境 ID 的字典序选择文件系统权限的归属，并给这个环境标记 primary。即使先选择本机 local，名称为 build 的远端也会排在它前面。远端的接入、掉线和恢复都会改变提示所描述的主工作区。多环境工具调用已经要求显式指定目标，标记本身不应改变执行路由。

## 改动

- `codex-rs/core/src/context/world_state/environment.rs` 的 `legacy_display_environment` 使用注册 ID 查找本机。只在没有选择本机时保留原有的按 ID 选择就绪环境的规则。本机尚未就绪或不可用时不把它的职责转给远端，沿用上游没有就绪归属时的提示逻辑。环境列表、文件系统摘要和共享权限指令继续共用同一处选择。
- `codex-rs/core/src/context/world_state/local_environment_context_tests.rs` 覆盖远端先出现且 ID 排在本机之前、本机不可用、仅选远端以及多机命令仍需显式目标。

## 必要性

下游需要把宿主机固定为主工作区。改变输入顺序不起作用。更换注册 ID 会改变持久化绑定。逐环境权限开关会去掉共享标记，附加文字或仅改一个模型适配层仍会保留错误的权限摘要。选择在共同的上下文入口小幅修正，保留原生执行路径。已核对上游 main 的同名函数，尚无等价改动。

## 何时扩展

核对 `PerEnvironmentContext` 切换、分步查询环境信息、权限渲染及历史恢复。新增共享归属判断时应复用同一选择，不得引入隐式工具目标。

## 何时移除

上游共享提示支持本机优先时移除。若上游彻底改用独立权限且不再选择主环境，重新评估是否仍需要标记。

## 冲突处理

保留上游的执行目标校验、就绪判断及新的提示结构，在共享归属处优先解析本机。只有根本未选择本机时才沿用远端选择逻辑。

## 验证

CI 运行新增的核心测试。集成时分别用本机、名称排在 local 之前的远端及二者混合的会话，交换输入顺序并断开远端，比较模型收到的环境上下文和文件系统说明。单独检查多机执行仍要求明确指定目标。

## 记录

- 2026-12-21 @ rust-v0.179.0：共享提示优先选择本机，保持仅远端场景与显式路由规则。
