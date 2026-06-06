# 文档状态机详解

> 配套 SKILL.md § 4。

## 5 状态定义

### draft（草稿）
- 自由编辑
- 默认新建文档的状态
- 不计入 G4 生命周期检查
- 何时离开：通过 G1 + 至少 1 个 related_code

### active（活跃）
- 正常使用状态
- 计入 G4 生命周期检查
- 必须有 last_commit 字段
- 可被冻结、降级、归档

### frozen（冻结）
- 锁版本
- 禁止直接修改
- 必须走变更流程（解冻 → 修改 → 重新冻结）
- 适用：稳定的核心规范、不再演进的设计决策

### deprecated（已弃用）
- 仍可见但标记"过期"
- 禁止引用到新文档
- 可被 re-activated（再次 commit 激活）
- 适用：超期未更新的文档

### archived（已归档）
- 不在主文档地图
- 物理移出 docs/ 目录
- 保留历史只读访问
- 适用：项目结束的模块

## 迁移图

```
              ┌────────────┐
              │   draft    │
              └─────┬──────┘
                    │ G1 pass + 1 related_code
                    ↓
              ┌────────────┐
              │   active   │ ←────────┐
              └─────┬──────┘          │
                    │                  │ re-activate
   freeze  ────────┤                  │ (commit)
                    ↓                  │
              ┌────────────┐          │
              │   frozen   │          │
              └─────┬──────┘          │
                    │ G4 (超期)        │
                    ↓                  │
              ┌────────────┐          │
              │ deprecated │──────────┘
              └─────┬──────┘
                    │ archive (人工)
                    ↓
              ┌────────────┐
              │  archived  │
              └────────────┘
```

## 显式命令（v0.1 占位）

```
doc-gov freeze <id>      # active → frozen
doc-gov archive <id>     # any → archived
doc-gov activate <id>    # deprecated → active
```

v0.1 命令未实现，状态迁移靠：
- 自动：G4 触发 active → deprecated
- 手动：编辑 index.json 改 state 字段

## 实战案例

### 案例 1：plan 文档 30 天没动
1. day 0：创建 plan 文档，state=draft
2. day 1：通过 G1 + 1 个 related_code，state → active
3. day 30：用户没 commit，G4 报 FAIL（plan 强制签字）
4. 用户决策 A：commit 一行无关内容（hack）→ 续期
5. 用户决策 B：state → deprecated + reason="项目阶段结束"

### 案例 2：spec 文档 90 天没动
1. day 0：active
2. day 90：G4 报 WARN
3. 决策 A：commit 更新 → 续期
4. 决策 B：state → deprecated
5. 决策 C：相关功能已废弃 → state → archived
