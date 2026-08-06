# Wisp Science 个人 fork 维护说明

## 定位

本文件是个人产品线的操作性事实入口。Agent/Harness/DAG 的概念学习笔记见
[`wisp-agent-harness-dag-learning-notes.zh-CN.md`](wisp-agent-harness-dag-learning-notes.zh-CN.md)，
Ask Agent Once 的详细合同与验收证据见
[`superpowers/plans/2026-07-31-ask-agent-once-v0.md`](superpowers/plans/2026-07-31-ask-agent-once-v0.md)。

## 当前本地快照

- 日期：2026-08-07。
- 个人产品线：`codex/personal-acp-roundtable`，恢复点与本地 `fork/codex/personal-acp-roundtable` 均为 `a2c1a5e92d200188e79b389176683e842c37980b`。
- 最近一次个人行为验收参考：`54bf7af71157cf3a0f5c202a38290811b7945e45`；它不是本轮同步目标，也未被改写。
- 个人 remote：`fork`，即 `yeshubiao2017-source/wisp-science`；上游 remote：`origin`，即 `xuzhougeng/wisp-science`。
- 本轮固定上游：`5a7eb7d9a6baf7cf12c0b67a4fddc8bc555e6ea9`。
- 临时候选：`codex/integrate-upstream-20260807-5a7eb7d`；功能/格式 checkpoint 为 `ead777a21e41e7687943ee7e8512d4276edaa6d2`，应用源码版本 `0.34.0`。
- 状态：Rust workspace、WASM、MCP smoke、migration/ACP/delegation/updater 定向检查通过；完整 Playwright 被 Chromium 原生崩溃阻塞，真实 Codex/Kimi ACP 均为 `ACP_HANDSHAKE_OK / AUTH_REQUIRED`，因此不得晋升。
- 本轮 push、PR、个人主线晋升、分支/worktree 删除和 updater 安装均为 `0`。

执行证据见 [`superpowers/plans/upstream-integration/PROGRESS.md`](superpowers/plans/upstream-integration/PROGRESS.md) 与同目录 `BLOCKED.md`。上述 remote 状态只表示本轮核对时的本地跟踪事实；再次同步或晋升前仍须重新核对。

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

- 个人行为参考 `54bf7af` 曾完成真实 Codex/Kimi fresh、no-tools、read-only one-shot、`recent_visible_8`、`ContextReceipt` 和“加入讨论”验收。
- 当前上游整合候选没有复用或复制旧 App 数据。隔离环境中的 Codex/Kimi 只完成 ACP v1 真实握手，均要求新认证，故当前候选的 Ask、participant、Roundtable 真实 E2E 仍为 blocked。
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

当前整合候选已把个人构建改成 check-only：仍可查询版本与 Release notes，但返回
`install_supported=false`、`install_disabled_reason=personal_build`；前端不显示安装控件，
backend 的 `download_update` / `install_update` 直接拒绝。只有显式
`official-updater-install` feature 才进入官方安装路径。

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
- 在隔离 App 中完成 Codex/Kimi 认证后，补当前候选的 Ask、participant、最小 Roundtable 真实 E2E。
- 解决或绕开已证明也影响固定上游的 Chromium headless-shell 原生崩溃，并完整运行 323 项 Playwright；不得以 skip、减少测试或放宽断言替代。
- 上述门禁全部通过且用户单独批准后，才可用 `--ff-only` 晋升个人主线。
- 若个人 App 要长期安装使用，建立独立 bundle identifier、签名和 updater feed。
- 专业 Agent 能力继续放到 Skills/MCP/Validators/Evals 层。
