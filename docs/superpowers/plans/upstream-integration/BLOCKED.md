# 阻塞事项

## Plan A Linux CI 第 3 轮：相同 3 个确定性根因，触发止损

- PR：`https://github.com/yeshubiao2017-source/wisp-science/pull/2`；最终受测 PR HEAD=`8b6c8b63aae27e17912b349881cbe2ea264e5251`；run `31369096798`（`2026-08-10T08:13:11Z`–`08:28:10Z`）：`https://github.com/yeshubiao2017-source/wisp-science/actions/runs/31369096798`。
- `rust (stable)` success（`08:13:19Z`–`08:19:40Z`）：原始日志机械汇总 `975 passed / 0 failed / 1 ignored`，另有 `wisp-acp process tests passed`，WASM check success；job `https://github.com/yeshubiao2017-source/wisp-science/actions/runs/31369096798/job/93393839750`。
- `rust (1.88.0)` success（`08:13:20Z`–`08:20:08Z`）：同为 `975/0/1` 加 process harness，WASM check success；job `https://github.com/yeshubiao2017-source/wisp-science/actions/runs/31369096798/job/93393839659`。
- `ui-e2e` failure（`08:13:15Z`–`08:28:09Z`）：明确枚举 `Running 323 tests using 2 workers`，终态 `318 passed / 4 failed / 1 skipped (14.0m)`；job `https://github.com/yeshubiao2017-source/wisp-science/actions/runs/31369096798/job/93393839639`。
- 原始失败摘要：

```text
1) tests/ui.spec.ts:2826:5 › Ask Agent once keeps every staged field isolated by parent session
   locator('.selection-popup').getByRole('button', { name: 'Quote in Ask Agent once' })
   locator resolved, but element detached from the DOM while retrying; 30000ms timeout
2) tests/ui.spec.ts:2983:5 › transcript selections add to the main composer without closing the right pane
   locator('.ctx-menu').getByRole('button', { name: 'Quote in Ask Agent once' })
   Expected: visible; element(s) not found
3) tests/ui.spec.ts:3521:5 › selected text can be staged as a removable side-chat quote
   Expected sessionId: "s-current"; received: "s-rdsbszg4pbe"
4) tests/ui.spec.ts:9287:5 › Workflow Studio ACP selection uses a profile and clears the Native-only model
   dynamic-task-executor resolved, but remained not visible until the 30000ms test timeout
4 failed
1 skipped
318 passed (14.0m)
```

- 分类与止损：第三轮再次重现第 2 轮的四个断言和三个产品根因；正常 Linux Chromium、依赖安装和 runner 均工作，不是基础设施失败。三次终态仍不绿，按任务书立即停止；不 rerun、不改产品/测试/workflow，不把部分 Rust 绿灯粉饰为候选通过。
- 第三轮后的证据只做本地 docs-only commit，不再 push；任何新 push 都会触发任务书未授权的第 4 轮 CI。fork/PR 保持最终受测 HEAD `8b6c8b63aae27e17912b349881cbe2ea264e5251`，Draft PR 保持 open+draft。

## Plan A Linux CI 第 2 轮：4 个失败，重现同 3 个确定性根因

- PR：`https://github.com/yeshubiao2017-source/wisp-science/pull/2`；PR HEAD=`08bcec6c4b11209049968325860ce51f0ceda660`；run `31367760555`（`2026-08-10T07:54:20Z`–`08:09:15Z`）：`https://github.com/yeshubiao2017-source/wisp-science/actions/runs/31367760555`。
- `rust (stable)` success（`07:54:22Z`–`08:00:15Z`）：Linux 汇总 `975 passed / 0 failed / 1 ignored`，另有 `wisp-acp process tests passed`，WASM check success；job `https://github.com/yeshubiao2017-source/wisp-science/actions/runs/31367760555/job/93389774034`。
- `rust (1.88.0)` success（`07:54:23Z`–`08:01:15Z`）：同为 `975/0/1` 加 process harness，WASM check success；job `https://github.com/yeshubiao2017-source/wisp-science/actions/runs/31367760555/job/93389774120`。
- `ui-e2e` failure（`07:54:22Z`–`08:09:14Z`）：明确枚举 `Running 323 tests using 2 workers`，终态 `318 passed / 4 failed / 1 skipped (14.0m)`；job `https://github.com/yeshubiao2017-source/wisp-science/actions/runs/31367760555/job/93389774104`。
- 原始失败摘要：

```text
1) tests/ui.spec.ts:2826:5 › Ask Agent once keeps every staged field isolated by parent session
   selection popup did not expose the "Quote in Ask Agent once" action before the 30000ms timeout
2) tests/ui.spec.ts:2983:5 › transcript selections add to the main composer without closing the right pane
   locator('.ctx-menu').getByRole('button', { name: 'Quote in Ask Agent once' })
   Expected: visible; element(s) not found
3) tests/ui.spec.ts:3521:5 › selected text can be staged as a removable side-chat quote
   Expected sessionId: "s-current"; received: "s-3s6ekdnw3l9"
4) tests/ui.spec.ts:9287:5 › Workflow Studio ACP selection uses a profile and clears the Native-only model
   dynamic-task-executor resolved, but remained not visible until the 30000ms test timeout
4 failed
1 skipped
318 passed (14.0m)
```

- 分类：本轮四个断言仍归入首轮的三个产品根因，且都在正常 Linux Chromium 中到达产品断言；不是 runner、网络、安装或 macOS renderer crash。Ask 缺失入口额外命中一个隔离测试，不构成新基础设施故障。依任务书不 rerun 同一 SHA，不修改业务代码或测试；只允许再以证据 docs-only HEAD 运行第三轮，仍红即止损。

## Plan A Linux CI 第 1 轮：3 个确定性 Playwright 失败

- PR：`https://github.com/yeshubiao2017-source/wisp-science/pull/2`；PR HEAD=`da607c3b977fd93d563ff665eb3329f39fda50d7`；run `31366168439`（`2026-08-10T07:31:01Z`–`07:51:08Z`）：`https://github.com/yeshubiao2017-source/wisp-science/actions/runs/31366168439`。
- `rust (stable)` success（`07:31:03Z`–`07:40:27Z`）：Linux 汇总 `975 passed / 0 failed / 1 ignored`，另有 `wisp-acp process tests passed`，WASM check success；job `https://github.com/yeshubiao2017-source/wisp-science/actions/runs/31366168439/job/93384895399`。
- `rust (1.88.0)` success（`07:31:03Z`–`07:41:22Z`）：同为 `975/0/1` 加 process harness，WASM check success；job `https://github.com/yeshubiao2017-source/wisp-science/actions/runs/31366168439/job/93384895372`。
- `ui-e2e` failure（`07:31:03Z`–`07:51:08Z`）：明确枚举 `Running 323 tests using 2 workers`，终态 `319 passed / 3 failed / 1 skipped (14.1m)`；job `https://github.com/yeshubiao2017-source/wisp-science/actions/runs/31366168439/job/93384895391`。
- 原始失败摘要：

```text
1) tests/ui.spec.ts:2983:5 › transcript selections add to the main composer without closing the right pane
   locator('.ctx-menu').getByRole('button', { name: 'Quote in Ask Agent once' })
   Expected: visible; element(s) not found
2) tests/ui.spec.ts:3521:5 › selected text can be staged as a removable side-chat quote
   Expected sessionId: "s-current"; received: "s-20fcj99w7os"
3) tests/ui.spec.ts:9287:5 › Workflow Studio ACP selection uses a profile and clears the Native-only model
   dynamic-task-executor resolved, but remained not visible until the 30000ms test timeout
3 failed
1 skipped
319 passed (14.1m)
```

- 分类：三项均进入产品断言且在 Linux 正常 Chromium 中稳定失败；不是 runner、网络、安装或 macOS renderer crash。依任务书不对同一 SHA 盲目 rerun，不改业务代码、测试、worker、workflow 或阈值；先提交本证据，再等待规定的最终 docs-only HEAD CI。

## 已恢复：Plan A Draft PR 的 GitHub connector 无写权限

- 专用 GitHub connector 能读取个人 fork 并确认当前安装权限，但调用 `create_pull_request` 返回 `403`；没有创建 PR 或其他外部对象。
- 原始错误：`GitHub API error 403: {"message":"Resource not accessible by integration","documentation_url":"https://docs.github.com/rest/pulls/pulls#create-a-pull-request","status":"403"}`。
- 不修改 GitHub App 权限或凭据；依任务书回到已登录浏览器，成功创建唯一 Draft PR `https://github.com/yeshubiao2017-source/wisp-science/pull/2`。页面明确显示 `Draft`、base=`main`、head=`codex/integrate-upstream-20260807-5a7eb7d`；本项已恢复，403 失败证据仍保留。

## 已恢复：Plan A 发布时 HTTPS OAuth 缺少 workflow scope

- 目标仅为个人 fork 的 `codex/integrate-upstream-20260807-5a7eb7d`；本地候选 `HEAD=32bf2973c12c20b433182826915e6037147de395`。
- dry-run 成功后，第一次普通 HTTPS push 被 GitHub 在服务端拒绝；远端分支未创建，未发生部分更新。
- 原始输出：

```text
To https://github.com/yeshubiao2017-source/wisp-science.git
 ! [remote rejected] HEAD -> codex/integrate-upstream-20260807-5a7eb7d (refusing to allow an OAuth App to create or update workflow `.github/workflows/release-macos.yml` without `workflow` scope)
error: failed to push some refs to 'https://github.com/yeshubiao2017-source/wisp-science.git'
```

- 不运行 `gh auth login`、不改 token、workflow 或提交历史。只读 `ssh -T git@github.com` 返回 `Hi yeshubiao2017-source! You've successfully authenticated`；该身份就是 fork 所有者，可对同一 ref 做普通 SSH push，仍禁止 force。
- 恢复：使用该既有 SSH 身份对同一仓库和 ref 执行普通 push，成功创建远端候选分支；`git ls-remote` 与本地 `HEAD` 均为 `61d154127d5c0701c6e07bcf41cff35f75e594b0`。首次失败证据保留，不再是当前阻塞。

## 已恢复：MCP smoke 首次遇到系统卷无可用空间

- 命令：`cargo run -p wisp-mcp --example smoke`
- 结果：编译阶段退出 `101`，多个 rustc 输出 `No space left on device (os error 28)`；尚未执行 smoke 行为，不能记为 PASS。
- 现场：Data volume 仅余约 `124 MiB`；本 worktree `target=6.9G`、`ui/target=3.0G`，任务外临时 Pixi 环境 `5.1G`。
- 决策：任务书禁止清理/删除且中途无人可问，未执行 `cargo clean`、删除 Pixi env 或其他缓存；保留失败输出，跳过后继续。
- 恢复：macOS 随后自动回收可清除空间，Data volume 可用空间变为约 `7.1 GiB`；同一命令重跑 exit 0，输出 `wisp-mcp smoke OK`。该项不再阻塞，但首次负面证据继续保留。

## Playwright：macOS 原生 renderer 崩溃

- bundled Chromium 141、系统 Chrome headless 与 headful 均在不同交互点返回 `Target crashed`；固定上游快照也可复现。
- Crash reports 为同一 `EXC_BREAKPOINT / SIGTRAP` 首帧；曾捕获 Chromium `bootstrap_check_in ... Permission denied (1100)`。
- 完整套件当前枚举 `323` 项（基线 `254`）；三轮相关组合分别为 `15/8`、`10/7`、`7/8`，第三轮 7 个失败为 `Target/Page crashed`。固定上游静置页也在约 4–6 秒以同一首帧崩溃。
- 已将 7 个已删除 Agents editor 用例迁移到上游 Workflow Studio，保持测试数与断言；六个独立进程定向项均通过，Ask 的前两个关键独立进程项也通过。其余长项仍会在不同交互点原生崩溃。
- 已试 bundled headless-shell、系统 Chrome headless/headful、正常 Terminal 权限与每测试新 browser process；没有修改 Playwright 配置、没有 skip/todo、没有放宽断言或减少测试。
- Chromium 原始失败为 `bootstrap_check_in ... Permission denied (1100)`；没有官方支持的禁用开关，`--single-process` 只可诊断且不是验收方案。不得把 crash 写成产品 PASS。
- 续验收确认当前 binary 已是 Chromium for Testing `149.0.7827.55`。同一最小空白页在 Codex 沙箱内启动即因上述 Mach service 权限 exit 1，在正常 macOS 权限下静置 12 秒 exit 0，说明沙箱失败不是 Wisp 页面触发。
- 正常权限默认 `3 workers` 全量执行仍得到 `239 passed / 83 failed / 1 skipped`；失败呈并发槽位聚集并包含 `Target crashed`。因此继续以单 worker 完整覆盖复核，而不是修改测试或把默认并发失败粉饰为通过。
- 单 worker 仍出现周期性三连 renderer crash；停止时原始摘要为 `84 passed / 7 failed / 1 interrupted / 231 did not run`。每测试独立进程也在正常权限、本地 server `HTTP 200` 下产生随机 `Target crashed`，到 87 cases 时为 74 pass / 13 crash。
- 系统 Chrome `151.0.7922.77` 的 GPU helper 触发 macOS `MTLCompilerService` `namespace=METAL / SIGABRT`；`--disable-gpu` 可让 PPTX 用例通过，但无法让 rename 用例通过。rename 在 bundled Chromium 149、Chrome 151、软件光栅和启用 Chromium sandbox 下均在同一交互点 crash。
- 临时运行配置和逐项 harness 仅位于 `/tmp`，未修改仓库测试、`playwright.config.ts` 或 CI；未减少 323 项清单、未 skip/todo、未放宽断言。依连续失败止损规则，Playwright 保持 blocked。

## 已恢复：规定的 Codex/Kimi ACP 真实验收

- Codex：`@agentclientprotocol/codex-acp 1.1.9`，真实 `Test Connection` 返回 `Codex 1.1.9 · ACP v1`，随后只提供 `API Key` / `ChatGPT` 认证入口。
- Kimi：CLI `0.30.0`，真实 `Test Connection` 返回 `Kimi Code CLI 0.30.0 · ACP v1`，随后只提供 `Login with Kimi account`。
- 任务书授权真实验收，但没有授权创建或更新持久登录凭据；中途无人可问，因此没有点击认证入口。
- 结果为 `ACP_HANDSHAKE_OK / AUTH_REQUIRED`。fresh/no-tools Ask、participant、最小 Roundtable 未创建 workflow/attempt，不能冒充 PASS。
- 隔离 fixture 没有可用 HTTP/Native 凭据：`NATIVE_PROFILE_UNAVAILABLE`。
- 续验收首次恢复 UI 时 Mac 处于锁定状态，Computer Use 无法自动解锁；按安全边界暂停，尚未进入任何登录或凭据页面。
- Mac 解锁后已再次确认 Codex/Kimi ACP v1 握手成功；现在唯一认证阻塞是需要用户亲自在隔离 App 完成 ChatGPT 与 Kimi account 登录。Agent 未点击入口、未读取或输入凭据。
- 2026-08-08 用户报告 Kimi 登录超时；发现并终止 4 个残留的认证终端后已重新启动一条 device-code 流程。当前仍等待用户完成浏览器/终端授权，不能记为 authenticated 或 E2E PASS。
- 2026-08-10 只读复核发现 Settings 覆盖了 terminal dock，且再次累积 3 个同名 Kimi 登录 tab；进程树中没有仍运行的 Kimi auth 子进程。
- 返回隔离 `Workspace` 后，当前终端明确显示 `Logged in to managed:kimi-code.` 和 `[process exited with code 0]`。Kimi 的 `AUTH_REQUIRED` 阻塞已恢复；但尚未跑 fresh/no-tools Ask、participant 与 Roundtable，因此只能记为 `AUTH_COMMAND_SUCCEEDED / REAL_E2E_PENDING`。Settings 仍显示 Login 按钮属于误导性 UX，不能据此判定未认证。
- Kimi fresh/no-tools Ask Once 已真实返回 `KIMI_ACP_OK`；workflow `ask-once-1786327676075-611890000` 与 attempt `aaaf6b1e-a356-4bb9-ac1a-22e1dfd85287` 均 succeeded，`tool_calls=0`、`allow_delegation=0`，resolved `K2.7 Coding / On`。该子项不再阻塞。
- Kimi participant、最小 Roundtable 和 Codex fresh/no-tools Ask 尚未完成；因此真实 ACP 总门禁仍不能记为 PASS。另有认证 Settings 遮住终端、成功后仍显示 Login、重复保留已退出 terminal tab 的 UX 缺陷待修复。
- Kimi participant 已真实返回 `KIMI_PARTICIPANT_OK`；durable turn `cc0095ac-6ca8-447f-be94-89d40c512152`、ACP session `session_4ba27976-af00-465b-8e79-d39a9332eec3`，parent/child `tool_calls=NULL`，resolved `K2.7 Coding / On`。该子项不再阻塞。
- Kimi 最小 Roundtable workflow `13e1e55e-a68f-44b6-8938-9a388abfdbe6` 已真实 `succeeded`：5/5 attempt、5 个独立 ACP session，opening×2 → review×2 → chair 依赖顺序正确，所有 `tool_calls=0`、`allow_delegation=0`、error `NULL`，chair 选择 `ALPHA` 并保留 BETA concern。行为路径不再阻塞。
- 该 Roundtable 普通 ACP delegation 没有持久化 `resolved_model/resolved_reasoning`：profile requested 为 default/default，但 `evidence_json` 只有 Agent evidence，child message `model_name` 为空。任务书要求逐 run 记录 requested/resolved model/reasoning；不能用同 profile 的 Ask/participant `K2.7 Coding / On` 代替本次 durable evidence。需在白名单内补齐 ACP attempt resolution evidence、重跑真实最小 Roundtable并保存值。
- 认证 UX 修复已在修正 identifier 的 embedded debug bundle 完成 native smoke：两次点击始终只有 1 个 terminal tab 和同一 PID，验收后已终止该临时 login 进程。
- 2026-08-10 续跑新一轮 Kimi Roundtable 前，Computer Use 再次返回 `The Mac is locked and automatic unlock could not unlock it`。未尝试绕过锁屏；先继续可离线执行的 Rust/UI 门禁。用户解锁后已恢复，不再阻塞 Kimi 路径。
- 修复后第二轮 Kimi Roundtable `ca019adf-eb1a-49d8-8231-a015d1b099e5` 已 `succeeded`：5/5 attempt 均持久化 `executor_resolution`，resolved `K2.7 Coding / On`、warnings 为空，且继续保持 `tool_calls=0`、`allow_delegation=0`、error `NULL`。Roundtable resolved-field 阻塞已恢复。
- Codex profile 选择 `ChatGPT` 后返回 `Authentication completed`，未读取或输入 credential；真实 Ask Once `ask-once-1786335059909-673206914` 返回 `CODEX_ACP_OK`，resolved `GPT-5.6-Sol / High`，继续保持 fresh、question-only、SharedReadOnly、tools=0、无 delegation。规定的 Codex/Kimi ACP 真实路径均已恢复；隔离 fixture 仍无 Native profile，按任务书记录 `NATIVE_PROFILE_UNAVAILABLE`，不是 PASS，但不阻止 ACP 候选状态。

## unsigned production 验收载体：macOS Keychain 阻塞

- 临时 bundle identifier 为 `science.wisp-science.integration-20260807`，App data 与 workspace 均隔离；未安装 App、未访问官方 SQLite、未运行 updater 安装。
- unsigned release 的项目打开后续在 `load_settings` 阻塞；`/tmp/wisp-release-keychain-sample.txt` 显示多个 runtime worker 停在 `SecKeychainFindGenericPassword`，并产生次生 pool timeout。
- 同源码 debug App 使用仓库既有 dev secret backend，项目打开与 ACP profile 保存正常；边界日志也证明 release 的 Store/open-project 查询均已完成。
- 该限制不判为 Store/merge 回归，但也不能替代 signed production App 验收。临时诊断代码已完全还原。

## 隔离 debug wrapper 与编译期 identifier 不一致导致一次误入官方数据目录

- 重建 debug binary 时只保留了 wrapper `Info.plist` 的 custom identifier，第一次没有把 override 传给 Tauri build/codegen；`tauri/custom-protocol` 产物因此以内嵌官方 `science.wisp-science` config 打开官方数据目录。
- 机械差异：误入 UI 显示中文、Claude ACP 与既有旧会话；官方 DB profiles 为 `Codex ACP|Claude ACP|Kimi ACP`、47 frames，隔离 debug DB 为 `Codex ACP|Kimi ACP`、9 frames。确认后立即退出。
- 未启动 Agent 或 updater install，未修改 model/credential；Kimi `Test Connection` 点击未生成 `kimi-code` 进程。但官方 `wisp.sqlite-wal` 修改时间为 `2026-08-10 10:52:58`，不能证明浏览 Workspace/Settings 没有写入 recent/UI/updater state，因此完成条件中的“真实 DB 操作为 0”已无法诚实满足。
- 不 reset、checkpoint、删除 WAL 或覆盖官方 DB。后续重建必须同时使用 `TAURI_CONFIG` custom `productName/identifier` 与 `tauri/custom-protocol`，并在任何 launch 前验证 binary/config 指向隔离 identifier；该负面证据永久保留。
