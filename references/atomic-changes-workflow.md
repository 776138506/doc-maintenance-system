# 原子化变更工作流

> 配套 SKILL.md § 1 支柱 P3 + § 2 门禁 G2。

## 核心原则

> **文档变更 = git commit 单元。禁止全文件重写。**

## 5 个反模式

### 反模式 1：全重写
```
旧: 100 行，3 个章节
新: 200 行，5 个章节（删了旧的）
```
问题：diff 看不出"加了什么"，reviewer 无法审。

正确做法：3 个 commit 增量：
```
commit 1: docs(api): add new section "error handling"
commit 2: docs(api): expand "request format" with new fields
commit 3: docs(api): deprecate old "legacy section"
```

### 反模式 2：大杂烩 commit
```
1 commit 改了：
  - docs/l1/main.md
  - docs/l3/withdraw-spec.md
  - docs/l3/deposit-spec.md
  - README.md
```
问题：1 个 commit 含多个独立变更，git bisect 困难。

正确做法：4 个 commit，每个文档一个。

### 反模式 3：AI 续接时全重写
典型场景：AI 重启会话后"重读文档"，发现"老旧"，于是全重写。

问题：失去人类之前的修改意图 + 失去 review 历史。

正确做法：AI 续接时用 `git log -p docs/` 看历史，理解后**追加**而不是**覆盖**。

### 反模式 4：mtime 造假
```
touch docs/l3/withdraw-spec.md
git add .
git commit -m "fake update"
```
问题：绕过 mtime 校验，但不更新内容。

正确做法：v0.2 加 baseline 哈希（v0.1 不抗）。

### 反模式 5：删除 + 重新创建
```
git rm docs/l3/withdraw-spec.md
git add docs/l3/withdraw-v2.md
git commit -m "rename"
```
问题：丢失 git blame 历史。

正确做法：`git mv`，或保留旧文件 + 创建新文件 + 标记 deprecated。

## G2 门禁规则

| 触发 | 行为 | 理由 |
|---|---|---|
| 1-2 文件 + >200 行变更 | **FAIL** (block commit) | 几乎肯定是全重写 |
| 1-2 文件 + >100 行变更 | WARN | 接近阈值，需 review |
| 3+ 文件 + >500 行变更 | WARN | 大型 commit，需拆 |

## 实战：分拆大型 commit

假设你要重写一个 500 行的 spec 文档。**错误**做法是 1 个 500 行 commit。**正确**做法：

```bash
# 步骤 1：新建 v2 文档（空骨架）
git add docs/l3/withdraw-spec-v2.md
git commit -m "docs(spec): scaffold withdraw v2 skeleton (WIP)"

# 步骤 2：逐节迁移
git add docs/l3/withdraw-spec-v2.md
git commit -m "docs(spec): migrate 'purpose' section from v1"
git add docs/l3/withdraw-spec-v2.md
git commit -m "docs(spec): migrate 'data contract' section"
git add docs/l3/withdraw-spec-v2.md
git commit -m "docs(spec): migrate 'test cases' section"

# 步骤 3：deprecate 旧文档
git add .doc-gov/index.json
git commit -m "docs(spec): deprecate withdraw-spec v1"

# 步骤 4：归档
git mv docs/l3/withdraw-spec.md docs/archive/
git commit -m "docs(spec): archive withdraw-spec v1"
```

每个 commit 都有清晰的目的，reviewer 可逐个审。

## pre-commit 集成

`.git/hooks/pre-commit` 装好后，每次 commit 自动跑：
- G1 SSoT（1ms）
- G2 原子化（10ms）
- G3 同步（100ms）
- G4 生命周期（50ms）

总开销 < 200ms，可接受。

## 故障绕过

紧急情况可用 `--no-verify`，但 v0.1 不留审计日志——v0.2 加。
