# 0056 多执行环境保留本机项目技能

```toml
watch_paths = ["codex-rs/core/src/environment_selection.rs", "codex-rs/core/src/session/turn_context.rs", "codex-rs/core/src/session/session.rs", "codex-rs/ext/skills/src/**"]
watch_regex = ["skills_load_input_for_environments|host_skills_for_step|HostSkillDiscovery|snapshot_for_config_on_executor|SkipHostSkillDiscovery"]
backport_of = []
upstream = ["https://github.com/openai/codex/pull/25016"]
ci_skip = []
```

## 背景

在 0.180.0 同时选择本机和执行器时，`skills/list` 能列出本机项目的 `.agents/skills`，但显式选择技能后模型只收到引用，没有正文。关闭执行器的技能发现也一样。会话预热、回合初始化和每步刷新都用 `resolve_env(None)` 选择项目文件系统。多选时它按设计返回 `TargetRequired`，技能加载因而失去项目目录和文件系统。

## 改动

- `codex-rs/core/src/skills.rs` 的两个入口共用 `host_skill_environment`，优先取已选择且就绪的本机环境。没有就绪的本机时沿用原解析规则。保留原有的目录、文件系统、权限和缓存键配对。
- `codex-rs/app-server/tests/suite/v2/executor_mcp.rs` 挂载 `codex-rs/app-server/tests/suite/v2/codeks_local_project_skills_tests.rs`，让远端排在前面，显式选择本机项目技能，检查发送给模型的用户消息里有独有的正文标记。

## 必要性

用户选择在宿主技能加载处修复。把项目技能复制到全局配置或额外根目录会改变项目作用域。前端或代理拼接正文会重复实现发现、授权和注入规则，代理还只能覆盖部分模型。这里能同时覆盖不同客户端和提供方。0052 的主环境标签和 0055 的工具可见性都不负责选择技能所在的文件系统。

## 何时扩展

上游拆分初始化和每步刷新、改变技能快照或权限缓存时，检查新入口是否仍用本机目录和对应的文件系统。若上游改为合并多个项目的技能，先与用户确认同名技能、来源和远端发现策略。

## 何时移除

上游在多选时能完整发现并显式读取本机项目技能，且新聊天和已有聊天切换环境均通过验证后，移除此补丁。仅修正目录列表不足以移除。

## 冲突处理

只在宿主技能加载处选择就绪的本机。保留单远端的原有语义，多远端且无本机时不猜测目标。不要修改通用环境解析、命令路由、执行器发现或文件授权。

## 验证

在项目内创建带独有正文的技能，对比只有本机、本机加远端、关闭远端发现、移除后重新接入远端时的请求。新聊天和已有聊天均需显式选择，核对正文而非仅检查名称或路径。确认多选时命令仍需指定目标，单远端的项目发现仍可用。

## 记录

- 2026-12-26 @ rust-v0.180.0：新增。
