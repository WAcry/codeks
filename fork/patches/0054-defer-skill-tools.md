# 0054 允许下游按进程延迟加载技能工具

```toml
watch_paths = ["codex-rs/ext/skills/src/preparation.rs", "codex-rs/core/src/tools/spec_plan.rs", "codex-rs/protocol/src/openai_models.rs"]
watch_regex = ["defer_skill_tools|host_skills_read|omit_skill_descriptions|ToolExposure::Deferred|skills[.]list"]
backport_of = []
upstream = []
ci_skip = []
```

## 背景

上游可以省略技能目录中的描述。客户端仍需要按需列出技能、查阅正文和定位安装位置。启用执行环境发现 V2 时，即便没有远端技能，模型也可能在每次请求中收到三个工具的完整定义。上游由模型目录的 defer_skill_tools 字段决定是否延迟提供这些定义。

## 改动

在 `codex-rs/ext/skills/src/tools/mod.rs` 中让宿主通过进程环境变量 `CODEKS_DEFER_SKILL_TOOLS=1` 请求延迟提供同一组技能工具。保留上游对工具搜索或 Code Mode 的支持条件。变量未设或取其他值时完全遵循模型目录。此项不启用技能发现，不改变可见来源和读取权限。

## 必要性

下游选择按进程显式启用。只改代理无法覆盖订阅，复制模型目录会阻止正常刷新。直接改变默认值会影响其他客户端。复用注册位置可以保留上游选择工具、分页和读取资源的实现。

## 何时扩展

若上游拆分工具注册、改变延迟工具的发现方式或模型能力判定，先与维护者确认预期，再决定是否调整。新增工具不自动视为需要延迟的范围。

## 何时移除

上游提供等效宿主开关，或模型目录默认满足下游需要时，与维护者确认后移除补丁和调用方设置。

## 冲突处理

保留上游的工具可用性检查和模型能力限制，只在决定是否请求延迟加载的位置加入显式选择。不要改写订阅目录。

## 验证

用同一份支持 Code Mode、未指定 defer_skill_tools 的模型目录启用 V2 和本机技能读取。分别在未设置变量和设置为 1 的进程检查模型请求。前者应包含三项定义，后者应能从 ALL_TOOLS 找到三项工具并列出技能描述、读取正文。切换到不支持工具搜索和 Code Mode 的模型时仍应直接提供工具。

## 记录

- 2026-12-21，rust-v0.179.0：增加按进程显式启用的延迟加载选项。
