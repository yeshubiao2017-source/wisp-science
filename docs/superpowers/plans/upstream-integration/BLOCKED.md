# 阻塞事项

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

## 真实 ACP：Agent 可握手，但缺少已授权认证

- Codex：`@agentclientprotocol/codex-acp 1.1.9`，真实 `Test Connection` 返回 `Codex 1.1.9 · ACP v1`，随后只提供 `API Key` / `ChatGPT` 认证入口。
- Kimi：CLI `0.30.0`，真实 `Test Connection` 返回 `Kimi Code CLI 0.30.0 · ACP v1`，随后只提供 `Login with Kimi account`。
- 任务书授权真实验收，但没有授权创建或更新持久登录凭据；中途无人可问，因此没有点击认证入口。
- 结果为 `ACP_HANDSHAKE_OK / AUTH_REQUIRED`。fresh/no-tools Ask、participant、最小 Roundtable 未创建 workflow/attempt，不能冒充 PASS。
- 隔离 fixture 没有可用 HTTP/Native 凭据：`NATIVE_PROFILE_UNAVAILABLE`。

## unsigned production 验收载体：macOS Keychain 阻塞

- 临时 bundle identifier 为 `science.wisp-science.integration-20260807`，App data 与 workspace 均隔离；未安装 App、未访问官方 SQLite、未运行 updater 安装。
- unsigned release 的项目打开后续在 `load_settings` 阻塞；`/tmp/wisp-release-keychain-sample.txt` 显示多个 runtime worker 停在 `SecKeychainFindGenericPassword`，并产生次生 pool timeout。
- 同源码 debug App 使用仓库既有 dev secret backend，项目打开与 ACP profile 保存正常；边界日志也证明 release 的 Store/open-project 查询均已完成。
- 该限制不判为 Store/merge 回归，但也不能替代 signed production App 验收。临时诊断代码已完全还原。
