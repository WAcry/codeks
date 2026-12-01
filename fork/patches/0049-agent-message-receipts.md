# 0049 为接收线程记录代理来信

```toml
watch_paths = ["codex-rs/core/src/agent/control/**", "codex-rs/core/src/context/inter_agent*.rs"]
watch_regex = ["AgentMessageReceived|agentMessageReceived"]
backport_of = []
upstream = ["https://github.com/openai/codex/pull/27830", "https://github.com/openai/codex/pull/28561", "https://github.com/openai/codex/pull/62709"]
ci_skip = []
```

## 背景

子代理收到任务后，app-server 客户端可以看到它执行的工具和给出的回答，却很难看出它收到了什么指令。原始模型输入里已有发送方、接收方和消息内容，线程历史里的普通代理发言则指该代理自己的输出。发送方调用工具的时间和接收方实际处理消息的时间也可能属于不同的轮次。

## 改动

接收线程处理一封代理来信时，在对应轮次产生 `agentMessageReceived` 条目。客户端可按现有方式订阅 `item/started` 和 `item/completed`，或重新读取该轮的历史。两种方式使用同一个模型输入 ID。条目给出发送和接收代理的路径、消息类型（新任务、普通消息或最终答复），以及实际可用的明文。加密消息的 `text` 为 `null`。旧记录无需迁移。

投递与核心协议涉及以下文件。

- `codex-rs/core/src/agent/control/delivery.rs`
- `codex-rs/core/src/session/turn_recording.rs`
- `codex-rs/core/src/session/mod.rs`
- `codex-rs/protocol/src/items.rs`
- `codex-rs/protocol/src/items/agent_message_received.rs`
- `codex-rs/protocol/src/legacy_events.rs`

实时通知、存储策略与历史读取涉及以下文件。

- `codex-rs/app-server-protocol/src/protocol/thread_history.rs`
- `codex-rs/app-server-protocol/src/protocol/v2/item.rs`
- `codex-rs/app-server/src/notification_media.rs`
- `codex-rs/rollout/src/policy.rs`
- `codex-rs/thread-store/src/local/thread_history.rs`
- `codex-rs/thread-store/src/local/thread_history/search.rs`

现有终端与统计消费者对新条目的处理涉及以下文件。

- `codex-rs/analytics/src/reducer.rs`
- `codex-rs/exec/src/event_processor_with_jsonl_output.rs`
- `codex-rs/exec/src/event_processor_with_jsonl_output_tests.rs`
- `codex-rs/ext/goal/src/accounting.rs`
- `codex-rs/rollout/src/persistence_metrics.rs`
- `codex-rs/tui/src/app/agent_status_feed.rs`
- `codex-rs/tui/src/chatwidget/replay.rs`
- `codex-rs/tui/src/dynamic_tools.rs`
- `codex-rs/tui/src/thread_transcript/other_items.rs`

核心回归与服务重启后的协议测试涉及以下文件。

- `codex-rs/app-server/tests/suite/v2/codeks_agent_message_receipts.rs`
- `codex-rs/app-server/tests/suite/v2/mod.rs`
- `codex-rs/core/src/agent/control/receipt_tests.rs`
- `codex-rs/core/tests/suite/pending_input_persistence.rs`
- `codex-rs/core/src/session/tests.rs`

公开的 JSON Schema、TypeScript 声明、内嵌协议与 Python 模型涉及以下文件。

- `codex-rs/app-server-protocol/schema/json/ServerNotification.json`
- `codex-rs/app-server-protocol/schema/json/codex_app_server_protocol.schemas.json`
- `codex-rs/app-server-protocol/schema/json/codex_app_server_protocol.v2.schemas.json`
- `codex-rs/app-server-protocol/schema/json/v2/ItemCompletedNotification.json`
- `codex-rs/app-server-protocol/schema/json/v2/ItemStartedNotification.json`
- `codex-rs/app-server-protocol/schema/json/v2/ReviewStartResponse.json`
- `codex-rs/app-server-protocol/schema/json/v2/ThreadForkResponse.json`
- `codex-rs/app-server-protocol/schema/json/v2/ThreadItemsListResponse.json`
- `codex-rs/app-server-protocol/schema/json/v2/ThreadListResponse.json`
- `codex-rs/app-server-protocol/schema/json/v2/ThreadMetadataUpdateResponse.json`
- `codex-rs/app-server-protocol/schema/json/v2/ThreadReadResponse.json`
- `codex-rs/app-server-protocol/schema/json/v2/ThreadResumeResponse.json`
- `codex-rs/app-server-protocol/schema/json/v2/ThreadRevertResponse.json`
- `codex-rs/app-server-protocol/schema/json/v2/ThreadSearchPartialNotification.json`
- `codex-rs/app-server-protocol/schema/json/v2/ThreadStartResponse.json`
- `codex-rs/app-server-protocol/schema/json/v2/ThreadStartedNotification.json`
- `codex-rs/app-server-protocol/schema/json/v2/ThreadTurnsListResponse.json`
- `codex-rs/app-server-protocol/schema/json/v2/ThreadUnarchiveResponse.json`
- `codex-rs/app-server-protocol/schema/json/v2/TurnCompletedNotification.json`
- `codex-rs/app-server-protocol/schema/json/v2/TurnStartResponse.json`
- `codex-rs/app-server-protocol/schema/json/v2/TurnStartedNotification.json`
- `codex-rs/app-server-protocol/schema/precomputed/app-server-exports-experimental.json.zst`
- `codex-rs/app-server-protocol/schema/precomputed/app-server-exports-stable.json.zst`
- `codex-rs/app-server-protocol/schema/typescript/v2/AgentMessageKind.ts`
- `codex-rs/app-server-protocol/schema/typescript/v2/ThreadItem.ts`
- `codex-rs/app-server-protocol/schema/typescript/v2/index.ts`
- `sdk/python/src/openai_codex/generated/v2_all.py`

## 必要性

发送成功只能说明消息进入了投递流程。客户端若用发送方工具日志推算收件时间，就会把等待中的信件提前显示出来，也无法可靠定位接收轮次。上游为原始模型输入提供了明文和关联发送调用的能力。接收线程还需要一条可通过标准订阅与历史读取的消息记录。把投影放在收件处，客户端无需解析模型提示词或关联两个线程的时间戳。

## 何时扩展

上游改变原生代理信件格式、类型或收件入口时，核对收发路径、正文和 ID 是否仍来自同一次投递。若引入新的历史存储方式，核对重新读取时的结果是否与实时事件一致。

## 何时移除

上游的稳定 app-server 接口能在收件轮次提供同一条可订阅、可回读的代理来信，并区分加密内容时，改用该接口，删除此补丁。

## 冲突处理

优先保留上游的投递、唤醒和模型输入逻辑。在实际处理来信的位置复用已分配的消息 ID，然后按上游的条目生命周期与历史投影方式接入。协议生成文件从合并后的类型重新生成。

## 验证

用模拟模型让父代理派发任务，比较接收线程实时完成通知、模型收到的原始消息和服务重启后读取的线程历史。检查同一 ID 在接收轮次仅有一个条目，明文保留换行；加密消息没有可展示的正文。
启用 rollout trace 时还要核对同一条目的 `history_item_accepted` 只出现一次，记录的接收线程、轮次和发送方工具调用 ID 都与该次派发一致。

## 记录

- 2026-12-01 @ rust-v0.172.0：增加原生代理收件条目。
- 2026-12-02 @ rust-v0.173.0：沿用上游在消息写入历史时记录的发送工具调用 ID，复用同一模型输入 ID 发布接收线程条目，并在两种历史模式的回归测试中核对 trace 关联。
- 2026-12-19 @ rust-v0.179.0：上游 exec 的 JSONL 输出开始逐项映射工具与交互事件。把来信与输入归为一类，验证同伴的最终答复不会写成接收方输出。分页回读测试显式使用默认的内联图片模式，同步协议导出。
- 2026-12-25 @ rust-v0.180.0：跟随输入记录入口迁移，普通来信与混合批次共用接收通知。保留各自的持久化时序，在继续及中断恢复场景核对通知和模型输入的 ID。
