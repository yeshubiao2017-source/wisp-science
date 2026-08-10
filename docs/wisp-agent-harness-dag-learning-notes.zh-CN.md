---
title: Wisp Science 多 Agent、Harness 与科研控制平面学习笔记
aliases:
  - Wisp Agent 架构笔记
  - 科研多 Agent 学习笔记
tags:
  - AI-Agent
  - Wisp-Science
  - Harness
  - Multi-Agent
  - DAG
  - Delegation
  - BioAgent
status: living-note
created: 2026-08-03
updated: 2026-08-06
source_snapshot:
  upstream_snapshot_date: 2026-08-03
  upstream_main_version: 0.32.0
  upstream_main_commit: d8dfac1a2122a755bdc95348c51eb71991f61dec
  latest_official_release: v0.28.0
  personal_feature_branch: codex/personal-acp-roundtable
  personal_feature_commit: 54bf7af71157cf3a0f5c202a38290811b7945e45
---

# Wisp Science 多 Agent、Harness 与科研控制平面学习笔记

> [!summary] 核心结论
> **模型不是 Agent，Prompt 也不是 Agent。** 一个可管理的专业 Agent，至少是“版本化的 Agent Profile + Harness + Context Contract + Skills/Tools + Validators + 输出契约”。Wisp Science 最适合承担科研控制平面；Codex、Claude Code、Kimi 等适合作为可替换的执行 Agent。日常专家咨询默认使用 fresh one-shot；需要重复、并行、审查和恢复的任务才进入 DAG/Delegation。

## 1. 从第一性原理理解 Agent

可以把整个系统拆成八层：

| 层 | 回答的问题 | 例子 |
|---|---|---|
| Model | 谁负责生成与推理？ | GPT、Claude、Kimi |
| Harness | 如何组织模型工作？ | Codex Harness、Wisp Harness、Claude Code Harness |
| Agent Profile / Specialist | 这个 Agent 是谁、负责什么？ | Bioinformatics Analyst、CNS Editor、Reader |
| Context Contract | 它这次究竟看到了什么？ | `ContextPacket`、附件引用、排除项、内容哈希 |
| Skill | 它应按什么程序完成专业任务？ | 文献证据审计、scRNA pseudobulk 检查、CNS 编辑规范 |
| Tool / MCP / Connector | 它可以访问或操作什么？ | PubMed、文件、R/Python、SSH、数据库 |
| Validator / Eval | 如何证明结果满足规则？ | patient-level 检查、FDR 检查、引用支持度、gold tasks |
| Artifact / Decision | 什么结果被长期保存和采纳？ | 报告、表格、代码、证据包、PI Decision |

因此，“创建一个 CNS Editor Agent”不应只是在一个长对话中写一段很长的 system prompt。更稳妥的定义是：

> **Agent = 可版本化的专业角色配置；Session = 该配置的一次运行实例。**

应该长期保存的是 Agent 的定义、版本、能力边界和评估记录，不是把某次会话的全部历史永久塞进 Agent。

## 2. Harness 到底是什么

Harness 是模型外面的工程控制层，通常负责：

- 组装 system/project/user context；
- 选择模型和 reasoning effort；
- 暴露 Skills、Tools、MCP 和文件；
- 管理权限、审批、sandbox 和秘密信息；
- 驱动 agent loop 与 tool calls；
- 保存 session、run、trace、artifact 和 provenance；
- 处理取消、超时、失败恢复和上下文压缩。

### Codex Harness 与 Wisp Harness

Codex 的强项是通用软件工程与受控执行：`AGENTS.md`、Skills、Plugins、MCP、工具权限、sandbox、worktree、subagents、任务状态和上下文压缩都属于它的 Harness。

Wisp 也有真正的 Harness，只是它分布在项目不同模块中：

- `wisp-core`：agent loop、context、memory、provenance、Delegation；
- `wisp-tools`：文件、搜索、shell 等工具；
- `wisp-skills`：Skill 发现与调用；
- `wisp-store`：session、workflow、attempt、artifact 等持久化；
- Tauri runtime：Native/ACP 调用、取消、事件和 UI 桥接；
- 科研产品层：Project、ExecutionContext、Run、Artifact、Paper、Decision、Research Graph。

两者不是谁替代谁，而是可以形成嵌套 Harness：

```mermaid
flowchart LR
    U["研究者 / PI"] --> W["Wisp 外层 Harness<br/>项目、权限、上下文、工作流、证据"]
    W -->|Native| M["模型 API"]
    W -->|ACP| C["Codex / Claude Code / Kimi 内层 Harness"]
    C --> M2["对应模型"]
    W --> A["Artifact / Decision / Research Graph"]
```

当 Wisp 通过 ACP 调用 Codex 时，Wisp 管“为什么调用、给什么上下文、是否采纳”；Codex 管“怎样完成这次受控执行”。这也是 ACP 计量有时明显大于 Wisp 可见问题文本的原因：其中包含内层 Harness 的指令和运行上下文，不等于 Wisp 的 `ContextPacket` 本身有那么大。

## 3. 一个专业 Agent 应该怎样创建和保存

建议把 Wisp 里的“创建 Agent”实现成一个薄的、可版本化的 Profile，而不是永久运行的隐藏会话。最小字段如下：

```yaml
# 概念示例，不代表 Wisp 当前已经采用此精确 schema
id: cns-editor
version: 1
name: CNS Editor
purpose: 审阅面向 Cell/Nature/Science 的论文论证、结构和证据边界

instructions:
  - 区分已证实结论、合理推断和待验证假设
  - 检查 claim 是否被 figure、统计结果和引用直接支持

context_policy:
  source: explicit_context_packet
  memory: explicit_only
  exclude: [hidden_reasoning, raw_tool_logs, secrets]

skills:
  - manuscript-claim-audit
  - citation-support-check

tools:
  allowed: [literature_search, project_read]
  denied: [project_write, code_execution]

executor_preference: claude-acp
model_preset:
  model: pinned-model-id
  reasoning_effort: high

output_contract:
  sections: [major_concerns, unsupported_claims, revision_actions]

validators:
  - citation_support
  - claim_evidence_alignment
```

真正值得保存的内容包括：

1. `profile_id`、版本和用途；
2. instructions 与评分 rubric；
3. 允许的 Skills、Tools、MCP、数据源和权限；
4. 首选 executor、模型及 reasoning preset；
5. context policy 和输出 schema；
6. validators、gold eval 结果及最后验证日期；
7. 哪些记忆经研究者明确批准成为长期事实。

不建议默认保存：hidden reasoning、原始 tool logs、secret、未经确认的模型结论，以及一条会不断膨胀的永久子会话。

### 为什么越专业不等于上下文越长

专业程度主要来自“更好的选择规则”，而不是“无限堆上下文”：

- Profile 定义稳定角色和边界；
- Skill 定义专业步骤；
- Source Registry 决定去哪里找证据；
- ContextPacket 只装本次需要的材料；
- Artifact/Memory 通过引用按需取回；
- Validator 负责机械检查。

一个优秀的 Bioinformatics Agent 不应每次读完全部项目历史；它应知道本次分析需要哪些样本表、数据版本、设计矩阵、统计单位和已有 Artifact，并能明确报告缺失项。

## 4. 多 Agent 协作的四种不同产品

### 4.1 Side Chat：临时草稿纸

适合：“请另一个模型快速看一下我刚才的问题。”

- fresh session；
- 最近一段上下文；
- 不进入正式 workflow；
- 不承担完整 provenance；
- 回答用完即可丢弃。

### 4.2 Ask Agent Once：一次性专家会诊

适合：“让 CNS Editor 只读当前问题和两个指定 Artifact，给一份可追溯意见；由我决定是否采纳。”

它比 Side Chat 多出的不是“能问另一个模型”，而是：

- 显式选择 `Specialist`；
- 显式选择上下文范围；
- 生成 `ContextPacket` 与 `ContextReceipt`；
- 记录 requested/resolved model 和 executor 配置；
- 保存 Side Answer 和 workflow attempt；
- 回答不会自动污染父会话、Decision 或长期 Memory；
- 研究者可显式 Adopt，或保存为 Artifact/Decision。

因此它可以理解为一个**受控、可追溯的单节点 DAG**。

### 4.3 Delegation：父 Agent 分派工作

Delegation 解决的是：“谁把任务拆开、交给谁、怎样收集结果？”父 Agent 可以分派 A 做证据检索，B 做统计审查，再把结果交给 C 综合。它关心任务所有权、依赖、能力、预算、失败和回收。

### 4.4 Roundtable：有界的结构化多专家讨论

Wisp Roundtable 的 canonical 结构是：

```mermaid
flowchart LR
    Q["研究问题"] --> A["Seat A 独立方案"]
    Q --> B["Seat B 独立方案"]
    Q --> C["Seat C 独立方案"]
    A --> X["交叉审阅"]
    B --> X
    C --> X
    X --> H["Chair synthesis"]
    H --> P["PI 审批 / Decision"]
```

它是 bounded/auditable DAG，不是多个模型长期待在同一聊天室里自由发言。持久 hidden child sessions 会把 Stop、Delete、Rewind、Transfer、Export、迁移、重启恢复和版本兼容都变成长期负担，所以更适合作为个人实验功能，不适合作为 Wisp 核心默认架构。

## 5. DAG 与 Delegation 的区别

- **DAG** 描述任务之间的拓扑：哪些可并行，哪些必须等待，失败后从哪里重试。
- **Delegation** 描述任务怎样被创建、分派给执行者并回收。
- **Specialist** 描述谁最适合完成节点。
- **Executor** 描述该节点实际由 Native、Codex ACP、Claude ACP 或其他 Harness 执行。
- **Artifact** 是节点产生的可追溯结果。
- **Validator** 是对 Artifact 的规则检查。

一个生物医学示例：

```mermaid
flowchart LR
    Q["研究问题与纳入标准"] --> D["Data Auditor<br/>数据与样本审计"]
    Q --> L["Evidence Agent<br/>文献与临床证据"]
    D --> A["Bioinformatics Analyst<br/>正式分析"]
    L --> A
    A --> V["Statistical Validator"]
    A --> R["Scientific Reviewer"]
    V --> S["Chair synthesis"]
    R --> S
    S --> P["PI Approval"]
```

这里多 Agent 的价值不是“投票人数更多”，而是隔离职责、保留独立证据、暴露冲突，并允许对特定节点重跑。多个 Agent 使用同一份错误数据时仍可能一起犯错，所以 DAG 不能替代数据审计和 Validator。

## 6. Wisp 作为科研平台的正确边界

Wisp 很适合作为科研控制平面，统一管理：

- Project 与研究问题；
- 本地、WSL、SSH、GPU 等 ExecutionContext；
- Python/R、Run、Artifact 和 provenance；
- 文献、数据资产、Research Graph、Paper 和 Decision；
- Skills、MCP、ACP、Delegation、Roundtable 与审批。

但 Wisp 本身不是“科学正确性保证”。Biomedical Agent 的真正专业壁垒应尽量放在 Wisp 核心之外：

1. **Source Registry**：PubMed、Europe PMC、ClinicalTrials.gov、GEO、TCGA、UniProt 等来源的能力、分页、许可和故障状态；
2. **Evidence Contract**：每个 claim 关联原文、数据、代码、参数、版本和置信度；
3. **Biomedical Validators**：sample/patient-level、pseudobulk、配对设计、批次效应、FDR、样本量、clinical endpoint；
4. **Formal / Exploratory 分层**：探索性结果不能自动升级为正式结论；
5. **Gold Eval**：使用答案已知的真实课题做盲测和回归；
6. **PI Gates**：假设、正式分析计划、外部运行和结论发布分别审批；
7. **冻结环境**：正式分析调用可复现的 `pixi` 项目，而不是临时拼装环境。

长期分工可以概括为：

> - `Wisp upstream = 科研控制平面`
> - `Codex / Claude Code / Kimi = 可替换执行 Agent`
> - `个人薄层 = Agent presets + Ask Agent Once 产品层`
> - `Biomedical Skills / MCP / Validators / Evals = 专业护城河`

## 7. 关于 token：“不做 Wisp 预算”不等于无限

当前个人版 one-shot 验收中，出现的 `Agent exceeded its token budget` 主要是 Wisp Delegation 对 ACP usage 的本地预算判定。可以让 one-shot 不再走这条预算限制，但仍应保留：

- 90 秒一类的有界超时；
- Stop / Cancel；
- read-only 和 no-tools；
- ContextPacket 大小与完整性状态；
- provider 自身的 context window、账号配额和速率限制。

也就是说，可以“不按 ACP 上报的内部 token 数阻断本次咨询”，但不能把本地 Agent、ACP 或模型描述成真正无限。

## 8. 上游 Side Chat 与个人 Ask Agent Once（2026-08-03 调研快照）

| 能力 | 上游 Side Chat | 个人 Ask Agent Once |
|---|---:|---:|
| fresh one-shot session | 有 | 有 |
| 另选 Native/ACP executor | 有 | 有 |
| 无工具、超时、取消 | 有 | 有 |
| 临时快速回答 | 强 | 可以 |
| 独立 Specialist Profile | 弱/无 | 有 |
| 显式 context scope | 自动取近期文本 | 有 |
| ContextPacket / Receipt | 无正式契约 | 有 |
| workflow attempt 持久化 | 无 | 有 |
| requested/resolved 配置快照 | 弱 | 有 |
| 显式 Adopt | 无正式流程 | 有 |
| 保存为 Artifact / Decision | 无正式流程 | 可扩展 |

因此不应维护两套重复的 ACP 执行引擎。更稳妥的方向是：**复用上游稳定的 read-only one-shot primitive，在外面保留个人版的 Specialist、ContextPacket、ContextReceipt、持久化和显式采纳层。**

## 9. 个人 fork 的维护策略

### 历史上游快照（2026-08-03）

- 当时上游 `main` 的 workspace source version 为 [`0.32.0`](https://github.com/xuzhougeng/wisp-science/blob/main/Cargo.toml)。
- 当时 GitHub 标记为 Latest、提供正式安装资产的 Release 为 [`v0.28.0`](https://github.com/xuzhougeng/wisp-science/releases/tag/v0.28.0)。
- 这些是带日期的历史快照，不是当前远端事实；每次同步前都必须重新查询。
- 个人 App 的 updater 仍指向官方 Releases。未建立个人 feed、签名和独立 bundle identifier 前，不应在个人版里直接安装官方更新，否则已安装 App 可能被官方构建替换。

### 个人主线事实（2026-08-06）

- 个人产品线已经统一到 `codex/personal-acp-roundtable`，验收 HEAD 为
  `54bf7af71157cf3a0f5c202a38290811b7945e45`。
- Ask Agent Once 已完成真实 Codex ACP 验收、合并与个人 fork push；Native profile
  仍未配置，因此 Native E2E 保持 `pending`。
- 旧根目录 `my-build` 仍是 v0.20.0 历史基线，不是个人产品主线。
- 现役分支、updater 和同步流程以
  [`personal-fork-maintenance.md`](personal-fork-maintenance.md) 为准，本学习笔记不再
  维护易漂移的远端 ahead/behind 数字。

### 现在最合适的做法

> [!important] 建议
> Ask Agent Once 已完成个人线验收。下一步不要继续扩大核心分叉，也不要把移动中的
> 上游 `main` 零散文件直接抄入个人主线；同步上游时另建临时 integration branch。

建议按以下顺序：

1. **保持个人主线稳定**：当前用 `codex/personal-acp-roundtable` 表示个人产品线，旧
   `my-build` 只保留为历史基线。
2. **同步前刷新事实**：重新核对上游当前 commit、Release、migration 和兼容性，不能
   沿用 2026-08-03 的版本快照。
3. **使用临时 integration branch**：完整吸收一个明确上游基线，不在个人主线直接
   试合并，也不要到处 cherry-pick UI 文件。
4. **个人差异保持为薄层**：ACP preset/model/effort、首轮前配置、显式 ContextPacket
   和 Ask Agent Once 产品层；尽量复用上游执行 primitive。
5. **跑完整验证后再晋升**：Rust workspace、UI WASM、Playwright，以及一次真实
   Native 和一次真实 ACP 手工验收。
6. **专业能力外置**：BioAgent/CNS Editor 继续落在 Skills、MCP、Validators 和 Evals，
   不扩张 Wisp 核心生命周期。

### 为什么不建议“只整合部分上游代码”

安全修复或真正独立的小 bug 可以单独 backport；但普通功能往往同时依赖 migration、store schema、Tauri command、内部 API、UI state 和测试。随机 cherry-pick 可见 UI 容易得到“能编译但生命周期不一致”的个人版。

所以长期策略不是“永远不跟上游”，也不是“当前分支立刻追 main”，而是：

> **个人产品线稳定运行；临时同步分支定期完整吸收一个明确上游基线；全量验证通过后再晋升。**

## 10. 下一阶段的最小产品路线

1. 配置可用 Native profile，补齐 Ask Agent Once 的 Native E2E；
2. 在上游同步评估中判断 one-shot 是否可复用上游 read-only ACP primitive，避免长期维护重复执行路径；
3. 做最小“创建 Agent”界面：`Specialist + AgentPreset + Executor binding`；
4. 先做两个可验证 Profile：`Bioinformatics Reviewer` 与 `CNS Editor`；
5. 每个 Profile 配一个小 Skill、一个 Validator、一个 gold eval，而不是先堆长上下文；
6. 把正式生物医学能力继续放在独立 Skills/MCP/Validators/Evals 层。

## 11. 后续学习问题

- 什么信息应进入 `ContextPacket`，什么只应以 Artifact ref 提供？
- Agent Profile 升级后，旧 Decision 如何保留可复现的版本快照？
- 什么任务值得使用 Roundtable，什么任务 one-shot 已足够？
- Validator 应阻止工作流，还是只降低结果置信度？
- 如何用 gold tasks 区分“模型更聪明”和“Harness 更可靠”？
- 如何让 Wisp 保存明确批准的科研记忆，而不把整段对话变成污染源？

## 12. 一句话架构

> **Wisp 保存研究状态、工作流与证据；Agent Profile 保存专业角色；Codex/Claude/Kimi Harness 执行一次任务；ContextPacket 控制它看见什么；DAG 控制任务依赖；Validator 检查 Artifact；最终是否采纳由研究者决定。**
