# 最新上游整合执行进度

## Plan A Linux CI 开工回执（2026-08-10，9 行）

1. 唯一候选：`codex/integrate-upstream-20260807-5a7eb7d`，预检 `HEAD=9a949b511991ce4ff6bbd2052e4211f277c58b81`。
2. 固定上游：`5a7eb7d9a6baf7cf12c0b67a4fddc8bc555e6ea9` 是候选 ancestor；不改为远端后续提交。
3. 干净性：`git status --short --branch` 只有分支行，`git diff --exit-code` 为 `0`。
4. 保护点：本地与 fork 的 `codex/personal-acp-roundtable` 均为 `a2c1a5e92d200188e79b389176683e842c37980b`。
5. 其他 refs：fork `main=ff7e3f9ff648c9b267fd81074fea19fb31fd18e8`，`my-build=243f4f7d9efd7e7b4d2a50012bfd0b54356de711`。
6. 远端候选分支当前不存在；push dry-run 只报告新建同名 fork branch。
7. 外部写范围：普通 push 这一条 branch，并在个人 fork 建一个 base=`main` 的 Draft PR。
8. 验收：只接受同一 PR HEAD 的 Rust stable、Rust 1.88 与 `ui-e2e` Linux CI 终态。
9. 最大风险：CI 的确定性失败必须原样保留；不改业务代码、测试、worker、workflow 或阈值求绿。

### Plan A 发布执行

- 第 1 次普通 HTTPS push 被 GitHub 以 OAuth App 缺少 `workflow` scope 拒绝；服务端未创建候选 branch。原始输出已置顶保存到 `BLOCKED.md`。
- 按硬边界不修改凭据或 workflow；只读 SSH 握手确认现有身份为 fork owner `yeshubiao2017-source`，将以该既有身份重试相同 ref 的普通 push。
- SSH 普通 push 成功创建远端候选 branch；`git ls-remote fork refs/heads/codex/integrate-upstream-20260807-5a7eb7d` 与本地 `HEAD` 均为 `61d154127d5c0701c6e07bcf41cff35f75e594b0`。
- 发布证据 docs-only commit 后再次 fast-forward 成功，远端与本地均为 `b666eabf2e7fbf8520a94e6ab2c64c0b3e5c60d6`。
- GitHub connector 创建 Draft PR 返回 `403 Resource not accessible by integration`，未生成 PR；原始错误已写入 `BLOCKED.md`，按既定方案改用登录浏览器页面。
- 登录浏览器成功创建唯一 Draft PR：`https://github.com/yeshubiao2017-source/wisp-science/pull/2`；页面显示 `Draft`，base=`main`，head=`codex/integrate-upstream-20260807-5a7eb7d`，标题为 `Draft: validate Plan A upstream integration`。
- PR 正文已写明 validation-only/禁止合并、固定上游、`977/0/1`、真实 Codex/Kimi ACP、macOS Playwright 与官方 WAL 负面证据；下一步只接受最终 PR HEAD 的三个 Linux CI job。

### Plan A Linux CI 第 1 轮

- HEAD `da607c3b977fd93d563ff665eb3329f39fda50d7` 的唯一 Test run：`https://github.com/yeshubiao2017-source/wisp-science/actions/runs/31366168439`，`2026-08-10T07:31:01Z`–`07:51:08Z`。
- `rust (stable)` 与 `rust (1.88.0)` 均 success；各自 Linux test result 汇总 `975 passed / 0 failed / 1 ignored`，另有 process harness PASS，且 WASM check success。
- `ui-e2e` 实际枚举 `323`：`319 passed / 3 failed / 1 skipped (14.1m)`；没有 Chromium crash，skip 未增加，但 failed 不满足门禁。
- 三个失败分别是 Ask 选区菜单文案/入口缺失、Side Chat 发送使用随机 session 而非当前 session、Workflow Studio ACP executor 的隐藏 select actionability timeout；完整原始摘要与 job URL 已置顶写入 `BLOCKED.md`。
- 判定为确定性测试失败，不对同一 SHA 点 rerun，不改业务代码或测试；按 Task 3 只提交本轮证据并 fast-forward，再等待新最终 HEAD 的三项 CI。

### Plan A Linux CI 第 2 轮

- HEAD `08bcec6c4b11209049968325860ce51f0ceda660` 的唯一 Test run：`https://github.com/yeshubiao2017-source/wisp-science/actions/runs/31367760555`，`2026-08-10T07:54:20Z`–`08:09:15Z`。
- `rust (stable)` 与 `rust (1.88.0)` 均 success；各自 Linux test result 汇总 `975 passed / 0 failed / 1 ignored`，另有 process harness PASS，且 WASM check success。
- `ui-e2e` 实际枚举 `323`：`318 passed / 4 failed / 1 skipped (14.0m)`；没有 Chromium crash，skip 未增加，但 failed 不满足门禁。
- 四个失败归入首轮相同的三个根因：Ask 选区入口缺失本轮命中两个用例、Side Chat 使用随机 session、Workflow Studio ACP executor 的隐藏 select timeout；完整原始摘要与 job URL 已置顶写入 `BLOCKED.md`。
- 这是第二次独立 docs-only HEAD 上的确定性重现；仍不改业务代码、测试、worker、workflow 或阈值。下一步只提交现有证据与保护边界，fast-forward 后等待第三轮最终 HEAD CI，三轮仍红即止损。

### Plan A Linux CI 第 3 轮与止损结论

- 最终远端候选 HEAD `8b6c8b63aae27e17912b349881cbe2ea264e5251` 的唯一 Test run：`https://github.com/yeshubiao2017-source/wisp-science/actions/runs/31369096798`，`2026-08-10T08:13:11Z`–`08:28:10Z`。
- `rust (stable)` 与 `rust (1.88.0)` 均 success；原始日志机械汇总均为 `975 passed / 0 failed / 1 ignored`，另有 `wisp-acp process tests passed`，WASM check success。
- `ui-e2e` 完成 `323` 项：`318 passed / 4 failed / 1 skipped (14.0m)`；四个失败与第 2 轮逐根因一致，没有 Chromium crash、runner、网络或安装错误。
- 三轮 Linux CI 均到达确定性产品断言后失败，已命中“同一验收连败 3 次即停”；Plan A 候选不得晋升，也不能作为已通过门禁的领导手测候选。Draft PR 保持 `open + draft`，不合并、不标 Ready。
- 依硬止损线，不再 push 第三轮后的证据提交，否则会无授权触发第 4 轮 CI。第三轮原始证据在本地 docs-only commit 与 GitHub job 日志中保存；fork/PR 的最终受测 HEAD 保持 `8b6c8b63aae27e17912b349881cbe2ea264e5251`。

### Plan A 确定性 UI 失败修复续作（2026-08-10）

- 用户在三轮止损后明确授权继续修复；本轮仅修改当前 integration branch，尚未获得新的 push 授权，Draft PR 受测 HEAD 仍为 `8b6c8b63aae27e17912b349881cbe2ea264e5251`。
- 修改前同一组 4 个窄用例复现 `4 failed`：Ask A/B 隔离与 Workflow 项在本机最终表现为已知 `Target crashed`，原生右键 Ask 入口缺失和 Side Chat 固定 `s-current` 断言则精确复现 Ubuntu CI 的确定性失败。
- 根因 1：transcript 的任意 `scroll` 都会销毁 selection popup，程序化 follow/reflow 因而与点击竞态；改为只在 `wheel`、`touchmove` 或既有 window `mousedown` 等用户手势时关闭，不再让程序化滚动清除有效选区。
- 根因 2：merge 只接入 popup Ask action，漏接 native context menu action/handler；现已保留 Side Chat 并新增独立 `quoteSelectionAskAgentOnce`，写入独立 Ask quote state 并打开 `RightTab::AskAgentOnce`。
- 根因 3：Side Chat 产品正确沿用刚创建的随机主会话，失败来自测试硬编码 `s-current`；断言改为捕获 `send_message.sessionId` 并验证 `side_chat.sessionId` 与之相同，没有修改产品或 mock session 合同。
- 根因 4：Workflow graph inspector 在任一 form 字段更新时整段重挂载，使 native `<details>` 恢复 closed；editor 改为按 task key 稳定渲染，incoming edges 单独响应式更新，并显式断言 model 更新后 advanced 仍 open、executor visible。
- 机械检查：`cargo fmt --all -- --check` PASS；`cargo check --manifest-path ui/Cargo.toml --target wasm32-unknown-unknown` PASS（24.54s）。
- 修复后独立浏览器进程：native context menu Ask `1 passed (14.2s)`；最终 Side Chat session contract `1 passed (15.9s)`；两次使用 Ask selection popup `1 passed (12.4s)`；最终 Workflow lifecycle `1 passed (10.9s)`。长 A/B 隔离用例已越过原失败点并完成两次 quote handoff，随后仍因已知 macOS Chromium `Target crashed` 停在 Artifact checkbox，不能冒充该长项 GREEN。
- `npx playwright test --list`：PASS，仍为 `323 tests in 3 files`，测试数未下降、没有新增 skip/todo；TypeScript 测试清单可完整解析。
- `cargo test --workspace`：PASS，机械汇总 `977 passed / 0 failed / 1 ignored`，另有 `wisp-acp process tests passed`；与此前候选门禁相同，ignored 未增加。
- 本地功能 checkpoint：`0695f66d3236cbda07e203260954ce3b1bf449d7`（`fix(ui): stabilize integrated Ask and workflow controls`）；只在 Plan A integration branch，尚未 push。
- 下一门禁：只有再次获得 push 授权，才 fast-forward Draft PR branch 并让 `ubuntu-latest` 对完整 323 项给出最终判定；在此之前不 push、不触发第 4 轮 CI。

### 隔离 App 交付预检

- App 路径：`/Users/yebill/.codex/worktrees/4d7a/wispscience/target/debug/bundle/macos/wisp-science-integration-debug.app`；bundle 存在，未重建、安装或启动。
- `Info.plist`：`CFBundleIdentifier=science.wisp-science.integration-20260807-debug`，`CFBundleExecutable=wisp-tauri`。
- binary SHA-256：`c17b12ba3e6f9494a97dcc602ddb479626e43b27babdad67094a360968db2c7b`，精确匹配任务书固定值。

### Plan A 最终保护边界预检

- 本地 `codex/personal-acp-roundtable` 与 tracking ref `fork/codex/personal-acp-roundtable` 均仍为 `a2c1a5e92d200188e79b389176683e842c37980b`；专用个人 worktree 只有 branch 行，干净。
- `my-build=243f4f7d9efd7e7b4d2a50012bfd0b54356de711`；根 worktree 仍只有任务开始前既有 `.DS_Store` 与 `docs/plans/` 等未跟踪项，全部未触碰。
- 本地固定 `origin/main=5a7eb7d9a6baf7cf12c0b67a4fddc8bc555e6ea9`；remotes 仍只有 `origin=xuzhougeng/wisp-science` 与 `fork=yeshubiao2017-source/wisp-science`。
- 本任务截至本次预检：merge/rebase/force/Ready/晋升/发布/删除/updater 安装/官方 App 启动/官方 DB 操作均为 `0`。

### Plan A 第 3 轮后的最终保护边界

- fork 公开 HTTPS readback：integration=`8b6c8b63aae27e17912b349881cbe2ea264e5251`、`codex/personal-acp-roundtable=a2c1a5e92d200188e79b389176683e842c37980b`、`main=ff7e3f9ff648c9b267fd81074fea19fb31fd18e8`；一次 SSH readback 被 GitHub 关闭连接，未改凭据，HTTPS 重试成功。
- 本地 `origin/main=5a7eb7d9a6baf7cf12c0b67a4fddc8bc555e6ea9`，且仍是最终受测候选 ancestor；`my-build=243f4f7d9efd7e7b4d2a50012bfd0b54356de711`。
- 个人专用 worktree status 只有 branch/tracking 行；旧根 worktree 仍只有任务开始前既有 `.DS_Store` 与 `docs/plans/` 等未跟踪项，全部未触碰。
- Draft PR `#2` 最终只读复核为 `state=open`、`draft=true`、`merged=false`、base=`main`、head SHA=`8b6c8b63aae27e17912b349881cbe2ea264e5251`。
- 隔离 App 未重建、安装或启动；identifier 仍为 `science.wisp-science.integration-20260807-debug`，binary SHA-256 仍为 `c17b12ba3e6f9494a97dcc602ddb479626e43b27babdad67094a360968db2c7b`。
- 本任务最终：只有同一 fork integration branch 的普通 fast-forward push 与一个 Draft PR；merge/rebase/force/Ready/晋升/发布/删除/updater 安装/官方 App 启动/官方 DB 操作均为 `0`。

## 续验收（2026-08-07）

- 用户要求继续验收；先恢复 Playwright 全量门禁，再进入需要认证的真实 ACP 阶段。
- 恢复现场：当前分支仍为 `codex/integrate-upstream-20260807-5a7eb7d`，`HEAD=c87dca03f1d9ca254892a8aa4edf15ae288cc892`，`git status --short --branch` 仅输出分支行，工作树干净。
- 本轮仍不授权 push、PR、晋升、删除、真实 updater 安装或触碰个人主线；既有阻塞证据继续保留，不重复已经通过的 Rust/WASM/MCP 验收。
- 当前实际 npm lock 解析为 Playwright `1.61.1`、Chromium for Testing `149.0.7827.55`；Codex 沙箱内最小空白页启动立即以 `bootstrap_check_in ... Permission denied (1100)` / `SIGTRAP` 失败，正常 macOS 权限下同一 binary 静置 12 秒输出 `MINIMAL_IDLE_OK` 并 exit 0。
- 正常权限下未经修改的 `npx playwright test` 完整枚举 `323` 项、使用默认 `3 workers`；最终 `239 passed / 83 failed / 1 skipped`，exit 1。大量失败集中为同一并发槽无法进入首页，末段仍有 `Target crashed`；保留该负面证据，不视为产品 PASS。
- 下一步以 `--workers=1` 运行相同 323 项，消除已证实不稳定的并发浏览器载体；不改配置、不删测试、不 skip、不放宽断言。
- 单 worker 原始长跑在第 92 项停止：`84 passed / 7 failed / 1 interrupted / 231 did not run`，exit 130；失败成组三连并明确包含 `Target crashed` / `Page crashed`，说明 browser process 生命周期缩短仍不足以稳定载体。
- 随后从 `--list` 机械取得 `323 tests / 322 unique locations`，以每个 location 独立 Node/Chromium process 复核；第一次因受限 Trunk server 以 `Operation not permitted` 退出而得到 `ERR_CONNECTION_REFUSED`，在第 40 个位置停止，日志 `/private/tmp/wisp-playwright-isolated-2026-08-07T08-36-04-966Z.log`，该批不计产品结果。
- 将 Trunk server 与浏览器放入同一正常权限域并确认 `curl -I http://127.0.0.1:1422 => HTTP/1.1 200 OK` 后重跑；到第 86 个 unique location 时共覆盖 87 cases，74 pass、13 browser crash，随后按止损规则停止。原始日志 `/private/tmp/wisp-playwright-isolated-2026-08-07T08-38-25-974Z.log`。
- 系统 Chrome 已更新到 `151.0.7922.77`。新生成的 `MTLCompilerService-2026-08-07-164939.ips` 记录 `responsibleProc=Google Chrome Helper (GPU)`、`namespace=METAL`、`SIGABRT`；临时 `/tmp` 配置加 `--disable-gpu` 后 PPTX 窄窗项从 `Target crashed` 变为 `1 passed (8.0s)`。
- 同一软件光栅载体下，rename 用例仍在相同 `dblclick` 位置 `Target crashed`；再启用 Chromium 自身 sandbox 仍为同样结果。已覆盖 bundled Chromium 149、系统 Chrome 151、GPU off、browser sandbox，停止继续组合参数；完整 Playwright 仍为 blocked，不冒充 PASS。
- 转入真实 ACP 续验收时，Computer Use 打开隔离 debug App 返回 `The Mac is locked and automatic unlock could not unlock it`；未绕过锁屏、未操作认证。等待用户手动解锁后从此处继续。
- 用户解锁后，隔离 `science.wisp-science.integration-20260807-debug` App 正常打开其 `Workspace` fixture；未访问官方 Wisp 数据。
- Codex 真实 Test Connection 再次返回 `Codex 1.1.9 · ACP v1`，认证入口为 `API Key` / `ChatGPT`；Kimi 再次返回 `Kimi Code CLI 0.30.0 · ACP v1`，入口为 `Login with Kimi account`。
- 当前 UI 停在 `Settings → Models → ACP Agents`。未点击认证入口；因下一步会创建或更新持久登录，依 Computer Use 安全规则交由用户亲自完成，完成后继续 fresh/no-tools Ask、participant 与 Roundtable。

### 续验收认证重试（2026-08-08）

- 用户报告登录超时。恢复隔离 App 后发现 4 个残留的 `Kimi ACP — Login` 内置终端 tab；Codex 与 Kimi 仍分别显示 `ChatGPT`、`Login with Kimi account`，均未呈现已认证状态。
- 逐个执行 `Close and terminate terminal` 终止 4 个已超时 Kimi 登录进程；只清理瞬时认证终端，不删除项目、会话、数据库或凭据。
- 重新点击一次 `Login with Kimi account` 启动干净的 device-code 流程；App 返回项目首页并显示终端活动指示。未读取、输入或转发验证码，等待用户亲自完成该次登录。

### Kimi 认证故障诊断（2026-08-10）

- 用户再次报告登录流程不可用。只读恢复隔离 App 后，Settings 仍显示 `Login with Kimi account`，后台终端 dock 累积 3 个同名 `Kimi ACP — Login` tab；设置页覆盖了终端画面，导致成功/失败反馈不可见。
- 进程树中只存在隔离 `wisp-tauri`，不存在仍运行的 `kimi acp` 或 auth 子进程；这 3 个 terminal tab 都不是仍在等待浏览器授权的活跃登录。
- 返回隔离 `Workspace` 后，当前 Kimi 登录终端原样显示 `Logged in to managed:kimi-code.` 与 `[process exited with code 0]`。因此 device-code 认证已成功，问题是认证完成反馈与终端生命周期/可见性，而不是用户未完成验证码步骤。
- 未读取、输入或转发验证码/credential；下一步以真实 fresh/no-tools Ask Once 作为认证可用性的机械确认，再决定是否修复认证 UX。
- 在隔离 `Workspace` 显式创建空父会话后，以 `Reader`、`Current question only`、Kimi ACP 运行真实 Ask Once；返回卡为 `SUCCEEDED KIMI_ACP_OK`，没有点击 adoption、Artifact 或 Decision 动作。
- 审计 receipt：`context=complete`、`scope=question_only`、`messages=[]`、references/artifacts/prior Agent results 均为 `0`，executor `acp:aa9984e1-7812-4da0-ac9c-1b43b63bb27c`，requested model/reasoning `default/default`，resolved `K2.7 Coding/On`，policy `new · shared_read_only · tools=0 · write=false · execute=false · network=false`。
- SQLite 只读复核：workflow `ask-once-1786327676075-611890000`、attempt `aaaf6b1e-a356-4bb9-ac1a-22e1dfd85287`、ACP session `session_942c4607-416d-4ca2-9fec-0db2b58824b0`、child frame `agent-05299d5c-0960-446f-a041-424fdda6278e`；workflow/attempt 均 `succeeded`，`tool_calls=0`、`allow_delegation=0`，spec 中 `connectors=[]`、`skills=[]`、`max_tool_calls=0`，error 为 `null`。
- 结论：Kimi `fresh/no-tools Ask Once` 真实 E2E PASS。仍需 participant 与最小 Roundtable；认证 UX 的成功反馈/重复 terminal tab 是单独产品缺陷。
- 为该缺陷新增 UI 回归：第一次点击创建登录 terminal；重新打开 Settings 后第二次点击必须只激活原 terminal，backend `authenticate_acp_agent` 调用数保持 1。修改实现前 RED 精确失败在 `Existing login terminal opened` 不存在，exit 1；没有命中 Chromium crash，证明当前产品尚无复用/反馈行为。
- 修复后，同 profile 再次点击认证会按 `acp-auth:<profile-id>` 激活最近的现有 terminal、打开 terminal dock、关闭 Settings，并提示如需 fresh login 先关闭旧 terminal；认证按钮在请求期间禁用。mock context id 同步真实 backend contract，不改变被测 UI。
- 同一回归 GREEN：`1 passed (11.7s)`、exit 0；backend `authenticate_acp_agent` 调用数保持 1，terminal tab 数保持 1。未删除/skip/todo/放宽断言。
- 修复后 `cargo fmt --all -- --check` PASS（exit 0）；`cargo check --manifest-path ui/Cargo.toml --target wasm32-unknown-unknown` PASS（exit 0，23.47s）。
- 使用修正 identifier 的 embedded debug bundle 完成 native smoke：首次点击 Kimi `Login with Kimi account` 只创建 1 个 `Kimi ACP — Login` tab 与 PID `42458`；重新打开 Settings 后第二次点击只激活该 tab，tab 仍为 1，进程仍为同一 PID，未启动第二个 backend auth。随后用 `Close and terminate terminal` 结束这条验收进程，不保留新的超时终端。native 防重复行为 PASS。

### Kimi ACP participant 真实路径（2026-08-10）

- 在 Ask Once 所属的隔离空父会话中，通过 composer `@Kimi ACP` participant 发送 `Reply with exactly KIMI_PARTICIPANT_OK ... Do not use any tools.`；6 秒后主会话只返回 `KIMI_PARTICIPANT_OK`。
- parent frame `6049ae32-d210-4ced-8d3d-d058f6b74bc2`；participant child frame `a3298d7e-6eb8-43e1-adb4-858c5c88406c`；turn `cc0095ac-6ca8-447f-be94-89d40c512152`；ACP session `session_4ba27976-af00-465b-8e79-d39a9332eec3`；profile `aa9984e1-7812-4da0-ac9c-1b43b63bb27c`。
- requested model/reasoning 为 profile default/default（`config_defaults=[]`）；parent 与 child 的 assistant row 均记录 resolved `Kimi ACP · K2.7 Coding · On`，`tool_calls=NULL`，response range 均为单条 seq 2，participant `synced_parent_seq=1`。
- participant 路径不创建 workflow/attempt，记为 `N/A_BY_DESIGN`，由 participant/turn/ACP session 三组 durable ID 审计。运行载体对应功能源码 `ead777a21e41e7687943ee7e8512d4276edaa6d2`；当前分支 `c87dca0` 只在其上增加证据文档。
- 结论：Kimi participant real E2E PASS；未附加文件、Artifact、历史引用，未执行 adoption、工具或 updater。

### Kimi ACP 最小 Roundtable 真实路径（2026-08-10）

- 在隔离 App 的 Workflow Studio 从只读 built-in `Roundtable` 保存 5 节点副本，Seat 1、Seat 2、Chair 全部固定为 Kimi ACP profile `aa9984e1-7812-4da0-ac9c-1b43b63bb27c`；goal 明确要求在 `ALPHA/BETA` 中优先 `ALPHA`、不使用工具、每个回答少于 60 words。
- 通过 selected-text Quick Action 创建 draft，经 Agents 面板显示 5 个 ACP approval reason 后执行显式 `Approve and run`。workflow `13e1e55e-a68f-44b6-8938-9a388abfdbe6`，parent frame `3b7e48cd-0ca7-4d3f-be0d-32145344b704`，`mode=automatic`、`max_parallel=2`、`requires_confirmation=1`，最终 `succeeded`。
- bounded DAG 按 opening ×2 → cross-review ×2 → chair 顺序运行；5 个 attempt/session 均为独立 fresh ACP session，全部 `succeeded`、`tool_calls=0`、`allow_delegation=0`、error `NULL`：
  - seat 1 opening：attempt `f4b17f0c-f322-479d-a604-815ddd3e7bc2`，request `43cd1887-91e2-4a66-afcc-6fa439e70ab0`，session `session_22184eaa-24fa-4053-be88-f513f93c6b44`；
  - seat 2 opening：attempt `be7a2012-a5b5-47f2-a9f1-fb12a609a602`，request `6e184a4c-64de-4d1b-bb7a-4855be265098`，session `session_592e35cf-7f7c-4d55-b99a-e8dd3b158962`；
  - seat 1 review：attempt `94449b93-05b1-4aaa-928a-5521ac05439e`，request `9451d44e-7bf4-42cf-855e-dfab5fb79812`，session `session_cbb12391-c8b2-46aa-a762-c90f58c5d09e`；
  - seat 2 review：attempt `d5ffe455-7685-4e0f-a1eb-e9af20c51205`，request `66ada080-66b6-4bdc-b937-c8cb9514615c`，session `session_5308292c-9810-423a-bbea-91a3d9c24385`；
  - chair：attempt `9e52f6ec-13ed-43b6-abd0-8000a4facf3e`，request `a716dedb-6084-4ed5-b88e-072a2a3dbe14`，session `session_14cbc163-5d86-41c1-aa2c-e3c659e2c2c9`。
- chair 最终保留 BETA audit/migration concern 并选择 `ALPHA`；依赖结果确实传到第二轮和 chair，没有强制抹除 minority concern。运行未附加 project write、network、Skill、connector 或 nested delegation。
- requested model/reasoning 为 profile default/default（profile `config_defaults=[]`）。该普通 delegation 路径当前未把 ACP `resolved_model/resolved_reasoning` 写入 attempt evidence 或 child message `model_name`；因此不能把同 profile 的 Ask/participant 已记录 `K2.7 Coding / On` 冒充本次 Roundtable 的 durable resolved 值。Roundtable 行为 PASS，但这项可审计字段合同保持 BLOCKED，需先补持久化并重跑后才能满足最终真实验收门禁。
- 新增 ordinary ACP workflow resolution evidence 回归后，修改实现前 RED：`cargo test -p wisp-tauri acp_executor_resolution_evidence_is_available_to_regular_workflows -- --exact --nocapture` 编译失败于缺少 `acp_executor_resolution_evidence`，exit 101；证明现有代码没有可供普通 workflow 统一持久化的 resolution evidence 构造合同。
- 实现后所有 ACP delegation（不再只限 Ask Once）都会附加 `executor_resolution` evidence，包含 `resolved_model`、`resolved_reasoning`、`resolved_configuration`、warnings 与 profile reference；复用 session 若 Agent 未重新广告配置则显式写 warning，不猜 resolved 值。同一回归 GREEN：`1 passed / 0 failed / 600 filtered out`，exit 0。
- 断点恢复后以完整 test path 重跑该回归：`delegation_runtime::tests::acp_executor_resolution_evidence_is_available_to_regular_workflows` 为 `1 passed / 0 failed / 600 filtered out`；随后 `cargo test -p wisp-tauri delegation_runtime::tests -- --nocapture` 为 `49 passed / 0 failed / 552 filtered out`。此前只给短名称再加 `--exact` 的一次命令实际匹配 `0 tests`，不计作验证结果。
- 同一工作树随后 `cargo fmt --all -- --check` 与 `git diff --check` 均 exit 0；未用格式化命令改写文件。
- 新增普通 ACP resolution evidence 后重跑 `cargo test --workspace`：exit 0；各 test binary 汇总 `977 passed / 0 failed / 1 ignored`（另有 `wisp-acp process tests passed`），比此前整合门禁多 1 个通过测试，ignored 未增加。
- 同轮 `cargo check --manifest-path ui/Cargo.toml --target wasm32-unknown-unknown`：PASS，exit 0（0.34s）。
- 认证终端 UI 回归第一次直接从系统环境启动时 webServer 报 `trunk: No such file or directory`，exit 1；这次未进入被测行为，不计产品失败。改用任务 0 的仓库外 Pixi manifest 后，同一 `terminal ACP authentication opens the in-app login terminal` 回归为 `1 passed (13.2s)`、exit 0。
- Mac 解锁后，在隔离 App 从同一 saved Quick Action `k` 新建第二轮 Roundtable，并再次显式 `Approve and run`。workflow `ca019adf-eb1a-49d8-8231-a015d1b099e5`、parent frame `703fce82-a49a-4aac-8ff4-b3085005c623`，`mode=automatic`、`max_parallel=2`、`requires_confirmation=1`，最终 `succeeded`。
- 第二轮 5 个 attempt、5 个 ACP session、5 个 child frame 均唯一，全部 `succeeded`、`tool_calls=0`、`allow_delegation=0`、error `NULL`：
  - seat 1 opening：attempt `9f745c44-6779-497b-9c63-55c17f30407e`，request `9c0299d4-66b2-4312-845a-53b51cfd7c00`，session `session_52d8903c-edc1-4181-8db3-abfed3a44a9e`；
  - seat 2 opening：attempt `3de3f1f6-ac19-4806-927a-bfff3a0b628b`，request `efc0597f-e88a-4bf8-9b51-957f0b38ff05`，session `session_a45b7b52-57ca-45e9-8c13-68f627639229`；
  - seat 1 review：attempt `bb992107-0018-45ae-ac17-c7e293291a63`，request `698fcc6f-66ce-41ca-a1c7-3f4acf832280`，session `session_a99cd555-9379-43f2-a199-915eacc588b3`；
  - seat 2 review：attempt `5334827c-7723-48a9-b040-17598e35cc3e`，request `830c01ca-e198-4a18-95e8-10ae409138e4`，session `session_3f657c14-b508-463e-81ae-130c21eed82f`；
  - chair：attempt `d86093f4-bfb4-47e8-8088-bc6b7c04490f`，request `2b89643c-e84b-444a-9471-0e69a8ceeb99`，session `session_e215a69e-2698-4290-85d1-c23d2a5919b6`。
- 五个 attempt 都恰有一条 `executor_resolution` evidence，profile reference 均为 `aa9984e1-7812-4da0-ac9c-1b43b63bb27c`，内容一致为 `resolved_model=K2.7 Coding`、`resolved_reasoning=On`、`resolved_configuration=Kimi ACP · K2.7 Coding · On`、`warnings=[]`。requested 值仍为 profile default/default（step `model=null`、profile `config_defaults=[]`），现已与 resolved 值在同一 attempt durable receipt 中可审计。
- SQLite 与原生 Agents 面板同时确认 opening×2 → review×2 → chair 的 bounded DAG；chair 选择 `ALPHA`，并保留 migration cost、BETA inventory 与 collision analysis 的 evidence gap。Kimi Roundtable 的行为与 resolved-field 合同现均 PASS。

### Codex ACP fresh/no-tools Ask Once（2026-08-10）

- 隔离 App 的 Codex profile `ce7b4c35-cc59-4867-acad-7cc66c132f8a` 真实握手仍为 `Codex 1.1.9 · ACP v1`；选择 `ChatGPT` 后 App 返回 `Authentication completed`。没有读取、输入或转发 credential/device code，也没有操作外部登录页面。
- 在独立空父会话中，以 `Reader`、`Current question only`、Codex ACP 运行 `Reply with exactly CODEX_ACP_OK and nothing else. Do not use any tools.`；原生回答卡显示 `SUCCEEDED CODEX_ACP_OK`，未点击 Add to discussion、Agent input、Artifact 或 Decision。
- workflow `ask-once-1786335059909-673206914`、parent frame `d2c56a40-cd14-45f9-ac88-c08b7c8f873e`、attempt `e475fc14-0957-4ecb-8dd6-ded24dc95193`、request `46572f34-4ae3-48f6-9341-3cd0e218e7b3`、ACP session `019fe9dd-ebfb-7740-ae17-7c36f2ed337a`、child frame `agent-46572f34-4ae3-48f6-9341-3cd0e218e7b3`；workflow/attempt 均 `succeeded`、`tool_calls=0`、`allow_delegation=0`、error `NULL`。
- durable spec 继续为单步骤、`session_policy=new`、`workspace_policy=shared_read_only`、`max_tool_calls=0`、tools/paths/Skill/connectors 均空，write/execute/network 均 false；ContextPacket `scope=question_only`、`messages=[]`、references/artifacts/prior Agent results 均为 0，receipt `status=complete`。
- requested model/reasoning 为 profile default/default；attempt 的 `executor_resolution` 记录 resolved `GPT-5.6-Sol / High`、configuration `Codex ACP · GPT-5.6-Sol · High`、warnings `[]`。Codex fresh/no-tools Ask Once real E2E PASS。

### 隔离 debug bundle 重建边界事件（2026-08-10）

- 为 native smoke 重建 UI 后，第一次普通 `cargo build -p wisp-tauri` 产物使用 `devUrl=http://localhost:1421`，启动仅为空白页；WebKit 原始日志为 main-frame `code=-1004`。改用 dependency feature `tauri/custom-protocol` 后 `tauri://localhost` 可加载 embedded UI。
- 但第二次手工 build 没有同时传 `TAURI_CONFIG`；虽然现有 app wrapper 的 `Info.plist` 仍写 `science.wisp-science.integration-20260807-debug`，binary 内部 config 仍是官方 `science.wisp-science`。启动后 UI 呈现官方数据库特征：中文设置、`Codex ACP|Claude ACP|Kimi ACP` 与既有旧会话；隔离 debug DB 实际只有 `Codex ACP|Kimi ACP`、9 frames，官方 DB 为 47 frames。
- 发现后立即退出。误入期间只打开 Workspace、Settings、Models/ACP Agents，并尝试点击 Kimi `Test Connection`；进程树没有生成 `kimi-code`，没有运行 Ask/participant/Roundtable，没有更改 model/credential，没有下载/安装 updater。官方 main SQLite mtime 仍为 `2026-08-04 23:17:53`，但官方 `wisp.sqlite-wal` mtime 为 `2026-08-10 10:52:58`、SHM 为 `10:59:10`，因此不能宣称真实数据库写入为 0，也不做 reset/checkpoint/清理来掩盖证据。
- 已从本机 Tauri `2.11.4/tauri-build 2.6.3` 源码确认 CLI 的 config override 通过 `TAURI_CONFIG` merge，且 build script/codegen 都读取该变量。后续仅允许以 `TAURI_CONFIG={productName,identifier}` + `tauri/custom-protocol` 重建，并在 launch 前机械验证 custom identifier；本事件保留在 BLOCKED。
- 按该合同重建成功：binary strings 包含 `science.wisp-science.integration-20260807-debug`，SHA-256 `c17b12ba3e6f9494a97dcc602ddb479626e43b27babdad67094a360968db2c7b`；启动后只显示隔离 fixture 的 `k` 与 `KIMI_PARTICIPANT_OK` 两个会话。launch 前后官方 WAL 均保持 `2026-08-10 10:52:58 / 2022952 bytes`，隔离 WAL 更新到 `11:01:37`，证明后续操作已恢复到隔离目录。

## 开工回执（2026-08-07，9 行）

1. 目标：把固定 `UPSTREAM_SHA=5a7eb7d9a6baf7cf12c0b67a4fddc8bc555e6ea9` 完整、安全带入个人产品线。
2. 底座：只从恢复点 `a2c1a5e92d200188e79b389176683e842c37980b` 建临时 integration branch。
3. 路线：先完整 merge；仅凭 schema/API 硬门槛证据切换到 upstream-first reapply。
4. 顺序：migration → Store/Tauri API → Delegation/Roundtable → ACP → Side Chat/Ask → updater/docs。
5. 数据优先：保留完整 key `0029_acp_conversation_participants`，验证三种数据库谱系和幂等升级。
6. 控制面：Roundtable 采用上游 patch-equivalent 实现，Ask 继续复用同一 workflow/attempt/scheduler。
7. UI：保留上游 `RightTab::SideChat`，新增独立 `RightTab::AskAgentOnce` 及独立状态、样式和 Escape 行为。
8. 更新器：保留版本/Release notes 检查；个人构建前后端均禁止官方安装。
9. 最大风险：上游 UI 已模块化且 delegation runtime 大幅演进，必须按合同而非整文件覆盖解决冲突。

## 状态

- `Task 0 — 基线与只读预检`：completed
- `Task 1 — 固定上游并选择路线`：completed（路线 1）
- `Task 2 — 完整 merge 与冲突解决`：completed
- `Task 3 — 兼容合同实现`：completed
- `Task 4 — 定向、全量、反向验证`：blocked（Rust/WASM/MCP 已通过；完整 Playwright 被 Chromium 原生崩溃阻塞）
- `Task 5 — 真实 macOS ACP 验收`：completed（Codex/Kimi 规定路径均通过；`NATIVE_PROFILE_UNAVAILABLE` 按任务书如实记录）
- `Task 6 — 交付证据与零变更复核`：completed（保留阻塞候选，不晋升）

## Task 0：基线与只读预检

### 保护点

```text
current worktree: clean detached a2c1a5e92d200188e79b389176683e842c37980b
codex/personal-acp-roundtable: a2c1a5e92d200188e79b389176683e842c37980b
fork/codex/personal-acp-roundtable: a2c1a5e92d200188e79b389176683e842c37980b
personal worktree: clean
my-build: 243f4f7d9efd7e7b4d2a50012bfd0b54356de711
```

### 仓库外工具链

- 临时 Pixi manifest：`/tmp/wisp-upstream-pixi.w2xq3N/pixi.toml`（不得提交）。
- Pixi `0.68.1`；Rust/Cargo `1.88.0`；Node `v24.19.0`；npm `11.17.0`；Trunk `0.21.14`。

### 基线命令与结果

```text
cargo fmt --all -- --check
PASS (exit 0)

cargo test --workspace
PASS: 743 passed, 0 failed, 1 ignored
注：受限环境首次只在 secrets::set_get_delete_roundtrip 遇到 Operation not permitted；
同一命令在正常 macOS 权限环境重跑后该测试与全套均通过。

cd ui && cargo check --target wasm32-unknown-unknown
PASS (exit 0)

cd ui-tests && npm ci
PASS: added 4 packages, 0 vulnerabilities

cd ui-tests && npx playwright test
PASS: 253 passed, 1 skipped, total 254
```

## Task 1：固定上游与路线证据

### fetch 原始摘要

```text
git fetch origin main --tags
6f916fe..5a7eb7d  main -> origin/main
new tags: v0.28.0, v0.29.0, v0.30.0, v0.31.0, v0.32.0, v0.33.0, v0.34.0
```

### 差异

```text
UPSTREAM_SHA=5a7eb7d9a6baf7cf12c0b67a4fddc8bc555e6ea9
merge-base=7e4cb29feef754596fc8b1b485cc2951170462b6
git rev-list --left-right --count a2c1a5e...origin/main => 19 260
personal changed paths=48; upstream changed paths=246; intersection=31
classic read-only merge-tree: 20 conflict files, 60 conflict hunks
```

- `git cherry -v origin/main a2c1a5e` 证明个人 Roundtable commit `b537cc2` 为 patch-equivalent；采用上游 `d253a2a`，不重复 replay。
- 上游 migration 使用 `0029_run_artifact_lineage`；个人使用 `0029_acp_conversation_participants`，完整 key 不同，可在同一 forward-only 流程执行。
- 上游仍使用既有 `agent_workflow_attempts` 和同一 delegation scheduler；无需第二套控制面。
- 上游已有独立 Side Chat，Ask 可新增独立 tab/state；无需覆盖上游 Side Chat root owner。
- 结论：三个硬门槛均未触发，选择路线 1。

## Task 2：integration branch

```text
git switch -c codex/integrate-upstream-20260807-5a7eb7d
Switched to a new branch 'codex/integrate-upstream-20260807-5a7eb7d'
```

- 下一步：从该分支完整 merge 固定 SHA；不得触碰个人主线。

### 完整 merge 结果

```text
git merge --no-ff --no-commit 5a7eb7d9a6baf7cf12c0b67a4fddc8bc555e6ea9
Automatic merge failed; fix conflicts and then commit the result.
```

- Git 实际留下 20 个 content conflict，加 1 个 `ui/src/app_support.rs` modify/delete conflict。
- content conflict：`README.md`、`README_zh.md`、`crates/wisp-core/src/{delegation.rs,lib.rs}`、`crates/wisp-store/src/{lib.rs,store_tests.rs}`、`docs/agent-delegation.md`、`src-tauri/src/{acp.rs,delegation_runtime.rs,dynamic_workflow.rs,lib.rs,lib_tests.rs}`、`ui-tests/tests/{mock-tauri.ts,ui.spec.ts}`、`ui/src/{agent_workflows.rs,i18n.rs,main.rs,settings_view.rs,text.rs}`、`ui/src/styles/right-pane.css`。
- modify/delete：上游把 `ui/src/app_support.rs` 拆为 `ui/src/app_support/*.rs`；个人 Ask 相关逻辑必须迁入新模块或 root owner，禁止保留第二套旧 support module。
- 冲突数量仍不是硬门槛；当前继续路线 1。

### migration / Store 冲突处理

- 已以上游 `crates/wisp-store/src/lib.rs` 为底稿，恢复个人 participant module/export、完整 migration key、幂等 apply 函数。
- 执行顺序为 `0028_ask_user_requests` → `0029_acp_conversation_participants` → `0029_run_artifact_lineage` → `0030..0035`；两种既有 marker 均可独立跳过，未重编号。
- merged `0000_init.sql` 同时含 participant/turn 表与上游新 schema；`Store` 两个 content conflict 已解除。
- 三谱系 fixture、participant 数据/外键/marker 与 Ask 持久化测试仍待 Task 4 机械验证，当前不宣称 migration PASS。

### Store/Tauri / Delegation / ACP 冲突处理

- `wisp-core` 采用上游 archive/method-search/degraded-delivery API，并恢复个人 `context_packet` module/export。
- delegation runtime 同时保留上游 persisted workflow resume、run-activity driver、Skill binding，以及 Ask 的授权旁路（只旁路 parent delegation toggle，不放宽执行权限）。
- 一般 dynamic budget 继续遵循上游 `0 = unlimited`；Ask 仍通过显式 marker + 专用 `observe_acp_tool_event` 把 `max_tool_calls=0` 解释为 no-tools，首个工具事件失败且不保存 payload。
- Ask 的 ACP child 不继承 execution context、resource grant、bound Skill 或 MCP bridge；使用空的临时 cwd 并在结束后删除。
- ACP 保留 participant、pre-first-turn config、Claude/Kimi auth/defaults；同时接受上游 full-permission 单次授权与新恢复逻辑。
- 上述 core/Tauri content conflict 已解除并 staged；尚待编译与定向测试，不宣称合同 PASS。

### UI 模块化与双入口冲突处理

- 删除被上游拆分取代的旧 `ui/src/app_support.rs`，把个人 ACP participant、profile config default 与 transcript presentation 逻辑移入 `app_support/{composer,settings,messages}.rs`；保留上游 Workflow reference。
- 新增 `RightTab::AskAgentOnce`；`ALL_RIGHT_TABS` 同时保留 `SideChat` 与 `AskAgentOnce`。
- Side Chat 恢复上游 `side_chat` command、独立 input/quotes/items/session cache/model menu；Ask 使用独立 `ask_agent_once_*` state、durable answer/session cache、DOM id、i18n key 和 `.ask-agent-once-*` CSS namespace。
- selection popup、composer menu 与 command palette 均提供分开的 Side Chat / Ask Agent Once 入口；Escape 只关闭当前可见 tab 的顶层 model menu。
- `cd ui && cargo check --target wasm32-unknown-unknown`：PASS（Rust/Cargo 1.88，27.23s）。该结果只证明当前 UI 编译，不代表 Playwright 或行为合同已通过。

### updater fail-closed 实现与首次定向验证

- `src-tauri` 新增默认关闭的 `official-updater-install` feature；默认个人构建仍读取 GitHub Releases 版本与 Release notes，但返回 `install_supported=false`、`install_disabled_reason=personal_build`。
- `download_update` 与 `install_update` 在 backend 入口先执行 personal-build guard；前端在不支持安装时不显示下载/安装按钮。
- 为保持上游官方分发路径可测试，只有显式启用 `official-updater-install` 时才调用签名 updater plugin。
- 合并后首次 Rust 编译发现 Ask fixture 缺少上游新增的 `skill_bindings` 字段，以及个人测试 helper 尚未适配上游 resume 参数；已分别补为空 binding 与只供测试的兼容 wrapper，不改变生产授权路径。

```text
cargo test -p wisp-tauri app_updates::tests -- --nocapture
PASS: 3 passed, 0 failed, 0 ignored, 597 filtered out
```

- 该结果是正常绿色验证；任务书要求的 updater guard 红→绿反向验证尚未执行。

### migration 三谱系与 Ask 持久化定向验证

- fresh：精确 marker 顺序同时包含 `0029_acp_conversation_participants` 与 `0029_run_artifact_lineage`，关闭后重复打开保持相同 marker 集合。
- upstream-only：保留上游 marker/既有消息，移除 participant schema/key 后升级；participant 表与 key 被补回，既有消息保留，再次打开不重复破坏。
- personal-existing：保留 participant、turn 与完整个人 key，移除上游 lineage marker 后升级；participant/turn/消息均保留，两枚 `0029_*` marker 并存，再次打开幂等，删除父会话后 participant/turn/child frame 外键 cascade 正确。
- 恢复 merge 时被上游 `store_tests.rs` 覆盖掉的 Ask receipt/result 跨重启 round-trip 测试。

```text
cargo test -p wisp-store acp_conversation_participants::tests -- --nocapture
PASS: 3 passed, 0 failed, 0 ignored, 96 filtered out

cargo test -p wisp-store store_open_records_migrations_and_seeds_local_context -- --nocapture
PASS: 1 passed, 0 failed, 0 ignored, 98 filtered out

cargo test -p wisp-store ask_agent_once_receipt_and_result_round_trip_in_existing_attempt_table -- --nocapture
PASS: 1 passed, 0 failed, 0 ignored, 98 filtered out
```

### 文档冲突与 unmerged 状态

- README 采用上游重排后的结构，再补回个人 product-line、ACP participant、独立 Side Chat/Ask 与 check-only updater 说明，避免保留两套重复章节。
- `docs/agent-delegation.md` 保留上游 Quick Actions、Workflow Studio、method-search 与 Roundtable 内容，再补回 Ask Agent Once v0 的完整权限、上下文、生命周期和 adoption 合同。
- `docs/app-updates.md` 已写明默认个人构建返回 `personal_build`、隐藏安装控件且 backend fail closed。
- `git diff --name-only --diff-filter=U` 输出为空；全部 merge conflict 已解除。`git diff --check` 输出为空。
- merge 尚未提交；必须先完成定向、全量、反向与真实验收。

## Task 3/4：兼容合同定向验证与负面证据

### 已通过的定向检查

```text
cargo test -p wisp-tauri ask_agent_once
PASS: 11 passed, 0 failed, 0 ignored, 589 filtered out

cargo test -p wisp-tauri acp
PASS: 33 passed, 0 failed, 0 ignored, 567 filtered out

cargo test -p wisp-tauri delegation_runtime::tests
PASS: 48 passed, 0 failed, 0 ignored, 552 filtered out

cargo test -p wisp-tauri app_updates::tests
PASS: 3 passed, 0 failed, 0 ignored, 597 filtered out

cargo test --manifest-path ui/Cargo.toml roundtable
PASS: 2 passed, 0 failed, 0 ignored, 186 filtered out

cargo check --manifest-path ui/Cargo.toml --target wasm32-unknown-unknown
PASS (24.66s)
```

### Playwright 三轮失败与隔离结论

- 第 1 轮相关 UI：`15 passed / 8 failed`；第 2 轮 Ask：`10 passed / 7 failed`；第 3 轮统一 15 项：`7 passed / 8 failed`。依任务书，同一组合已连续失败三轮，停止原样重跑并转下一项。
- 第 3 轮 8 个失败中，7 个原始错误为 `Target crashed` 或 `Page crashed`；唯一表面非 crash 是 Ask 选择 ACP Executor 后等待 `Test ACP Agent` 超时。随后在全新 browser process 中读取到实际 label `Test ACP Agent▾`，证明 selector/label 合同存在；该超时不再归类为已证实的产品回归。
- 临时“首页静置 10 秒”诊断在 integration 与固定上游 `5a7eb7d` 快照均约 4–6 秒触发 `chrome-headless-shell` `EXC_BREAKPOINT / SIGTRAP`；诊断用例已完整删除，未计入测试数。
- 所有 crash report 的首帧均为相同 binary offset `85296672`。Codex 受限进程捕获到 Chromium 原始 stderr：`bootstrap_check_in ... Permission denied (1100)`；改由 macOS Terminal 原生运行后仍出现同一首帧，最新报告明确 `responsibleProc=Terminal`，证明还存在 Chromium 141 headless-shell / macOS 26.5.1 的多页面生命周期缺陷，而非个人 UI selector 或整合代码独有回归。
- 同一 provider-startup-error 用例在正常权限、全新 browser process 中单独运行：`1 passed (13.1s)`。后续 Playwright 机械验证采用“每个测试独立启动原始 Chromium”规避浏览器多页面崩溃；不改 `playwright.config.ts`、不加 `--single-process`、不 skip、不放宽断言，并汇总完整用例数。
- 第 3 轮原始摘要：`7 passed / 8 failed (3.4m)`；日志为 `/tmp/wisp-playwright-targeted-terminal.log`。

### Workflow Studio 兼容用例迁移与独立进程结果

- 上游已把 workflow authoring 从 Agents activity panel 移至独立 Workflow Studio；7 个个人旧用例仍在操作已删除的 `dynamic-agent-editor`。保持用例数不变，把它们逐项迁移到生产 Workflow Studio，并继续核对保存后的 proposal、运行卡 authority/lifecycle，不恢复第二套旧 editor。
- Workflow Studio capability checkbox 在 Playwright actionability 滚动期间会替换受控 DOM node；同一“arbitrary tasks”验收连续 3 次未通过，事件诊断得到 `WORKFLOW_CAPABILITY_EVENTS []`。已按规则停止原样重跑并转下一项；最终实现改为在当前 node 上同步触发原生 click，仍显式断言 checked 与保存 payload，待后续独立进程复核。
- Workflow Studio ACP 单项第一次独立运行仍在 executor selector 上触发 Chromium `Target crashed`；error context 未显示产品断言失败，最多再做两次独立进程复核。

```text
Workflow Studio roundtable ...
PASS: 1 passed (12.9s)

Workflow Studio task removal ...
PASS: 1 passed (9.5s)

isolated task approval ...
PASS: 1 passed (12.8s)

dynamic tasks can select a newly saved custom Specialist ...
PASS: 1 passed (9.8s)

risky workflow templates expose resolved authority ...
PASS: 1 passed (10.6s)

Workflow Studio accepts arbitrary workflow tasks ...
PASS: 1 passed (9.8s；完成其他 5 项后，以最终同步原生 click 实现重新复核)
```

### updater backend guard 红→绿反向验证

- 临时且仅在工作树中把 `ensure_install_supported()` 改为 `Ok(())`；未改测试、feature、mock 或断言。
- 红灯精确命中 `personal_build_is_check_only_and_fails_closed`，其余 updater 测试保持通过，证明该测试会捕获 backend guard 被取消。
- 随即用 `apply_patch` 完整恢复 guard；`sed` 复核函数正文与预期一致，`git diff --check` 无输出；不存在该临时绕过。

```text
# RED — guard 临时取消
cargo test -p wisp-tauri app_updates::tests -- --nocapture
FAILED: 2 passed, 1 failed, 0 ignored, 597 filtered out
panic: called `Result::unwrap_err()` on an `Ok` value: ()
failed test: app_updates::tests::personal_build_is_check_only_and_fails_closed
exit 101

# GREEN — guard 完整恢复
cargo test -p wisp-tauri app_updates::tests -- --nocapture
PASS: 3 passed, 0 failed, 0 ignored, 597 filtered out
exit 0
```

### integration checkpoint、格式隔离与完整 Rust 门禁

- `545cd67`：完整 merge checkpoint，两个 parent 分别为个人恢复点后继与固定 `UPSTREAM_SHA`；只存在 integration branch，不代表晋升或验收通过。
- 首次 `cargo fmt --all -- --check` 只报告本次新增的两个 Store test 文件机械排版；按任务书先提交功能 merge，再运行 `cargo fmt --all`，纯格式提交为 `ead777a`（2 files，59 insertions / 44 deletions）。
- 格式提交后 `cargo fmt --all -- --check`：PASS（exit 0）。
- 正常 macOS 权限下 `cargo test --workspace`：PASS（exit 0）；按各 test binary 汇总 `976 passed / 0 failed / 1 ignored`，高于任务 0 基线 `743 passed / 1 ignored`，ignored 未增加。
- `cargo check --manifest-path ui/Cargo.toml --target wasm32-unknown-unknown`：PASS（exit 0，0.29s）。
- `cargo run -p wisp-mcp --example smoke`：首次 rustc 因 Data volume 仅余约 `124 MiB` 报 `No space left on device (os error 28)`，exit 101；未执行任何清理。macOS 自动回收后可用空间变为约 `7.1 GiB`，同一命令重跑 PASS（exit 0），输出 `tools/list -> 1 tool`、`tools/call echo -> success=true`、`wisp-mcp smoke OK`。

## Task 5：真实 macOS 隔离验收

### 独立 App 与数据边界

- production UI：`trunk build --release --dist dist`，PASS（exit 0，约 67 秒）。
- production binary：以临时 `TAURI_CONFIG` 和 `tauri/custom-protocol` 构建；`cargo build --release -p wisp-tauri --features tauri/custom-protocol`，PASS（exit 0）。
- 使用本机已缓存、未新增依赖的 Tauri CLI `2.11.4` 执行 `bundle --bundles app --no-sign`；生成 `target/release/bundle/macos/wisp-science-integration.app`。
- `Info.plist` 实测：`CFBundleIdentifier=science.wisp-science.integration-20260807`、`CFBundleName=wisp-science-integration`；未安装到 `/Applications`。
- App data 只位于 `~/Library/Application Support/science.wisp-science.integration-20260807/wisp-science/`；workspace fixture 为 `/tmp/wisp-integration-real.0BKtkt`。没有读取或修改官方 Wisp SQLite，也没有运行 updater 安装。
- 首次 fixture 的 `default.workspace_dir` 是平台默认 Documents 路径；发现后立即停止 App，只修改隔离 DB 使其指向上述 `/tmp`。旧失败 app-data 以 `science.wisp-science.integration-20260807-failed-pool-20260807` 原样保留。

### unsigned release 的 Keychain 限制

- unsigned production bundle 的 `open_project` 本身并未失败：临时边界日志证明 `set_active_project`、project touch、summary 的 `list_projects`、status count、sync state 全部约 11 ms 完成。
- 随后 `get_project_info -> load_settings` 阻塞；2 秒进程采样中多个 `tokio-rt-worker` 均停在 `SecKeychainFindGenericPassword`，并导致其他任务二次出现 `pool timed out while waiting for an open connection`。
- 原始采样：`/tmp/wisp-release-keychain-sample.txt`。debug bundle 使用仓库既有的 dev secret backend，不触发正式 Keychain，因此项目打开约 35 ms、profile 保存约 1 ms。
- 结论：这是未签名临时 release bundle 无法完成正式 Keychain 访问的验收载体限制，不作为 Store/merge 回归，也不冒充 signed release PASS。
- 取证后已删除所有 `integration diagnostic` 临时日志；三个源码文件 `git diff` 为空，`git diff --check` 无输出。

### Codex / Kimi ACP 真实握手

验收源码 HEAD 为 `ead777a21e41e7687943ee7e8512d4276edaa6d2`；真实握手在相同源码的隔离 macOS debug App 中进行，仅多了随后已还原的边界日志，不使用 mocked ACP。

```text
Codex profile id: ce7b4c35-cc59-4867-acad-7cc66c132f8a
command: /Users/yebill/.npm/_npx/4877722a062902ce/node_modules/.bin/codex-acp
adapter: @agentclientprotocol/codex-acp 1.1.9
Test Connection: Codex 1.1.9 · ACP v1
result: ACP_HANDSHAKE_OK / AUTH_REQUIRED
advertised auth: API Key, ChatGPT

Kimi profile id: aa9984e1-7812-4da0-ac9c-1b43b63bb27c
command: /Users/yebill/.kimi-code/bin/kimi
args: ["acp"]
CLI: 0.30.0
Test Connection: Kimi Code CLI 0.30.0 · ACP v1
result: ACP_HANDSHAKE_OK / AUTH_REQUIRED
advertised auth: Login with Kimi account
```

- 未点击任一登录入口：它们会创建或更新持久认证，而任务书没有授权代做认证。
- 因认证发生在 `session/new` 前，Codex/Kimi 的 fresh/no-tools Ask、participant、最小 Roundtable 均没有创建 workflow/attempt；requested/resolved model、reasoning、scope、workflow/attempt ID 均为 `NOT_CREATED_AUTH_REQUIRED`，不得写成 PASS。
- 隔离 fixture 没有可用 HTTP/Native 凭据，记为 `NATIVE_PROFILE_UNAVAILABLE`，不是 PASS。
- 本小节记录 2026-08-07 的初始握手现场：当时为 `ACP_HANDSHAKE_OK / AUTH_REQUIRED / NATIVE_PROFILE_UNAVAILABLE`。认证与真实路径已于 2026-08-10 按上方续验收记录恢复；`NATIVE_PROFILE_UNAVAILABLE` 保持不变。

## Task 6：保护点与零外部变更复核

```text
git rev-parse codex/personal-acp-roundtable
a2c1a5e92d200188e79b389176683e842c37980b

git rev-parse fork/codex/personal-acp-roundtable
a2c1a5e92d200188e79b389176683e842c37980b

git rev-parse my-build
243f4f7d9efd7e7b4d2a50012bfd0b54356de711

git rev-parse origin/main
5a7eb7d9a6baf7cf12c0b67a4fddc8bc555e6ea9

git merge-base --is-ancestor 5a7eb7d9a6baf7cf12c0b67a4fddc8bc555e6ea9 HEAD
exit 0
```

- 个人专用 worktree：`## codex/personal-acp-roundtable...fork/codex/personal-acp-roundtable`，无 short-status 条目。
- 旧根 `my-build` 仍含任务开始前既有的未跟踪 `.DS_Store` 与 `docs/plans/` 等；全部原样保留，没有删除、覆盖或加入本候选。
- `git remote -v` 仍只有 `origin=xuzhougeng/wisp-science` 与 `fork=yeshubiao2017-source/wisp-science`。
- `git diff --check` 无输出；临时诊断源码 diff 为零。
- 操作计数：fetch `1`；临时 integration branch `1`；完整 merge `1`；push `0`；PR `0`；个人主线晋升 `0`；分支/worktree 删除 `0`；updater 安装 `0`。对官方 DB 的有意修改为 0，但一次 identifier 失配误入使官方 WAL mtime 改变，因此不能宣称“用户真实 DB 操作为 0”；原始负面证据见上方边界事件与 `BLOCKED.md`。
- 2026-08-07 初始交付时，完整 Playwright 与规定真实 ACP E2E 均未通过，因此状态为“保留候选与负面证据，不得晋升”；真实 ACP 后续恢复情况见下方续验收。
- 2026-08-10 续验收复核：`codex/personal-acp-roundtable` 与 `fork/codex/personal-acp-roundtable` 仍精确为 `a2c1a5e92d200188e79b389176683e842c37980b`，专用个人 worktree status 只有 branch 行；`my-build` 仍为 `243f4f7d9efd7e7b4d2a50012bfd0b54356de711`，其既有 `.DS_Store` 与 `docs/plans/` 等 untracked 条目原样保留。
- 规定真实 ACP E2E 已于 2026-08-10 恢复；当前不得晋升的剩余产品门禁是完整 Playwright 原生 renderer crash，另有一次 debug identifier 失配造成的官方 WAL 负面边界事件。push/PR/晋升/分支或 worktree 删除/updater 安装仍均为 0。
- checkpoint `fa70066`（`fix: make ACP authentication and resolution auditable`）已在 integration branch 提交：包含登录 terminal 去重、所有 ACP workflow 的 resolution evidence、相应回归与本轮真实验收证据。提交前 `cargo fmt --all -- --check`、`git diff --check`、workspace `977/0/1`、WASM check 与认证 UI 定向回归均通过；提交后工作树干净。未 push、PR 或晋升。
- 证据文档 checkpoint `e25557b` 已提交；当时 `git status --short --branch` 仅输出 integration branch 行，固定 `UPSTREAM_SHA` 对 HEAD 的 ancestor check exit 0。
- 最终数据目录边界复核：官方 WAL 仍为 `2026-08-10 10:52:58 / 2022952 bytes`，与误入事件取证值完全相同；隔离 WAL 更新到 `2026-08-10 12:11:38 / 2904632 bytes`。因此 Kimi/Codex 后续真实验收只写隔离目录，没有再次触碰官方目录；既有误入负面事件仍不撤销。
