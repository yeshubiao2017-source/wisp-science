# 最新上游整合执行进度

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
- `Task 5 — 真实 macOS ACP 验收`：blocked（Codex/Kimi ACP 握手通过但均要求新认证；Native profile 不可用）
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
- 当前真实验收状态：`ACP_HANDSHAKE_OK / AUTH_REQUIRED / NATIVE_PROFILE_UNAVAILABLE`；候选不得晋升。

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
- 本轮操作计数：fetch `1`；临时 integration branch `1`；完整 merge `1`；push `0`；PR `0`；个人主线晋升 `0`；分支/worktree 删除 `0`；用户真实 DB 修改 `0`（只改隔离 fixture DB）；updater 安装 `0`。
- 因完整 Playwright 与规定真实 ACP E2E 未通过，最终状态为“保留候选与负面证据，不得晋升”，不是完成验收。
