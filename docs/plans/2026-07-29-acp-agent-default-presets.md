# ACP Agent 默认模型与思考配置计划

## 问题

Wisp 已能在一个已启动的 ACP session 内调整 Agent 公布的 `configOptions`，
但这些选择只属于当前 session。用户下一次通过 `@` 调用同一个 Agent 时，
无法提前知道会使用哪个模型和思考强度，也无法在 Agent 设置中保存可复用的
默认值。

## 参考设计

Tutti 将三层状态分开：

1. 每个 Agent target 的持久默认值；
2. 当前 composer/session 的显式覆盖；
3. provider 最终解析出的实际生效值。

Wisp 第一版沿用这个边界，但不复制 Tutti 的完整 model catalog。ACP Agent
仍是配置选项的唯一权威来源，Wisp 只保存 Agent 实际公布过的 option id、
value 和显示标签。

## 语义

- “默认配置”是可随时修改的持久 preset，不是只能设置一次。
- 修改入口为“设置 → 模型 → ACP Agents → 具体 Agent”。
- 默认配置只在创建新的 ACP session 时应用；不会悄悄改变已经存在的
  session。
- 当前 session 仍可在发送区模型菜单中临时覆盖。
- `@` 参与者标签显示保存的默认摘要；Agent 回复保存并显示该 session
  实际生效的配置快照。
- 如果 Agent 升级后不再公布某个已保存选项，Wisp 跳过该项、使用 Agent
  默认值，并明确提示，而不是把过期值发给 Agent。

## 验收标准

1. 已保存的 ACP Agent 可以读取它当前公布的模型、推理强度或 Thinking
   选项，并保存为该 Agent 的默认 preset。
2. preset 可修改，也可逐项恢复为“由 Agent 决定”。
3. 新建 direct ACP session 和新的隐藏 `@` participant session 会在首条
   prompt 前应用 preset；已有 session 保持不变。
4. `@` 标签至少显示 `Agent · Model · 思考强度` 中已配置的部分。
5. assistant 消息的 `model_name` 保存实际 session 配置摘要，历史消息不会
   因后来修改 preset 而变。
6. 过期 preset 有可见警告，且不会阻止其余有效项和本轮请求。
7. Rust、WASM 和 Playwright 相关测试通过。

## 非目标

- 不在 Wisp 中硬编码 Codex、Claude、Kimi 的具体模型 ID。
- 不建设跨 provider 的统一 model catalog。
- 不让修改 preset 自动重写或重启已有 session。
- 不在本次改动中实现多 Agent 自动编排或轮流发言。

## 状态

- [x] 审计 Tutti 的默认值、验证和实际值分层
- [x] 冻结 Wisp 第一版语义与验收标准
- [x] 实现 ACP 默认 preset 的发现、保存和新 session 应用
- [x] 实现 `@` 标签与 assistant 实际配置快照
- [x] 完成自动化与 macOS 手动验收

## 验证记录

- `cargo fmt --all -- --check`
- `cargo test --workspace`
- `cargo check --manifest-path ui/Cargo.toml --target wasm32-unknown-unknown`
- Playwright：235 passed，1 skipped，0 failed
- macOS 隔离 QA 包：Codex ACP 动态发现模型与 `reasoning_effort`，保存
  `GPT-5.6-Sol · High` 后，在 Agent 卡片、发送区选择器和 `@` 标签中一致显示
