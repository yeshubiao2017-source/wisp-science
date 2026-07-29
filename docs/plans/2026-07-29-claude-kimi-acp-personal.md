# Claude / Kimi ACP 个人版适配计划

## 目标

在个人 fork 中继续现有 ACP conversation participants MVP，让本机已经安装并登录的
Codex、Claude Code 和 Kimi Code 可以复用各自订阅，在同一个 Wisp 可见会话中由用户
逐轮 `@` 点名发言。

本轮只解决真实兼容性和可用性问题，不向上游提交，也不扩展为自动 `@all`、无限
roundtable 或 Agent 主动互相调用。

## 已确认基线

- Codex、Claude Code、Kimi Code 均已在本机安装。
- Claude 通过 `@agentclientprotocol/claude-agent-acp` 进入 ACP。
- Kimi Code 原生使用 `kimi acp`，无需额外适配器。
- Wisp 已保存三条独立 ACP profile；SQLite 不保存这些 CLI 的订阅 token。
- `codex/acp-conversation-participants` 已实现一个父会话、多个隐藏 ACP session 和
  每轮一个显式 participant 的共享上下文增量。

## 范围

1. 从现有多参与者实现建立个人集成分支，并同步当前上游 `main`。
2. 使用绝对 executable path 验证 Finder 启动的 macOS App 不依赖交互式 shell PATH。
3. 分别完成 Claude/Kimi 的 ACP `initialize`、必要鉴权、session 创建和真实短消息。
4. 在普通 Wisp 父会话依次执行：
   - `@Codex` 提出一个短方案；
   - `@Claude` 审阅上一轮；
   - `@Kimi` 综合前两轮。
5. 仅在真实测试暴露兼容性缺口时做最小代码修改，并补充自动化回归测试。
6. 构建个人 macOS App，推送个人 fork，不创建上游 PR。

## 非目标

- `@all` 并行发送、自动主持、自动终止或预算调度；
- HTTP API 模型冒充订阅型 Agent；
- 读取浏览器 Cookie、CLI token、Keychain 密钥或私有网页接口；
- 把 Claude/Kimi 名称硬编码进 participant 路由；
- 自动修改用户的 Claude/Kimi 配置文件。

## 机械验收

1. `Test Connection` 对 Claude ACP 和 Kimi ACP 均显示实际 implementation/ACP 版本。
2. Claude/Kimi 各完成一次短消息，并保留 Agent 标签和 session provenance。
3. 同一父会话的 A → B → C 流程可见；B 能看到 A，C 能看到 A+B。
4. 再次点名 A 时只发送其未见增量，既有 participant 单元测试继续通过。
5. 应用重启后父会话、participant binding 和消息仍能恢复。
6. `cargo fmt --all -- --check`、`cargo test --workspace`、
   `cd ui && cargo check --target wasm32-unknown-unknown` 和相关 Playwright 测试通过。
7. 真实 macOS App 完成手工验收；不以 Chromium mock 代替。

## 参考实现

- Claude Agent ACP：<https://github.com/agentclientprotocol/claude-agent-acp>
- Kimi Code ACP：<https://github.com/MoonshotAI/kimi-code>
- Tutti shared workspace：<https://github.com/tutti-os/tutti>

## 状态

- [x] 本机 CLI、已保存 profile 与既有 participant 分支审计
- [x] 官方 ACP 接法和参考实现核对
- [x] 同步当前上游 `main`
- [x] Claude/Kimi ACP 连接与鉴权（分别真实返回 `WISP_CLAUDE_OK` 与 `WISP_KIMI_OK`）
- [x] 同一父会话真实 A → B → C 验收（Kimi 同时读到 `[A_CODEX]` 与 `[B_CLAUDE]`）
- [x] 必要兼容性修复与自动化测试（Rust、WASM 与 Playwright 全量验证通过）
- [x] macOS 构建与重启恢复验收（三个 participant 标签和消息均恢复）
- [x] 推送个人 fork（不创建上游 PR）
