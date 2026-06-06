# 5 支柱详解

> 配套 SKILL.md § 1。本文档展开每个支柱的设计动机 + 实战细节。

## P1 文档分形（Document Fractal）

### 设计动机
vibecoding 项目里，文档常常被当成"一个大文件"——导致：
- 不知道哪个文档负责什么
- 多个文档覆盖同一内容
- 改一个地方不知道还要改哪里

**解法**：把"项目文档"分解为独立的**分形单元**。

### 二维正交矩阵

| 维度 | 含义 | 值 |
|---|---|---|
| **L 层级** | 作用域 | L0 / L1 / L2 / L3 |
| **T 类型** | 内容性质 | business-arch / tech-arch / plan / spec / api / decision / retrospective / changelog |

L 和 T 正交。**一个文档 = (L, T) 坐标 + 唯一内容**。

### 元数据
每个文档单元有 6 个核心字段：
```
id, type, level, canonical, state, last_commit
```
+ 3 个可选字段：
```
related_code, related_docs, natural_lifespan
```

### 单一索引
所有文档登记到 `.doc-gov/index.json`，机器可读 + 工具可查。

## P2 单一真源（Single Source of Truth）

### 设计动机
文档散在多处 = 不知道哪个最新。每个文档单元必须有**唯一权威位置**。

### 派生 vs 真源
- **真源**：`docs/{level}/{id}.md`（canonical）
- **派生**：README 引用、代码注释引用、对话中引用

派生不是真源。任何文档内容的修改必须改真源。

### 实施机制
- `index.json` 的 `canonical` 字段是真源路径
- G1 SSoT 门禁检查重复 ID / 重复 path
- 跨引用必须指向 canonical（如 `[withdraw-spec](../L3/withdraw-spec.md)`）

## P3 原子化变更（Atomic Changes）

### 设计动机
**全文件重写 = 失去 diff 上下文 = 失去 reviewability**。
这是文档维护失败的最常见模式——AI 续接会话时往往全重写。

### Git 化
- 每个文档修改 = 1 个 commit
- 1 个 commit 只改 1 个或少数文档
- 用 git 评审（不是文档评审）

### 禁止全重写
G2 门禁检查：
- 1-2 文件被改 + 超过 200 行 → FAIL
- 1-2 文件被改 + 超过 100 行 → WARN
- 3+ 文件被改 + 超过 500 行 → WARN

### 增量修改优先
宁可"补 5 段"也不要"删 100 段再写 200 段"。

## P4 触发式同步（Trigger-based Sync）

### 设计动机
"代码改完顺手改文档"——靠人记得，必然失败。必须**事件驱动**。

### 3 类触发

[1] **代码 commit** → pre-commit hook 跑 G3 检查
[2] **feature/fix 完成** → kanban 任务必填 `docs_updated` 字段
[3] **函数签名变更** → AST 扫描 → 列受影响文档

### G3 实现
文档 `mtime` ≥ 关联代码的最近 commit 时间 → PASS
否则 → WARN（文档可能过期）

### MVP 局限
v0.1 用 mtime，不抗 `touch` 攻击。v0.2 加 baseline 哈希。

## P5 生命周期（Lifecycle）

### 设计动机
文档没有"过期"概念 = 永远陈旧无人问津。

### 5 状态机
```
draft → active → frozen → deprecated → archived
```

### 迁移规则
| from | to | 触发 |
|---|---|---|
| draft | active | 通过 G1 + 至少 1 个 related_code |
| active | frozen | `doc-gov freeze <id>` 显式 |
| active | deprecated | G4 自动检测（超期） |
| deprecated | active | 再次 commit 激活 |
| any | archived | `doc-gov archive <id>` |

### type 决定自然周期
| type | 周期 | 过期动作 |
|---|---|---|
| plan | 30d | 强制人类签字 |
| api | 60d | warn → deprecated |
| spec | 90d | warn → deprecated |
| business-arch / tech-arch | 180d | warn |
| decision / retrospective / changelog | permanent | 不检查 |

### 关键洞察
"过期的文档 = 比没有文档更危险"——它给人错误的依赖。
**强制过期**比"留作参考"更负责。
