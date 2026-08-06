# Wisp Science 个人 fork 维护说明

## 定位

本文件是个人产品线的操作性事实入口。Agent/Harness/DAG 的概念学习笔记见
[`wisp-agent-harness-dag-learning-notes.zh-CN.md`](wisp-agent-harness-dag-learning-notes.zh-CN.md)，
Ask Agent Once 的详细合同与验收证据见
[`superpowers/plans/2026-07-31-ask-agent-once-v0.md`](superpowers/plans/2026-07-31-ask-agent-once-v0.md)。

## 当前本地快照

- 日期：2026-08-06。
- 个人产品线：`codex/personal-acp-roundtable`。
- 验收 HEAD：`54bf7af71157cf3a0f5c202a38290811b7945e45`。
- 个人 remote：`fork`，即 `yeshubiao2017-source/wisp-science`。
- 上游 remote：`origin`，即 `xuzhougeng/wisp-science`。
- 本地 `fork/codex/personal-acp-roundtable` 与上述 HEAD 一致；本轮 push 已成功。
- 应用源码与验收包版本：`0.27.0`；验收包为 macOS arm64。

上述 remote 状态只表示最后一次成功 push 后的本地跟踪事实。开始下一次上游同步前，
必须重新只读核对远端、分支、worktree 和工作区，不能沿用本文中的提交差值。

## 个人产品边界

个人线保留四类能力：

1. ACP Agent 默认模型、reasoning/Thinking preset 与实际配置快照；
2. 首条消息发送前准备 ACP session，并允许误选后安全回到 Default；
3. 用户主持的 ACP shared-conversation participants，作为个人实验功能；
4. Ask Agent Once：`Specialist + explicit ContextPacket + fresh Executor + durable Side Answer + explicit adoption`。

Roundtable 是 bounded/auditable DAG；Ask Agent Once 是一次性专家会诊；persistent
participant 是用户主持的长期会话实验。三者不能写成同一种“多 Agent 群聊”。上游已
接受 Roundtable，但关闭了 persistent participant PR；后者不应成为上游核心依赖。

专业 BioAgent、CNS Editor 等应优先构建为 versioned Specialist/Profile，加上 Skills、
MCP、Validators、Gold Evals 和输出契约，而不是继续扩大 Wisp 核心分叉。

## Ask Agent Once 当前状态

- 真实 Codex ACP 与 Kimi ACP 已通过 fresh、no-tools、read-only one-shot 验收。
- 2026-08-06 在 HEAD `54bf7af` 上完成 `recent_visible_8`、`ContextReceipt` 和
  “加入讨论”真实验收。
- 用户已批准合并并推送个人主线。
- 当前环境没有可用 Native executor profile；Native E2E 仍为 `pending`。
- Side Answer 默认不进入父会话、Decision 或长期 Memory；只有用户显式操作才采纳。
- Ask Agent Once 不按 ACP 上报的内部 token usage 设置 Wisp token/cost gate，但仍有
  90 秒 timeout、Stop、ContextPacket 大小、provider context window、账号与速率限制。

## Updater 红线

个人 App 仍使用：

- bundle identifier：`science.wisp-science`；
- 官方 Release：`xuzhougeng/wisp-science`；
- 官方签名 updater feed。

因此，在个人构建中点击安装官方更新，可能用官方 App 替换个人 App。Git 源码不会丢，
但安装包中的个人功能会消失。建立独立 bundle identifier、签名密钥、Release 资产和
updater feed 之前，不得在个人版中安装应用内官方更新。

## 上游同步流程

1. 把 `origin/main` 视为只读上游基线，不在旧根目录 `my-build` 上开发个人功能。
2. 从个人主线建立临时 integration branch；在该分支完整吸收一个明确的上游基线。
3. 优先吸收安全、数据迁移、兼容性和生命周期修复；不要只复制可见 UI 文件。
4. 解决冲突后运行格式、Rust workspace、UI WASM、Playwright 和真实 macOS 验收。
5. 至少重跑一次真实 ACP；配置 Native profile 后再补一次真实 Native。
6. 验证通过后才把 integration branch 晋升到个人主线。
7. 通用 feature/bug 从最新上游另建小分支，单独提交个人 fork 和上游 PR；不要把整条
   个人产品线提交上游。

## 验证门禁

代码或上游同步发生变化时，按风险从窄到宽运行：

```bash
cargo fmt --all -- --check
cargo test --workspace
cd ui && cargo check --target wasm32-unknown-unknown
cd ../ui-tests && npm ci && npx playwright test
```

UI/Harness 生命周期不能只用 mocked Playwright 证明；还要记录真实 App commit、profile、
requested/resolved model、reasoning、scope、workflow/attempt ID 和 PASS/FAIL。

## 当前待办

- 配置可用 Native profile，补 Ask Agent Once Native E2E。
- 在独立 integration branch 评估当前上游；开始前重新获取实时远端事实。
- 若个人 App 要长期安装使用，建立独立 bundle identifier、签名和 updater feed。
- 专业 Agent 能力继续放到 Skills/MCP/Validators/Evals 层。
