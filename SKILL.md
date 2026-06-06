---
name: doc-maintenance-system
description: 文档维护体系 — 5 支柱 + 4 门禁 + 二维分形（L 层级 × T 类型）。解决 vibecoding 场景下文档散乱存放、版本不一致、AI 不主动更新、全文件重写 4 大痛点。CLI (Rust) + 配置驱动 + 5 扩展点 + 18 内置模板，开箱即用。触发词：文档维护、文档体系、文档治理、doc governance、doc maintenance、文档散乱
version: 0.1.0
created: 2026-06-06
updated: 2026-06-06
potency: 0.85
associated_seeds:
  - doc_governance
  - doc_atomic_changes
  - doc_ssot
  - doc_lifecycle
  - doc_type_taxonomy
  - plugin_extensions
depends_on: []
related_skills:
  - norm-driven-development   # 平级，可选协作（自动读 .ndd/ 目录）
  - human-ai-collaborative-development
  - doc-unification-workflow
  - project-norm-setting
---

# doc-maintenance-system v0.1

> 文档维护体系 — 让"修改文档"和"修改代码"具备同等工程化纪律。

## 0. 痛点

vibecoding 场景下 4 大痛点：

[1] 散乱存放 — 文档到处放，无规范位置
[2] 版本管理不一致 — 不知道哪个是最新的
[3] AI 不主动更新文档 — 任务完成时跳过 docs
[4] 全文件重写 — 失去增量历史，diff 不可读

## 1. 核心理念：5 支柱

| 支柱 | 解决什么痛点 | 一句话 |
|---|---|---|
| P1 文档分形 | 散乱存放 | 文档 = L 层级 × T 类型的二维矩阵 |
| P2 单一真源 (SSoT) | 版本不一致 | 每个文档单元有唯一权威位置，其他都是派生的 |
| P3 原子化变更 | 全文件重写 | 文档变更 = git commit 单元，禁用 diff > 60% 重写 |
| P4 触发式同步 | AI 不更新 | 代码变更 → 强制评估 related_docs → 决策 update/skip |
| P5 生命周期 | 文档陈旧 | draft → active → frozen → deprecated → archived |

## 2. 4 门禁（与 5 支柱映射）

| 门禁 | 校验 | 触发 | 力度 |
|---|---|---|---|
| G1 SSoT 一致性 | index.json 每单元有唯一 canonical path | `init` 后 / `bind` 后 | warn |
| G2 原子化变更 | git diff --stat 比例 ≤ 60% | pre-commit | block |
| G3 触发式同步 | docs/*.md mtime ≥ code commit time | pre-commit / `check` | block |
| G4 生命周期 | active 文档超 natural_lifespan 无 commit | `check` / cron | warn → deprecated |

## 3. 6 命令速查

| 命令 | 作用 |
|---|---|
| `doc-gov init` | 初始化：生成 `.doc-gov/` + `docs/` + `index.json` |
| `doc-gov new <id> --type X --level Y` | 新建文档（按 type×level 自动选模板） |
| `doc-gov bind <doc-id> <code-glob>` | 文档↔代码绑定 |
| `doc-gov check [--staged-only] [--fail-on warn\|block\|none]` | 跑 G1+G3+G4 |
| `doc-gov audit [--level 1-4] [--format text\|json\|md]` | 4 门禁全跑 |
| `doc-gov status [--group-by type\|level]` | 状态机可视化 |
| `doc-gov diff <doc-id>` | 文档 vs 代码 diff |
| `doc-gov type list\|add\|remove` | 类型管理 |
| `doc-gov install-hook` | 装 pre-commit hook |

## 4. 状态机

```
draft → active → frozen → deprecated → archived
  |________|________|___________|__________|
  自由改   走 PR    锁版本     仍可见     移出主目录
                走变更流程    不可改
```

迁移规则：
- `draft → active`：通过 G1 SSoT 检查 + 至少 1 个 related_code
- `active → frozen`：显式 `doc-gov freeze <id>`
- `active → deprecated`：G4 触发（超 natural_lifespan 无 commit）
- `deprecated → active`：再次 commit 激活
- `any → archived`：`doc-gov archive <id>`

## 5. 文档类型（type 维度）— v0.1 内置 8 类

### 5.1 8 内置 type

| type | 用途 | natural_lifespan | 默认层级 | 过期动作 |
|---|---|---|---|---|
| business-arch | 业务架构（定位/能力/原则/KPI）| 180d | L1 | warn |
| tech-arch | 技术架构（模块/数据流/错误链）| 180d | L1 | warn |
| plan | 路线图/任务/迭代计划 | 30d | L2-L3 | 强制人类签字 |
| spec | 规范/规约（功能/数据契约）| 90d | L1-L3 | deprecated |
| api | 接口文档（请求/响应/错误码）| 60d | L2-L3 | deprecated |
| decision | ADR 决策记录 | 永久 | L1-L3 | 不检查 |
| retrospective | 复盘/教训/坑点 | 永久 | L1-L2 | 不检查 |
| changelog | 变更日志 | 永久 | L1 | 不检查 |

### 5.2 Type × Level 二维矩阵

```
        L0   L1                        L2              L3
plan    —    项目路线图                 模块计划         功能任务
spec    —    项目规范                   模块规范         功能规范
api     —    —                          模块接口         功能接口
business-arch  —  业务架构           —               —
tech-arch    —  技术架构              模块架构         —
decision  —  战略决策                  模块决策         功能决策
retrospective —  项目复盘             模块复盘         —
changelog  —  项目变更日志            —               —
```

### 5.3 自定义 type（v0.2 计划）

v0.1 type 锁死，v0.2 通过 `.doc-gov/config.toml` 支持：

```toml
[types.architecture-decision]
extends = "decision"
natural_lifespan = "permanent"
default_level = "L1"
template = ".doc-gov/templates/adr.md.template"
```

## 6. 5 扩展点（v0.1 实现 3，v0.2+ 押后）

| # | 扩展点 | v0.1 实现 | v0.2 押后 |
|---|---|---|---|
| 1 | type 列表 | config.toml 注册（v0.1 内置 8 锁死）| `extends` 字段继承 |
| 2 | 模板路径 | 多目录加载 + 项目级覆盖 | 远程 git 仓库模板 |
| 3 | 代码模式 | `code-patterns.toml` 配 glob/AST | LSP 智能绑定 |
| 4 | 门禁规则 | 内置 G1-G4 锁死，配置调阈值 | Rust .so/.dll 动态门禁 |
| 5 | CLI 子命令 | `doc-gov-<plugin>` 独立 binary 自动发现 | 嵌入式 `doc-gov <plugin>:cmd` |

**3 层加载链**：内置（skill 目录）→ 项目级（`.doc-gov/`）→ 用户级（`~/.config/doc-gov/`），后者覆盖前者。

## 7. 安装 + 5 步快速开始

[1] 装 CLI
```bash
cargo install doc-gov
# 或下载 binary: ~/.local/bin/doc-gov
```

[2] cd 到项目
```bash
cd <your-project>
```

[3] init（生成 `.doc-gov/` + `docs/` + `index.json`）
```bash
doc-gov init
```

[4] 装 pre-commit hook
```bash
doc-gov install-hook
```

[5] 写第一个文档
```bash
doc-gov new my-feature --type spec --level L3
# → docs/l3/my-feature.md (从 templates/L3/spec.md.template 复制)
# → 自动注册到 index.json
```

## 8. AI 任务包协议（vibecoding 核心）

kanban 任务 body 必含 5 字段：

```
related_docs: [withdraw-spec, withdraw-api]
docs_updated: [docs/l3/withdraw-spec.md]   # 任务完成时勾选
docs_skip: []                              # 跳过必填理由
doc_type: spec                             # 任务对应的 type
doc_lifespan: 90d                          # 推导自 type
```

AI 完成判定：
- `docs_updated` 必填（至少 1 个，除非 `docs_skip` 非空）
- `docs_skip` 非空 = 必须有人类签字
- `doc_type` 必填，影响 G4 过期周期

## 9. 与 NDD 关系

| 维度 | 关系 |
|---|---|
| 类别 | 平级（都是 software-development/ 下） |
| 依赖 | 不依赖（`depends_on: []`），但运行时检测 `.ndd/` |
| 协作 | 项目有 NDD 时，`doc-gov` 自动读 `.ndd/features/*.json` 提取 related_docs |
| 互补 | NDD 管"规范"，doc-gov 管"规范对应的文档" |

## 10. 文件结构

```
doc-maintenance-system/
├── SKILL.md                       # 本文件
├── scripts/
│   ├── doc_gov.py                 # CLI 主程序（v0.1 Python，v0.2 换 Rust）
│   └── install_hook.sh            # pre-commit 安装器
├── templates/
│   ├── L0/                        # 元规范（v0.1 空，v0.2 加）
│   ├── L1/                        # 7 模板（plan/spec/decision/...）
│   ├── L2/                        # 6 模板
│   └── L3/                        # 3 模板
├── references/
│   ├── 5-pillars.md
│   ├── lifecycle-state-machine.md
│   ├── atomic-changes-workflow.md
│   ├── kanban-task-protocol.md
│   ├── extension-points.md
│   └── ssot-rules.md
├── examples/
│   └── empty-project/             # 脚手架示例
├── src/                           # Rust 模块（v0.2+）
│   ├── commands/
│   ├── gates/
│   └── config/
└── tests/
    └── e2e.rs                     # E2E 测试
```

## 11. 实施步骤（v0.1 roadmap）

| # | 步骤 | 状态 |
|---|---|---|
| 1 | 创 skill 目录骨架 + git init | done |
| 2 | 写 SKILL.md | step 2 |
| 3 | 写 .doc-gov/config.toml schema | step 3 |
| 4 | Rust project scaffold + 2 命令 (init/status) | step 4 |
| 5 | 18 模板 | step 5 |
| 6 | 6 命令 (bind/check/audit/diff/type) | step 6 |
| 7 | 4 门禁逻辑 | step 7 |
| 8 | install_hook.sh + pre-commit | step 8 |
| 9 | examples/empty-project 脚手架 | step 9 |
| 10 | E2E 测试 | step 10 |
| 11 | 5 references + changelog | step 11 |

## 12. 触发条件

启动新 vibecoding 项目 / 现有项目文档散乱 / 多人协作文档同步失败 / 交接新 agent 5 分钟内无法上手时使用本 skill。

## 13. 使用限制

- v0.1 仅支持 Markdown 文档
- v0.1 type 锁死 8 类，v0.2 支持自定义
- 4 门禁 G2+G3 强制 block（可在 config 调阈值）
- 与 NDD 协作模式：项目必须先有 `.ndd/` 目录
