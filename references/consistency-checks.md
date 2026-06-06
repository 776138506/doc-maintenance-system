# 一致性检查详解

> 配套 SKILL.md § 13 + 4 门禁。10 类一致性检查是 v0.1.1 的核心。

## 一致性 vs 4 门禁

| 类别 | 触发 | 关注 | 失败影响 |
|---|---|---|---|
| 4 门禁 | pre-commit | 文档**行为**（同步/原子化/过期）| block / warn |
| 一致性 | `doc-gov lint` | 文档**结构**（命名/路径/格式/引用）| 警告 + auto-fix hint |

两者互补：
- 4 门禁 = 写时拦截
- 一致性 = 任意时审计

## 10 类检查

### A 类（结构合法性）

#### A1 id 命名规范

规则：`^L[0-3]-(arch|tech|plan|spec|api|dec|retro|log)-[a-z0-9]+(-[a-z0-9]+)*$`

| 段 | 取值 |
|---|---|
| level | L0 / L1 / L2 / L3 |
| type-prefix | 见下表 |
| module | kebab-case |
| feature | kebab-case（可省） |

| type | prefix |
|---|---|
| business-arch | arch |
| tech-arch | tech |
| plan | plan |
| spec | spec |
| api | api |
| decision | dec |
| retrospective | retro |
| changelog | log |

正确示例：
- `L1-arch-payment-overview`
- `L2-spec-payment-withdraw`
- `L3-api-auth-login`
- `L1-dec-adr-0001-cache-strategy`

错误示例：
- `withdraw` （无 level/type prefix）
- `L3-spec` （无 module/feature）
- `L9-spec-x` （L9 非法）

**为什么 strict**？
- id 命名混乱 = 项目结构混乱
- grep/find/IDE 跳转依赖稳定 id
- AI 接手时 id 命名是第一线索

#### A2 canonical 路径

规则：`canonical` 字段必须：
- 以 `docs/{level}/` 开头（level 与 entry.level 一致）
- 以 `.md` 结尾

错误会被自动修（fix）。

#### A3 type 字段合法性

8 内置 type 锁死（v0.1）。拼写错误友好提示：
```
type='specs' 不是 8 内置 type 之一 (你可能想: spec)
```

实现：Levenshtein 距离 ≤ 2 找最相似的 type。

#### A4 level 字段

合法值：`L0` / `L1` / `L2` / `L3`

#### A5 state 字段

5 状态枚举：
- `draft` （新建默认）
- `active` （通过 G1 检查 + 1 个 related_code）
- `frozen` （锁版本）
- `deprecated` （超期）
- `archived` （归档）

#### A6 last_commit 格式

规则：`YYYY-MM-DD`

附加：
- 未来日期 → warning
- 1970 前 → warning（可能数据错）

#### A7 文件存在性

index.json 登记的文档文件必须真实存在。

如果 `git mv` 改了路径，要更新 canonical。

### B 类（引用 / orphan）

#### B8 cross-reference

规则：文档 markdown 内 `[L{0-3}-xxx-id]` 引用必须存在。

**实现细节**：
- 扫所有 canonical 文件
- 正则提取 `\[([a-zA-Z0-9_-]+)\]`
- 排除 markdown 关键词（21 个：WARN/FAIL/TODO/API/JSON 等）
- 排除自身引用
- 仅当 id 形如 `L{0-3}-xxx` 才报告（其他是普通 markdown 文本）

**v0.1.1 已知限制**：v0.1.0 examples/empty-project 的文档 id 是 `main` / `withdraw-spec`（不严格符合新规范），A1 会报错。这是有意设计——**新项目用新规范，老项目按需 fix**。

#### B9 orphan 文档

规则：文档既无 `related_code`，又不被任何其他文档引用 → 孤儿。

例外：
- L1 `business-arch` / `changelog` （顶层 type 允许不被引用）

#### B10 orphan 文件

规则：`docs/{level}/` 下的 .md 文件不在 index.json → 漏登记。

排除：
- `docs/README.md` （项目入口）

## 2 命令

### doc-gov lint

```
doc-gov lint                        # 跑 10 类全部
doc-gov lint --check naming         # 只跑 A1
doc-gov lint --format json          # JSON 输出（AI 友好）
doc-gov lint --format md            # Markdown 表格
doc-gov lint --auto-fix-hint        # 有违规时提示 fix 命令
```

退出码：errors > 0 → exit 1

### doc-gov fix

```
doc-gov fix                         # 默认 dry-run (不真改)
doc-gov fix --confirm               # 实际修改
doc-gov fix --check last-commit     # 只修一类
```

**5 类自动修**：
1. A2 canonical: 修 level 段 + 加 .md
2. A4 level-valid: 改成 L2 (fallback)
3. A5 state-valid: 改成 draft (fallback)
4. A6 last-commit: 用今天日期
5. A7 file-exists: 从 index.json 删除失踪 entry
6. B10 orphan-file: 补登记 (id=文件名, type=spec, level=从路径推断)

**不在自动修范围**（需人工决策）：
- A1 id 命名（改 id 破坏 cross-ref）
- A3 type 完全无效
- B8 cross-ref（需找到正确引用）
- B9 orphan-doc（需决策保留/删除）

## 实战工作流

### 启动新项目
```bash
doc-gov init
doc-gov new L1-arch-myproj-overview --type business-arch --level L1
doc-gov new L2-spec-mymod-myfeature --type spec --level L2
doc-gov lint  # 期望全 PASS
```

### 接管老项目
```bash
cd <old-project>
doc-gov init  # 已有 .doc-gov/ 会失败，先 rename
doc-gov lint  # 看 17 违规
doc-gov fix --confirm  # 修 5 类 auto-fixable
# 人工修剩余 12 类:
#   A1 id 命名: git mv + sed 改所有引用
#   A3 type 错: 手工改
#   B8 cross-ref: 找正确引用
#   B9 orphan: 决策保留/删除
doc-gov lint  # 期望 errors=0
```

### pre-commit 集成

`doc-gov install-hook` 自动装 pre-commit 跑 4 门禁。

要加 lint 进 pre-commit，手动编辑 `.git/hooks/pre-commit`：
```bash
doc-gov lint --auto-fix-hint
# 或只在 main 分支跑:
[ "$BRANCH" = "main" ] && doc-gov lint
```

v0.1.1 不自动集成（v0.2 考虑）。

## 与 4 门禁的关系

| 4 门禁 | 等价 lint 检查 |
|---|---|
| G1 SSoT 一致性 | B8 (cross-ref) + A2 (canonical 唯一) |
| G2 原子化变更 | （无对应，git diff 行为）|
| G3 触发式同步 | （无对应，mtime 行为）|
| G4 生命周期 | A6 (last_commit) + G4 (lifespan) |

实际上 4 门禁 + 10 一致性 = **14 类自动检查**。v0.1.1 = 4 门禁 + 10 一致性全实现。
