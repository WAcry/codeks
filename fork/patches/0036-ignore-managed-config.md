# 0036 忽略系统配置、托管配置和强制约束

```toml
watch_paths = [
  "codex-rs/config/src/loader/**",
  "codex-rs/cloud-config/src/**",
  "codex-rs/config/src/config_layer_source.rs",
  "codex-rs/config/src/config_requirements.rs",
  "codex-rs/config/src/state.rs",
  "codex-rs/config/src/config_server.rs",
  "codex-rs/exec-server/src/discoverV2/capability_locations.rs",
  "codex-rs/exec-server/src/discoverV2/capability_manager.rs",
  "codex-rs/tui/src/startup_preflight.rs",
]
watch_regex = [
  "system_(config|requirements)_toml_file",
  "managed_config_default_path",
  "load_managed_preference|CFPreferences",
  "(chatgpt|cloud|managed|saved_account)_config_bundle_loader|config_server_bundle_loader",
  "RequirementSource::",
  "ConfigLayerSource::(System|Mdm|EnterpriseManaged|LegacyManaged)",
  "/etc/codex|ProgramData",
]
backport_of = []
upstream = []
ci_skip = [
  # 这些上游测试依赖云端配置包，本补丁有意去掉了它，见「改动」
  "package(codex-app-server) & test(=suite::auth::get_auth_status_omits_token_after_proactive_refresh_failure)",
  "package(codex-app-server) & test(=suite::auth::get_auth_status_returns_token_after_proactive_refresh_recovery)",
  "package(codex-app-server) & test(=suite::v2::config_server::stdin_token_startup::enterprise_loads_policy)",
  "package(codex-app-server) & test(=suite::v2::config_server::stdin_token_startup::unbound_account_loads_policy)",
  "package(codex-app-server) & test(=suite::v2::config_server::stdin_token_startup::unknown_plan_loads_policy)",
  "package(codex-app-server) & test(=suite::v2::config_server::stdin_token_startup::stdin_close_cancels_pending_policy)",
  "package(codex-app-server) & test(=suite::v2::account::enterprise_tests::logout_reloads_persisted_workspace_and_its_enterprise_policy::current_policy)",
  "package(codex-app-server) & test(=suite::v2::account::enterprise_tests::logout_reloads_persisted_workspace_and_its_enterprise_policy::policy_load_failure)",
  "package(codex-app-server) & test(=suite::v2::account::login_account_chatgpt_uses_oauth_overrides)",
  "package(codex-app-server) & test(=suite::v2::account::login_survives_same_owner_token_refresh::refresh_during_requirements)",
  "package(codex-app-server) & test(=suite::v2::account::login_survives_same_owner_token_refresh::refresh_during_account_read_requirements)",
  "package(codex-app-server) & test(=suite::v2::account::startup_enforces_requirements_at_the_correct_load_stage::local_mxc_after_cloud_selection)",
  "package(codex-app-server) & test(=suite::v2::account::startup_enforces_requirements_at_the_correct_load_stage::cloud_mxc_without_default_recovery)",
  "package(codex-app-server) & test(=suite::v2::account_system_proxy::browser_login_bootstraps_through_system_proxy)",
  "package(codex-app-server) & test(=suite::v2::thread_fork::thread_fork_surfaces_cloud_config_bundle_load_errors)",
  "package(codex-app-server) & test(=suite::v2::thread_resume::thread_resume_surfaces_cloud_config_bundle_load_errors)",
  "package(codex-app-server) & test(=suite::v2::thread_start::config_requests_surface_cloud_config_bundle_load_errors::model_list)",
  "package(codex-app-server) & test(=suite::v2::thread_start::config_requests_surface_cloud_config_bundle_load_errors::thread_start)",
  "package(codex-app-server) & test(=suite::v2::workspace_routing::failed_workspace_requirements_do_not_fall_back_to_startup_config::invalid_requirements)",
  "package(codex-app-server) & test(=suite::v2::workspace_routing::failed_workspace_requirements_do_not_fall_back_to_startup_config::invalid_non_file_config)",
  "package(codex-app-server) & test(=suite::v2::workspace_routing::login_and_workspace_switch_notify_after_routing_is_ready_then_logout_clears_it)",
  "package(codex-app-server) & test(=suite::v2::workspace_routing::saved_workspace_is_discovered_once_and_not_the_default_account::slow_cloud_bundle_response)",
  "package(codex-cli) & test(=debug_sandbox::cloud_config::tests::sandbox_fetches_managed_profile_only_when_local_policy_allows_backend)",
  "package(codex-cli) & test(=add_and_remove_preserve_cloud_managed_resources)",
  "package(codex-cli) & test(=list_and_get_resolve_cloud_managed_mcp_without_writing_user_config)",
  "package(codex-cli) & test(=login_and_logout_persist_only_cloud_managed_mcp_oauth_credentials)",
  "package(codex-cli) & test(=doctor_reports_cloud_filesystem_policy_and_rejects_invalid_requirements)",
  "package(codex-cli) & test(=features_list_honors_cloud_managed_feature_requirements)",
  "package(codex-cli) & test(=supplied_tokens_fetch_managed_policy_for_consumption_workspaces)",
  "package(codex-cli) & test(=sandbox_fetches_and_enforces_cloud_managed_permission_profile)",
  "package(codex-cli) & test(=sandbox_loads_cloud_provider_for_cua_style_invocation)",
  "package(codex-cli) & test(=credential_masking_keeps_files_unchanged_without_file_opt_in)",
  "package(codex-cli) & test(=sandbox_masks_a_credential_file_read_by_path_and_redirected_stdin)",
  "package(codex-cli) & test(=remote_exec_server_loads_cloud_provider_with_chatgpt_auth)",
  "package(codex-cli) & test(=remote_exec_server_cloud_policy_denies_registration)",
  "package(codex-cli) & test(=startup_config_loads_managed_policy_or_reports_cloud_failure)",
  "package(codex-cli) & test(=startup_config_sign_out_reloads_policy_without_starting_runtime)",
  "package(codex-cli) & test(=tcp_tunnel_ssh_enforces_cloud_requirements_before_gateway_connection)",
  "package(codex-cli) & test(=daemon_worktree_start_and_fork_bind_owner_before_turn)",
  "package(codex-cli) & test(=interactive_worktree_start_and_fork_bind_owner_before_turn)",
  "package(codex-exec) & test(=suite::auth_env::exec_api_key_cannot_discard_stored_workspace_network_policy)",
  "package(codex-exec) & test(=suite::auth_env::exec_bootstrap_rejects_redirected_oauth_and_cloud_policy)",
  "package(codex-exec) & test(=suite::worktree::worktree_start_and_fork_use_host_pool_and_preserve_legacy_resume)",
]
```

## 背景

上游 Codex 支持由系统管理员或企业工作区下发配置。这些来源不在用户的 `CODEX_HOME` 里，却能覆盖或限制用户自己的配置：

| 来源 | 位置 | 作用 |
|---|---|---|
| 系统配置 | `/etc/codex/config.toml`，Windows 是 `%ProgramData%\OpenAI\Codex\config.toml` | 优先级最低的默认值。它所在的目录还会带出 `skills/`、`hooks.json`、`rules/`、`agents/` |
| 强制约束 | 同一目录下的 `requirements.toml` | 限制沙箱、审批策略、登录方式和工作区、model provider、MCP、插件、hooks、exec policy 规则、网络、数据驻留，以及托管的开发者指令等 |
| 旧版托管配置 | `/etc/codex/managed_config.toml` | 优先级最高的配置层，同时转换成审批和沙箱约束，也参与项目根目录和信任的判断 |
| macOS MDM | `com.openai.codex` 的 `config_toml_base64`、`requirements_toml_base64` | 托管配置层和强制约束 |
| 云端配置包 | ChatGPT Business、Edu、Enterprise 账号登录后，从后端的 `/wham/config/bundle` 拉取，缓存在 `CODEX_HOME/cloud-config-bundle-cache.json`，每 15 分钟后台刷新 | 企业托管配置层、强制约束、MCP 的 EMA 策略。拉取失败时启动会失败 |

codeks 是自用的开源 fork，配置应该完全由用户自己决定。同一台机器上的管理员文件、MDM 或登录账号所在工作区的策略，不应该改变 fork 的行为。

## 改动

0.179.0 上游 #67029 新增的 `saved_account_config_bundle_loader` 仅在没有显式配置服务器时读取非活跃账号的默认配置。它与当前账号共用相同规则，返回空 loader。退出时仍使用显式配置和上游的账号清理逻辑。

0.170.0 新增的凭据专用入口 `codex-rs/cloud-config/src/bundle_loader.rs::managed_config_bundle_loader_for_auth`（上游 #59569、#60746）会在带 ChatGPT token 的 exec-server 启动和 Git credential helper 中直接请求账号默认托管配置，绕过原来五个已屏蔽的 loader。若配置明确指定了 `requirements.config_server`，继续调用上游原有显式配置服务；否则沿用 `IGNORE_CLOUD_CONFIG` 返回空 loader，不触发网络、缓存或账号策略校验。新增 `codex-rs/cloud-config/src/bundle_loader/codeks_auth_loader_tests.rs` 验证 Business/Enterprise/未知计划即使给出不可用的默认账号 URL，也不请求隐式策略；原有显式 config server 测试保持有效。


规则：只加载用户自己的配置，也就是 `CODEX_HOME` 下的 `config.toml` 和 profile、项目的 `.codex/`、命令行的 `-c`、随包的默认值，以及宿主进程传入的 thread config。上表的来源一律不加载。调用方显式传入路径或内容时照常加载，例如上游测试的 fixture，以及 app-server 的调试环境变量 `managed_config_path_from_debug_env`。

- `codex-rs/cli/tests/exec_server.rs`：上游 0.167.0 六个 PAT 凭据轮换/失效测试共用的云端 bundle mock 改为严格要求 0 次请求。测试继续运行、继续验证远端注册、账户身份与 PAT 刷新；仅调整与本补丁有意取消的托管配置拉取冲突的断言，保留意外读取 managed settings 时的回归检测。

- `codex-rs/config/src/loader/mod.rs`
  - `system_config_toml_file_with_overrides` 和 `system_requirements_toml_file_with_overrides` 改为返回 `Option`：`LoaderOverrides` 里没有显式路径时返回 `None`，不再退回 `/etc/codex` 或 ProgramData。签名一变，以后上游新增的调用方在 rebase 后会编译失败，正好提醒我们扩展本补丁。
  - `load_config_layers_state` 没有路径时不建 System 层。`/etc/codex/config.toml` 不读，由 System 层目录带出的 skills、hooks.json、rules、agents 也不再加载。生产代码里只有 `match` 分支和展示文字引用 System 层，没有代码假设它一定存在。
- `codex-rs/config/src/loader/managed_requirements.rs`、`codex-rs/config/src/loader/application.rs`：没有路径时不读 `requirements.toml`。前者的 `load_requirements_layers` 由完整配置、`load_managed_requirements_state` 与 `load_guardian_policy_snapshot` 共用；后者用于 app-server 和内嵌客户端的网络约束。
- `codex-rs/config/src/loader/local.rs`：exec-server 读取执行环境本地配置时，同样不读 `requirements.toml`。没有路径时 System 槽位是空表，并且不读文件；exec-server 随后的 `project()` 会丢掉空层，并调整云端层的插入位置。
- `codex-rs/config/src/loader/layer_io.rs`：旧版 `managed_config.toml` 的默认路径在所有平台上都忽略。上游在 Windows 上已经这样处理，补丁只改了非 Windows 的那一行。旧版托管配置带来的配置层、转换出的审批和沙箱约束，以及它对项目发现的影响，都随之消失。
- `codex-rs/config/src/loader/macos.rs`：`load_managed_preference` 直接返回 `None`，同时覆盖 MDM 配置层、MDM 约束和 `has_managed_preferences`。同一个常量也让 `synchronize_managed_preferences` 直接成功：application loader 不再依赖已禁用来源的 `CFPreferencesAppSynchronize` 成功，否则不读取任何 MDM 内容也可能启动失败。显式传入的 base64 内容仍照常解析。常规 `codeks-ci` 在 Linux 上运行，macOS 专用实现由 macOS 发布构建编译。
- `codex-rs/config/src/loader/application_codeks_tests.rs`（由 `application.rs` 挂载）：使用真实的 `LoaderOverrides::default()` 验证 application loader 不加载本地托管约束；macOS 专用测试确认显式 base64 override 仍生效，不使用会绕过默认同步路径的隔离 fixture。
- `codex-rs/cloud-config/src/bundle_loader.rs`：三个 ChatGPT 构造函数（`chatgpt_config_bundle_loader`、`chatgpt_config_bundle_loader_for_storage`、`chatgpt_config_bundle_loader_for_storage_without_cache`）直接返回 `CloudConfigBundleLoader::default()`；`managed_config_bundle_loader` 和 `managed_config_bundle_loader_for_storage` 先保留显式传入的 `config_server`，前者复用 ChatGPT 构造函数，后者在构造 service 前返回空 loader。默认来源和非企业账号在上游的情况一样：不发请求，不读写缓存，不启动后台刷新，也没有 EMA 策略，拉取失败导致启动失败的情况也不会再出现。用常量做提前返回，原来的函数体保持原样，不产生 unreachable 或 dead code 警告。
- `codex-rs/cli/tests/login.rs`：退出登录用例继续使用显式本地 IdP，验证非活跃账号不读取默认云端配置。原有的 MCP 清理失败、两个账号退出、告警和本地状态清除断言均保留。
- `codex-rs/core/tests/suite/cli_stream.rs`：企业账号用个人访问令牌的两个测试，原来期望一次 bundle 请求，改为期望 0 次。这样它们也成了“fork 不拉取云端配置”的端到端检查。
- 元数据 `ci_skip`：codex-app-server、codex-cli、codex-exec 里有 35 个上游测试 mock 了 `/backend-api/wham/config/bundle`，依赖它下发的策略、指令，或者它触发的 token 刷新次数。本补丁去掉了这个请求，它们一定失败。CI 跳过它们（见 0003），不改这些上游测试文件。0.163.0 新增的两个 MXC 启动用例在 Linux 上也要求拉取云端配置；只跳过这两个参数组合，同一测试的 `local_auth_before_cloud` 组合继续验证显式传入的本地约束。0.164.0 又增加三个精确跳过项：两个 CLI startup-config 测试要求拉取云端配置并验证策略或失败结果；一个既有 app-server OAuth 测试改为要求登录后加载云端 provider 和模型目录。

0.164.0 的新入口复核：

- Windows 注册表 `HKLM\SOFTWARE\Policies\OpenAI\Codex` 的 `RequirementsPath` 只改变默认系统约束路径。默认配置加载已经在 `system_requirements_toml_file_with_overrides` 返回 `None`，不会调用注册表读取函数，也不会读取它指向的文件；显式 `LoaderOverrides` 路径仍直接生效。
- `config_server` 只允许来自本地托管约束；默认本地来源已关闭，云端 loader 返回空 snapshot，启动与刷新时的 required/applied server 都是 `None`，不会触发新增的强制匹配检查。显式传入约束和 loader 的调用方保留上游行为；新增的 configured-service 测试使用显式 fixture，不跳过。
- Desktop workspace storage 约束仍通过原有 application requirements 来源加载，默认来源已覆盖，无需在消费端增加补丁。

0.165.0 的新入口复核：

- 新增的两个 `managed_config_bundle_loader*` 构造函数也返回空 loader。它们目前只定义、导出，尚无 CLI 生产调用；但 storage 入口直接构造 service，不经过旧的 cloud loader，必须在入口覆盖，避免未来调用方重新加载托管配置。
- 新的自定义配置服务底层 API `config_server_bundle_loader` 和鉴权构造函数要求调用方显式传入 `ConfigServer`，保留这种主动注入；默认本地托管来源仍关闭，不会自动发现配置服务器。generic service 和后台任务生命周期继续使用上游实现。
- 环境附着新增的 required hooks 来自调用方显式传入的环境配置，属于宿主注入，不是新的默认系统或云端配置来源，保留上游行为。

0.166.0 的新入口复核：

- 三个 `cloud_config_bundle_loader*` 改名为 `chatgpt_config_bundle_loader*`，沿用原来的空 loader；Windows machine-policy、新的 `exec-server-cli/src/config.rs` 和 sandbox 命令通过这些入口加载默认账号配置，仍被覆盖。
- CLI、TUI、exec 和 app-server 开始使用两个 `managed_config_bundle_loader*` 入口。提前返回放在显式 `config_server` 分支之后：默认系统和 MDM 来源已关闭，不会自动发现配置服务器；显式 `LoaderOverrides` 或调用方注入的配置服务器继续生效，和显式路径、约束及 thread config 的保留原则一致。
- 新的 `ensure_config_server_login` 只在 requirements 已有 `config_server` 时执行。默认启动无需额外旁路；显式配置服务器保留其登录、缓存和刷新行为。新增三个 app-server 配置服务器集成测试使用显式 requirements fixture，继续运行。
- 上游 sandbox 单元测试改名，更新对应的精确 `ci_skip`；新增三个 CLI 跳过项覆盖默认云端 provider 加载、云端策略拒绝远程执行环境注册，以及 CUA 风格 sandbox 调用。API key 跳过云端配置的注册用例继续运行。discoverV2 两个 feature 仍在开发中、默认关闭。

0.172.0 的新入口复核：

- #62432 将托管配置和鉴权构造函数改为异步。显式 `config_server` 分支保留上游的 `ConfigServerDiscovery::Disabled` 并等待结果，其他分支继续跳过隐式账号策略。凭据专用入口复用显式配置服务器的入口，并在默认账号策略访问前返回空 loader。
- #62274 新增的 Guardian policy 加载复用本地 legacy 配置读取、系统约束路径和调用方传入的云端 loader。显式配置和 policy fixture 仍可用于单独刷新 Guardian。#62358 的执行环境凭据配置投影继续处理显式要求。

有意保留的读取，都不会加载配置内容：

- TUI 首次启动时（`tui/src/startup_orchestration.rs` 调用 `startup_preflight.rs`、`has_local_managed_configuration`）检查 `/etc/codex/config.toml`、`requirements.toml`、`managed_config.toml` 是否存在，只用来决定首屏先显示登录引导还是输入框。
- exec-server 的 discoverV2 会预热 `/etc/codex/skills` 的缓存（`exec-server/src/discoverV2/capability_manager.rs` 提供系统路径，`capability_locations.rs` 扫描）。对应的 feature `executor_capability_discovery` 和 `executor_capability_discovery_v2` 还在开发中，默认关闭。
- Windows 上对系统配置目录的 ACL 探测，只用来告警。
- 账号后端的用户设置（例如 commit attribution）不属于配置层，本补丁不处理。
- 已经存在的 `cloud-config-bundle-cache.json` 不再读取，留在磁盘上也无害。

上游文档里通过 `/etc/codex/config.toml` 设置默认值、通过 `requirements.toml` 或 MDM 限制行为的做法，在 fork 里都不生效。需要默认值时写进 `CODEX_HOME/config.toml`。

## 必要性

少了它，同一台机器上的 `/etc/codex` 文件、MDM，或者登录账号所在工作区的策略，都会覆盖或限制 fork 的配置：沙箱和审批被收紧、登录方式受限、MCP 和插件被禁用、模型请求被改道。用户就不能完全控制自己的 fork。

- 配置做不到：上游没有关闭这些来源的开关。它们本来就是为了让用户关不掉而设计的。
- `LoaderOverrides::ignore_managed_requirements` 是给测试和调试命令用的。它只跳过约束，不管 System 配置层、旧版和 MDM 的配置层、exec-server 的本地读取，云端配置也照样拉取。另外，`LoaderOverrides` 一旦不是默认值，TUI 就把它当作自定义加载器：不再复用本地的 app-server 守护进程（`tui/src/daemon_startup.rs`），带 `--search` 启动时的快速路径也会失效（`tui/src/startup_orchestration.rs`）。所以不能靠改它的默认值。
- 在消费端过滤（只在 `load_config_layers_state` 里丢掉这些层）会漏掉 `load_managed_requirements_state`、application 约束和 exec-server。这些文件也仍然会被读取：文件损坏时照样报错，云端照样发请求。
- 在 `cloud_config_eligible_auth` 里把所有账号当作不符合条件，改动只有一行，但 codex-cloud-config 自己的大部分 service 测试会失败。

## 何时扩展

- 除已有默认配置入口外，还需检查采用显式认证对象、token 或特定账号 PlanType 的新 loader：只要在没有主动传入配置服务器时请求账号默认策略，就属于本补丁必须覆盖的隐式来源。不能仅依靠旧的 loader 名称及成功 rebase 判断覆盖范围。


- 上游新增托管来源：新的 `ConfigLayerSource` 或 `RequirementSource` 变体、`/etc/codex` 或 ProgramData 下的新文件、新的 MDM 键、新的云端构造函数或下发策略的后端接口。按同样的规则让它只接受显式输入。
- 上游新增 `system_*_toml_file_with_overrides` 的调用方：rebase 后会编译失败，按“`None` 就不读”补上。直接调用 `system_config_toml_file()` 或 `system_requirements_toml_file()` 的新代码会被 `watch_regex` 提醒，要看它是不是在加载内容。
- discoverV2 正式启用，或者 TUI 的首次启动判断开始读取文件内容：把它们也纳入本补丁。
- 扩展 CI 里出现新的失败测试，确认原因是它依赖云端配置包、默认系统路径或 MDM：把完整名称加进 `ci_skip`。其他原因的失败要单独处理，不要加进来。

## 何时移除

上游提供官方开关，可以关掉全部系统和托管来源时，改用配置并删掉本补丁。上游删掉某个来源时，删掉对应的那一处。

上游删掉或改名 `ci_skip` 里的测试时，删掉或改正对应的条目。改名后的测试会在扩展 CI 里重新失败，可以由此发现。

## 冲突处理

以上游代码为准，重新套用四条规则：系统 `config.toml`、`requirements.toml` 和 `managed_config.toml` 都没有默认路径；MDM 读取返回空且不调用系统同步；三个 ChatGPT 构造函数返回空 loader，三个 managed 入口仅保留显式 `config_server` 分支；`cli_stream.rs` 的 bundle 请求期望 0 次。用 `rg 'codeks 0036'` 找到全部落点。

上游测试会显式传入 fixture 路径（`LoaderOverrides::without_managed_config_for_tests`、`with_managed_config_path_for_tests` 等），这些路径照常生效，所以 CI 默认测试的 crate（codex-config、codex-cloud-config、codex-core）里只需要改 `cli_stream.rs` 一处。其他 crate 里依赖云端配置包的测试用 `ci_skip` 跳过，不会和上游的测试文件冲突。

## 验证

- 0.170.0 新增的凭据专用回归测试由 `codex-cloud-config` 执行，检查 `managed_config_bundle_loader_for_auth` 在显式 server 缺席时返回空 loader，不会校验或访问默认 ChatGPT 策略 URL；上游已有测试继续确认显式 `config_server` 仍被尊重。
- 0.172.0 复核 `load_guardian_policy_snapshot` 和完整配置共用的加载边界。运行上游 `guardian_refresh_validates_fallback_after_merging_retained_layers` 测试，覆盖显式 Guardian 配置、显式云端 fixture 和移除 bundle 后的刷新。


- `rg 'codeks 0036' codex-rs` 可以检查所有补丁落点。
- `codex-cli::exec_server` 的六个 PAT 用例应在 CI 正常运行并通过：它们仍检查真实的账号认证、注册和凭据变化，同时验证 `/backend-api/wham/config/bundle` 始终没有被请求。不要以宽泛的 `ci_skip` 隐藏这些测试。
- `application_codeks_tests` 的默认 overrides 测试可在 Linux CI 运行；MDM 同步旁路和显式 base64 测试只在 macOS 编译、运行。macOS 发布构建及启动检查不等于已运行这些专项测试。
- 实机对比（2026-10-15，0006 的开发版构建对比 0005 的构建）：在 `/etc/codex` 放 `config.toml`、`requirements.toml`、`managed_config.toml` 和 `skills/<name>/SKILL.md`，通过 `codex app-server` 调 `config/read`（`includeLayers: true`）、`configRequirements/read` 和 `skills/list`。0005 构建里有 `system` 和 `legacyManagedConfigTomlFromFile` 两层，约束来自这个 `requirements.toml`，skill 以 `admin` 范围出现；0006 构建里只剩用户层，`requirements` 为 `null`，没有这个 skill。`codex exec` 正常完成一轮对话。
  - `/etc/codex` 对本机所有 Codex 进程生效。复测时放无害的内容（例如允许全部沙箱模式、取默认值的配置项），测完立即删除。
- 扩展 CI：`codeks.py ci --crates "codex-config codex-cloud-config codex-core codex-exec codex-cli codex-app-server codex-tui"`。第一次运行时 codex-config、codex-cloud-config、codex-core 全部通过，其余 crate 有 63 个失败：26 个是本补丁的预期结果，现在列在 `ci_skip` 里；37 个是版本号造成的（codex-tui 36 个，codex-cli 的 `packaged_daemon_bootstrap_seeds_local_package`），和本补丁无关，0003 改为用 `0.0.0` 测试后解决。改完后重跑（2026-10-16）：13686 个测试全部通过，其中 1 个 flaky 重试后通过；skipped 从 19 个变成 45 个，多出的正好是 `ci_skip` 里的 26 个。

## 记录

- 2026-10-15 @ rust-v0.162.1：新增。
- 2026-10-17 @ rust-v0.163.0：复查系统、MDM、云端和 exec-server 入口，原有补丁仍覆盖默认托管来源，无需增加运行时代码。上游新增的 `credential_masking` 和 `windows.require_mxc` 复用原有配置与约束来源，保留用户和宿主显式提供的策略。28 个跳过项包含原有 26 个及新增的两个依赖云端配置的 MXC 启动用例；`executor_capability_discovery` 仍在开发中且默认关闭。
- 2026-10-20 @ rust-v0.163.0：补齐 application loader 的 MDM 前置同步旁路，避免默认来源已禁用却仍依赖系统同步成功；增加默认 overrides 和 macOS 显式 override 的针对性测试。

- 2026-10-23 @ rust-v0.164.0：复核 Windows 注册表约束路径、`config_server` 强制匹配、Desktop storage 和 MDM 同步；已有默认来源旁路仍覆盖它们，无需增加运行时代码。追加三个依赖云端 bundle 的精确 CI 跳过项（共 31 项），更新 discoverV2 路径及监听范围。

- 2026-10-23 @ rust-v0.164.0：workspace routing 的托管配置失败测试已拆成 `invalid_requirements` 与 `invalid_non_file_config` 两个 case，将原失效的精确名称替换为两个完整参数化名称（共 32 项）。它们验证的云端配置错误已被本补丁有意忽略，不扩大跳过范围。
- 2026-10-30 @ rust-v0.166.0：跟随三个 ChatGPT loader 的 API 改名；两个 managed 入口保留显式配置服务器后再跳过默认账号来源。复核配置服务器登录、Windows machine-policy、exec-server 和 discoverV2 入口；更新一个 sandbox 测试名称并增加三个依赖默认云端配置的精确跳过项（共 35 项），显式配置服务器测试继续运行。
- 2026-11-08 @ rust-v0.167.0：修正六个 PAT 集成测试的云端 bundle mock 期望（1 → 0），其余请求与认证断言不变，解决 CI 中六项一致的 wiremock 失败，而不关闭测试或恢复托管策略读取。
- 2026-11-18 @ rust-v0.170.0：语义审计发现新建的 managed_config_bundle_loader_for_auth 可以直连默认账号策略并绕过原来的空 loader；在显式 config server 分支之后补同一个 IGNORE_CLOUD_CONFIG 规则，并加入 token 入口回归测试。
- 2026-11-19 @ rust-v0.170.0：分组 CI 发现上游新增 tcp_tunnel_ssh_enforces_cloud_requirements_before_gateway_connection，模拟云端下发网络域名、认证方式和工作区约束。0006 按设计不读取隐式云端约束，请求因此到达后续 MASQUE 握手并收到 403，而非上游测试要求的提前拦截；将这一个精确测试加入 ci_skip，保留实际网络连接与认证测试。
- 2026-11-19 @ rust-v0.170.0：四个 stdin-token 启动用例依赖隐式账号策略请求，按完整测试名加入 `ci_skip`。其余账号验证和显式配置服务器用例继续运行。
- 2026-11-20 @ rust-v0.171.0：复核系统、MDM、账号默认策略和凭据入口。上游 #62110 的托管 OTel helper 仍通过现有本地约束加载器进入，#62079 的设备码登录仅由显式配置服务器触发。四个依赖隐式账号策略的 stdin-token 用例继续使用已有的精确过滤。
- 2026-11-24 @ rust-v0.172.0：适配异步配置服务器入口，复核 Guardian 独立刷新和执行环境凭据配置投影。显式配置保留上游行为，隐式本地与账号托管来源仍由原有边界跳过。
- 2026-12-10 @ rust-v0.177.0：新增的 CLI 消费型企业计划用例要求按账户自动拉取托管策略，列入精确 CI 例外。
- 2026-12-19 @ rust-v0.179.0：默认账号加载复用上游新的直接委托，去掉重复判断。补齐已保存账号的默认配置入口，将凭据用例扩展至非活跃账号。
- 2026-12-20 @ rust-v0.179.0：跟随多账号退出测试的配置来源变化，保留显式清理路径，校验非活跃账号的默认配置请求为零。
- 2026-12-25 @ rust-v0.180.0：完整配置和本地发现都改用上游的 LayerOptions。显式系统路径沿用各入口的特性策略和严格模式，未指定时仍不读系统文件。
- 2026-12-25 @ rust-v0.180.0：两个新增的 Linux 文件投影用例依赖默认账号策略请求，且以 mock 精确要求一次请求。与同一夹具的原有用例一样按全名排除，使用显式本地配置的冲突规则用例继续运行。
