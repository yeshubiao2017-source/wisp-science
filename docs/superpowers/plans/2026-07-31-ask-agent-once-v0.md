# Ask Agent once v0 实施计划

## 元数据

- 日期：2026-07-31
- 状态：`PERSONAL_MAIN_ACCEPTED_FOR_ACP / NATIVE_PROFILE_UNAVAILABLE`
- `implementation_authorized: true`
- 基线分支：`codex/personal-acp-roundtable`
- 基线提交：`b537cc2a3a03c599aad93c941bee2eab8e1835d2`
- 实施分支：`codex/ask-agent-once-v0`

## 用户问题与验收边界

在同一个 Wisp 会话中，用户选择一个现有 `Specialist` 和一个 Native/ACP
`Executor`，冻结安全的显式上下文并只运行一次。结果作为可恢复的 Side Answer
显示；除非用户点击“加入讨论”或“作为另一个 Agent 的输入”，否则结果不进入父会话
或后续 Agent 上下文。

本计划遵守下列 12 条机械验收，不实现 persistent participant、session resume、
recursive delegation、workspace
写入、自动长期 Memory、第二套 scheduler 或第二张 attempt 表。

## 只读审计结论

1. 实施前 worktree 位于干净的 detached
   `b537cc2a3a03c599aad93c941bee2eab8e1835d2`；本次在该基线上创建实施分支。本地
   `codex/personal-acp-roundtable` 指向同一提交，旧 `my-build` 位于另一个
   worktree，未被用作基线。
2. `crates/wisp-core/src/execution.rs` 的 `DelegationExecutor` 已提供依赖调度、
   timeout、cancel、部分失败和终态回调；本功能只提交单步骤 plan，不增加调度器。
3. `StoreDelegationObserver` 与 `agent_workflow_attempts` 已提供 attempt、request、
   response、result、evidence、usage、ACP session ID 和 child frame 的持久化；
   本功能把 `ContextPacket`/`ContextReceipt` 放进现有 attempt request JSON。
4. `AgentSpec` 已包含 `session_policy`、`workspace_policy`、预算、权限、
   `allow_delegation`、`SpecialistSnapshot`、requested/resolved model 与 Executor。
   `reasoning` capability 恰好解析为无工具的 `SharedReadOnly` 运行。
5. ACP delegation 在 `session_policy = New` 时创建 fresh session，支持 cancel/timeout，
   并在成功、失败或取消后 shutdown；需要补齐默认配置的实际解析记录。
6. 现有 Side Chat 只保存在前端内存，并使用会包含 `THINKING`、tool arguments 和
   tool outputs 的 review transcript serializer；不能作为正式 ContextPacket 或
   持久化 Side Answer 底座。
7. Roundtable 已生成普通动态 DAG，复用同一 resolver/scheduler；本次不改变其生成器、
   schema 或执行语义。
8. 参考实现只用于边界核对：ACP 官方 SDK继续作为 session 生命周期底座；外部
   orchestration 项目的 session/default 模式不复制进 Wisp。

## 最小实现切片

### Slice 1：安全 ContextPacket / ContextReceipt

- 在 `wisp-core` 增加纯 builder 与序列化类型。
- 当前问题保持独立字段；父会话只纳入有稳定 seq 的可见 User/Assistant 内容。
- scope 固定为 `question_only`（默认）、`recent_visible_8`、`full_visible`；receipt
  保存实际 scope 与 message sequence。
- `System`、reasoning、assistant raw tool calls、raw tool messages 全部排除；
  `attempt_completion` 的可见最终文本按 Assistant 纳入。
- 对 JSON 引号键值、`*_TOKEN/*_KEY/*_SECRET`、带空格的引号秘密、Bearer token、
  常见 token 前缀和完整 PEM private-key block 做确定性脱敏并在 receipt 计数。
- 接受用户显式引用、同父会话内不超过 8000 bytes 的完整 UTF-8 文本 Artifact 与前序
  Side Answer；超限、非文本或跨会话 Artifact 显式拒绝，不自动纳入任何 AgentResult。
- 记录字符数、token 估计、SHA-256、纳入 ID/seq、排除计数与
  `complete | degraded | blocked`。
- 超过固定字符预算时返回 `blocked`；不截断、不自动摘要、不启动 runtime。

### Slice 2：Specialist + Executor resolver 与 one-shot runtime

- 新增 `ask_agent_once` Tauri 入口，仍通过现有
  `CapabilityRegistry -> AgentSpec -> DelegationExecutor`。
- 每次创建新的单步骤 workflow、attempt 和 fresh child session/frame。
- 固定 `session_policy = New`、`workspace_policy = SharedReadOnly`、
  `allow_delegation = false`、`reasoning` capability、明确 JSON answer contract
  和有界预算/timeout。
- Native/ACP 均为 `max_tool_calls = 0`。ACP 使用 fresh 空临时 cwd，不挂 MCP bridge、
  不保存可复用 binding；首个可观察 ToolCall 立即 cancel/failed。
- Native/ACP 都记录 requested/resolved model、reasoning、Executor、权限与
  fallback/preset warning；不记录 secret。
- workflow 先持久化并原子预占 `Running`，再返回 `accepted + workflow_id` 并通过现有
  scheduler 后台执行；durable acceptance 后可立即 Stop，无 attempt 时直接取消
  workflow，不依赖固定轮询窗口。pre-start 退出由现有 restart recovery 标为 failed。
- 用户点击 Ask 即批准这一份无工具只读 snapshot；不会改变父会话的 delegation
  toggle。

### Slice 3：持久化 Side Answer

- 继续使用 `agent_workflows`、`agent_workflow_steps` 和
  `agent_workflow_attempts`，不增加 SQL 表。
- 新增 list command，从 attempt request/result 恢复问题、answer、receipt、
  resolution、status、session ID、usage 和错误。
- 成功、失败、取消和 timeout 都显示可恢复卡片；Side Answer serializer 只读取
  answer/receipt/resolution，不暴露 child reasoning 或 raw tool evidence。

### Slice 4：显式采纳与手工串联

- Side Answer 卡片提供“加入讨论”，只把安全 answer 作为带来源的 main composer
  quote 暂存；点击前不调用 `send_message`、不改父 transcript。
- “作为另一个 Agent 的输入”只暂存明确的 attempt ID；下一次 Ask 才把对应 answer
  纳入 ContextPacket。
- 默认不自动把第一个结果交给第二个 Agent。
- “保存为 Artifact”只把 safe answer 写入 Wisp app-data，并使用现有 Artifact/
  Research Graph 表登记到父会话；不写 project workspace。
- “记录为 Decision”只持久化 safe answer、attempt ID 与 ContextReceipt hash，
  不复用 raw child transcript/evidence serializer。
- Artifact/Decision 使用 `attempt_id + kind` 稳定身份；重复、并发和重开 Store 后
  重试返回同一 ID。前端请求期间禁用相应按钮。
- draft、quotes、Artifacts、prior results 与 active workflow 按父 session 隔离；异步
  Artifact/Side Answer 列表使用 generation guard 阻止跨会话及 A→B→A 旧响应覆盖。
  blocked/provider error 不清空，外部快捷 Ask 失败也不覆盖既有 Side draft；只有
  durable accepted 后才清空已提交内容。

## 12 条验收与机械证据

1. 两个 Specialist：resolver/unit + Playwright 从同一选择器分别调用。
2. fresh ID：fake delegator 连续运行断言 attempt、request、child/session ID 不同。
3. 当前问题一次：ContextPacket/prompt serialization 单元测试。
4. 隐藏内容为零：system/reasoning/tool args/tool outputs 排除测试。
5. Receipt 完整：message seq、reference/artifact/result ID、hash/status round-trip。
6. 超限可见：builder blocked 测试与 UI blocked/error 展示，不检查截断尾部。
7. 默认隔离：Playwright 在采纳前断言没有 `send_message`，父 composer 未改变。
8. 手工串联：第二次请求仅在显式选择后出现前序 attempt ID。
9. 解析记录：Native/ACP metadata 与 fallback warning 单元/command 测试。
10. 终态清理：fake executor/ACP 既有 cancel/timeout/cleanup 测试，加 one-shot
    attempt 终态测试。
11. workspace 不可改：解析结果断言无 tools、无 write/execute/network 且
    `SharedReadOnly`。
12. Roundtable 不回归：保留并运行现有 Roundtable Rust/Playwright 测试。

## 验证顺序

1. `cargo test -p wisp-core context_packet`
2. `cargo test -p wisp-store ask_agent_once`
3. `cargo test -p wisp-tauri ask_agent_once`
4. 相关 Playwright 单测
5. `cargo fmt --all -- --check`
6. `cargo test --workspace`
7. `cd ui && cargo check --target wasm32-unknown-unknown`
8. `cd ../ui-tests && npm ci && npx playwright test`

自动测试只用纯 builder、临时 SQLite、fake delegator 和 mocked Tauri bridge。
真实 provider E2E 不在自动测试中；若未执行，最终报告必须明确标为未验证。

## 实施结果与验证证据

- `ContextPacket`/`ContextReceipt` 三种 scope、扩展 secret redaction、zero-tool
  Native/ACP、空 cwd ACP、durable accepted + background execution、Immediate Stop、
  per-session UI state、Side Answer reload 恢复与 adoption 幂等均已实现。
- 未增加 scheduler、attempt 表、migration、依赖或 lockfile；Ask runtime 固定无工具、
  无写入、`SharedReadOnly`、`allow_delegation = false`。
- 2026-08-01 定向结果：Core ContextPacket 9/9、Store 1/1、Tauri Ask 11/11；
  Ask/Side Answer Playwright 16/16，定向 skip 0。
- `cargo test --workspace` 通过（738 个单元测试，另有 process test；1 个 doc test
  按原配置 ignored）。
- 独立 UI Rust 单元测试 157/157 通过；`wasm32-unknown-unknown` 编译检查通过。
- Playwright mocked Tauri 全套 251 passed、1 个既有 real-Motif 项 skipped、0 failed，
  共 252 项；skip 数未增加，Roundtable 回归通过。
- 2026-08-04 已完成真实 Codex ACP 与 Kimi ACP E2E；Native 自动覆盖通过，但当前安装
  没有可用 Native executor profile，真实 Native E2E 仍未运行。
- 2026-08-02 用户已明确把 `crates/wisp-core/src/delegation.rs` 补入任务白名单；
  本地提交门解除。ACP 路径可进入提交审查；真实 Native 验收完成前，不得称所有
  Executor 均 merge-ready。

## 独立验收清单

总体状态：`PERSONAL_MAIN_ACCEPTED_FOR_ACP / NATIVE_PROFILE_UNAVAILABLE`。以下清单保留为可重跑的
独立验收规范；不要在个人版内安装官方 updater 更新。只使用 dummy secret，不输入真实
credential。

1. **Native / scope**：同一父会话分别运行 `question_only`、`recent_visible_8`、
   `full_visible`，展开 receipt 核对 scope 与实际 sequence；长 full 应 blocked，
   同会话 question-only 应可 accepted。
2. **Dummy secret**：在显式 quote 中放入假的 JSON key、`OPENAI_API_KEY`、带空格的
   quoted password 和 PEM block；receipt 的 redacted 计数应增加，Side Answer 不应复述。
3. **Immediate Stop**：点击 Ask 后 Stop 一出现就点击；最终不得出现 succeeded answer，
   刷新后也不得恢复为 succeeded。
4. **A/B 会话**：A、B 各启动一个慢请求，往返切换；每个会话只显示自己的 Stop、draft
   和结果，一个旧完成事件不得清除另一个 workflow。
5. **ACP**：连续运行两次确认均为 fresh session；询问读取项目文件时不得取得内容。
   若 Wisp 观察到 ToolCall，该次应 failed，且 receipt/result 不得暴露 raw payload。
6. **Adoption**：连续点击/重试 Save as Artifact 与 Record as Decision；同一 attempt
   应返回同一记录，不新增 Artifact version 或 Decision。刷新 App 后再点仍相同。
7. **恢复**：完成一个 Side Answer 后完整退出并重开 App；原卡片、attempt ID、receipt、
   resolution 与终态应从持久记录恢复，不应自动进入父 transcript。

验收记录需保存：日期、App commit、Native/ACP profile、requested/resolved model 与
reasoning、scope、workflow/attempt ID、每项 PASS/FAIL、失败截图或日志。全部 PASS 后再把
状态改为 `USER_ACCEPTED`；当前已经具备真实 ACP 证据，但在配置可用 Native profile 前，
不得声称所有 Executor 均完成真实验收。

## 2026-08-04 独立验收记录

### 验收构建与必要修复

- 分支：`codex/ask-agent-once-v0`；验收运行起点 HEAD 为 `f796965`。下述验收修复与本
  记录归入同一个后续本地提交，因此正式复核不能只停在该起点 commit。
- `max_tool_calls = 0` 现被 Store 视为合法的严格无工具预算；token、cost 与 wall time 的
  零值仍然拒绝。
- Ask Agent once 不再使用 Wisp 的 8,000-token/500,000-microunit 执行门槛；仍固定
  `tools=0`、`write=false`、`execute=false`、`network=false`、
  `allow_delegation=false` 和 90 秒 timeout。该策略只作用于 Ask Agent once，不改变
  Delegation、Roundtable 或普通 reasoning 的预算。
- ACP 文本解析改为优先读取标准 v1 `content.text`，并兼容旧嵌套/顶层 `text`。修复前
  真实 Codex/Kimi 已经返回内容，但 Wisp 会把它误解析为空 Side Answer。

### 真实 ACP 结果

- **Kimi ACP：PASS**。workflow `ask-once-1785816297565-916105932`，attempt
  `7d1d08f6-c484-494d-8495-5988e6d98e59`，fresh session
  `session_28aa8422-0c00-4504-bf5a-7bbb64c3727b`；终态 `succeeded`，tool calls 为 0。
- **Codex ACP：PASS**。workflow `ask-once-1785816639598-447159036`，attempt
  `bd5584e2-f21d-462d-8430-90da7d3e9beb`，fresh session
  `019fcaf7-942d-7a13-aa3c-00706cf61f69`；resolved model 为 `GPT-5.6-Sol`、reasoning
  为 `Xhigh`，终态 `succeeded`，tool calls 为 0。该请求实际输入约 25,430 tokens，证明
  旧 8,000-token Wisp gate 会错误阻断可正常处理的 ACP 请求。
- **Fresh session：PASS**。成功、取消与历史失败尝试的 ACP session/child frame 均不同，
  未复用持久子会话。
- **Immediate Stop：PASS**。workflow `ask-once-1785816568790-829525072` 最终为
  `cancelled`；重载后未变成 succeeded。
- **ContextReceipt：PASS**。`question_only` receipt 显示纳入序列为空、引用/Artifact/
  AgentResult 均为 0、hidden/raw 为 0、redacted 为 0，并保存 executor、resolved model、
  reasoning、只读 policy 与 content hash。
- **默认隔离与显式采纳：PASS**。Side Answer 只出现在右侧面板；“加入讨论”仅加入
  composer attachment，没有自动发送父消息。“保存为 Artifact”和“记录为 Decision”
  各重复点击两次仍各只有一条记录，稳定 ID 分别为
  `ask-agent-once-artifact-5de4468ddc0170bc55e90ccc306c8b77ceba2703437aed47c711ed61a25dffdb`
  与
  `ask-agent-once-decision-5de4468ddc0170bc55e90ccc306c8b77ceba2703437aed47c711ed61a25dffdb`。
- **恢复与 A/B 隔离：PASS**。完整退出并重开 App 后，成功卡片、receipt、resolution、
  Artifact 与 Decision 均恢复；切换到另一父会话时不显示本会话卡片，切回后恢复。
- **Native：环境前置条件未满足**。选择 `Native · Default` 时在创建 workflow 前返回
  `unknown or unavailable executor profile: native`；未产生 Native attempt。此项不是已
  观察到的 Ask runtime 失败，但阻止当前版本声称真实 Native provider 已通过。

### 验证证据

- `cargo test -p wisp-store`：79/79；`cargo test -p wisp-tauri ask_agent_once`：11/11；
  新增标准 ACP v1 文本解析测试通过。
- `cargo test --workspace`、`cargo fmt --all -- --check`、`git diff --check` 与 UI
  `wasm32-unknown-unknown` check 全部通过。
- 完整 Playwright：251 passed、1 个既有测试 skipped、0 failed。首次运行仅因 PATH 中
  缺少 `trunk` 未启动测试；使用 Pixi 提供 `trunk` 后全套通过。
- 该次 2026-08-04 验收没有执行 fetch、merge、rebase、push、PR、删除、依赖更新或
  updater 操作，也未读取或写入 credential。验收用 Artifact/Decision 与历史失败卡片
  按持久化语义保留，未清理；后续合并与 push 见下一节。

## 2026-08-06 个人主线收尾记录

- Ask Agent Once 已 fast-forward 合并到个人产品线
  `codex/personal-acp-roundtable`，当前验收提交为
  `54bf7af71157cf3a0f5c202a38290811b7945e45`；个人 fork 的同名远端跟踪引用已在
  本次 push 后与本地一致。未向上游创建 PR。
- `04cb0e3` 允许在首条 ACP 消息发送前回到 Default，并保留草稿和附件；首条 ACP
  消息发送后切回 Default 会新建 Native 会话，避免在一个会话中混用两套 Harness。
  `1d26c80` 增加切换后仍能发送的 UI 回归覆盖。
- `54bf7af` 将公开 scope 固定为 `recent_visible_8`，同时只为旧的
  `recent_visible8` 输入保留反序列化 alias，修复前后端枚举不一致导致的请求失败。
- 真实 Codex ACP（GPT-5.6-Sol · Xhigh）以 `recent_visible_8` 成功返回
  `[BIO-731]。先做小规模试验，再决定是否扩大。`；`ContextReceipt` 为
  `complete`，纳入消息序列 `[1, 2]`，工具调用为 0。用户随后通过“加入讨论”将
  该结果作为显式引用送入父会话，证明默认隔离和手工采纳闭环可用。
- 用户已确认该 ACP 路径验收成功并批准合并。当前环境仍没有可用 Native profile，
  因此状态只能写为 `PERSONAL_MAIN_ACCEPTED_FOR_ACP / NATIVE_PROFILE_UNAVAILABLE`，
  不能宣称所有 Executor 均完成真实 E2E。
- 该提交的 macOS 验收包为 arm64、应用版本 `0.27.0`。个人构建仍使用上游
  `science.wisp-science` bundle identifier、官方 Release 地址和签名 updater feed；
  未建立个人 feed 前不得通过应用内更新安装官方版本。
- 本次知识收尾没有重新运行 Cargo、WASM 或 Playwright；此前的全量自动化证据保留
  在本计划的 2026-08-04 记录中，2026-08-06 新增行为由相应回归测试源码和真实 UI
  验收覆盖。未来同步上游或发布个人构建时仍须在目标 HEAD 重跑完整门禁。
