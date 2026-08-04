# Ask Agent once v0 progress

- 目标：修复 secret、scope、no-tool、Stop、跨会话状态与 adoption 幂等，交付独立验收候选。
- 顺序：安全边界 → runtime 生命周期 → UI 状态 → 全量验证与本地分层提交。
- 最大风险：ACP Harness 的 provider 内部能力只能约束到 Wisp 可观察边界，不能作绝对隔离声明。
- 2026-08-01 任务0：branch/HEAD 与 14 modified + 3 untracked 现场一致。
- 基线：wisp-core 5、wisp-store 1、wisp-tauri 5、Playwright 6，均通过且定向 skip 0。
- 真实 Native/ACP：未运行，保留为 PENDING_USER_ACCEPTANCE。
- 2026-08-01 任务1：secret 测试先泄漏 env 值而失败，修复后通过；scope 测试先因类型/函数缺失失败，完成 core/backend/UI 后通过。
- 当前 scope：question_only（默认）、recent_visible_8、full_visible；packet/receipt 均保存 scope 与实际 message sequence。
- 2026-08-01 任务2：零工具预算测试先失败后转绿；ACP 空 cwd/首个 ToolCall fail-closed 测试转绿且 raw payload 不入 evidence。
- Ask-once 现先持久化并返回 accepted handle，再后台执行；Approved immediate Stop 与 Running/尚无 attempt 竞态测试均通过。
- 2026-08-01 任务3：失败时保留 question/quote/Artifact/prior；A/B 运行状态按 session 隔离，旧完成只清理匹配 workflow。
- Artifact/Decision 使用 `attempt_id + kind` 稳定身份；后端并发/重开 Store 幂等测试通过，UI 延迟双击只调用一次。
- Playwright 新增 accepted 后立即 Stop、blocked/provider error 恢复、A/B 并发、adoption pending、完整 UI reload 恢复。
- 扩大 Ask/Side Answer 定向 Playwright 16 项通过；目标原始 grep 于 2026-08-02 重跑 13/13，skip 0；真实 Native/ACP 仍为 `PENDING_USER_ACCEPTANCE`。
- 2026-08-02 用户明确把必要文件 `crates/wisp-core/src/delegation.rs` 补入任务白名单，提交门解除。
- 2026-08-01 任务4自动验收：workspace 738 passed＋process passed＋既有 doc ignored 1；UI Rust 157 passed；WASM check passed。
- 完整 Playwright 251 passed、既有 real-Motif skipped 1、failed 0；总数由此前 247 增至 252，skip 未增加。
- 独立 Native/ACP、dummy secret、scope、Stop、A/B、adoption、重启恢复清单已写入计划；状态保持 `PENDING_USER_ACCEPTANCE`。
- 未执行 fetch/merge/rebase/push/PR/updater/migration/dependency/lockfile/真实 provider；按授权建立三层本地提交。
- 独立审计补测：escaped-quote JSON secret 确定泄漏先复现，regex 修复后 Core 9/9。
- Artifact 现仅接收同父会话、项目根内、完整 UTF-8 文本（单个≤8000 bytes）；跨会话/超限 fail closed，Tauri Ask 11/11。
- accepted 前预占 Running；pre-start restart 显式 failed；无 attempt Stop 改为 CAS 取消，不再依赖 250ms 窗口。
- UI 增加 Artifact/Side Answer generation guard；A→B→A 延迟响应、pre-acceptance 保留、快捷 Ask 失败保留与 adoption 严格单调用测试通过。
- 独立审计修复后的全量验证完成；计划状态为 `AUTOMATED_VERIFICATION_COMPLETE / PENDING_USER_ACCEPTANCE`。
- 2026-08-04 真实验收发现 Store 拒绝 `max_tool_calls=0`、Ask-once 8k token gate 与标准
  ACP v1 `content.text` 解析三个问题；均完成最小修复并增加回归测试。
- Ask-once 现不设 Wisp token/cost gate，但继续固定 tools=0、无 write/execute/network/
  delegation 与 90 秒 timeout；该特例不影响 Delegation、Roundtable 或普通 reasoning。
- 真实 Kimi ACP 与 Codex ACP（GPT-5.6-Sol · Xhigh）均 succeeded；Codex 实际输入约
  25,430 tokens。Stop、fresh session、receipt、显式采纳幂等、重启恢复及 A/B 隔离 PASS。
- 最新自动证据：Store 79/79、Tauri Ask 11/11、workspace 全通过、fmt/diff/WASM 通过；
  Playwright 251 passed、1 existing skipped、0 failed。
- Native `Default` 因当前环境无可用 profile，在 workflow 创建前返回
  `unknown or unavailable executor profile: native`，未产生 attempt。当前状态更新为
  `REAL_ACP_ACCEPTED / NATIVE_PROFILE_UNAVAILABLE`，不得称所有 Executor 已真实验收。
- 验收运行起点 HEAD 为 `f796965`；本轮四个 source 修复与三个验收记录归入一个独立
  本地提交。未执行 fetch/merge/rebase/push/PR/删除/更新。
