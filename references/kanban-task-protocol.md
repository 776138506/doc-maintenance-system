# AI 任务包协议（kanban 集成）

> 配套 SKILL.md § 8。本文档展开 vibecoding 场景下 AI 任务包必含字段。

## 为什么需要协议

vibecoding 场景：AI 接任务 → 生成代码 → 标记 done。
**问题**：AI 经常跳过"更新文档"这一步，导致文档与代码脱节。

**解法**：在任务包层面强制 AI 必填文档字段。

## 5 个必填字段

### 1. `related_docs: [...]`
任务关联的文档 ID 列表。

格式：
```
related_docs: [withdraw-spec, withdraw-api, payment-module-spec]
```

**何时填**：任务开始时
**如何填**：AI 根据任务内容推断（"提现功能" → withdraw 相关文档）
**缺失后果**：任务不算开始

### 2. `docs_updated: [...]`
任务完成时**实际更新**的文档路径列表。

格式：
```
docs_updated: [docs/l3/withdraw-spec.md]
```

**何时填**：任务完成时
**如何填**：AI 报告具体改了哪些文档
**缺失后果**：任务不能 mark done

### 3. `docs_skip: [...]`
跳过的文档 + 理由。

格式：
```
docs_skip: [
  { path: "docs/l1/main.md", reason: "本次任务与业务架构无关" }
]
```

**何时填**：当 `related_docs` 非空但 `docs_updated` 为空时必填
**如何填**：每条跳过必填理由
**缺失后果**：必须有人类签字

### 4. `doc_type: <type>`
任务对应的 type 分类。

取值：business-arch / tech-arch / plan / spec / api / decision / retrospective / changelog

**何时填**：任务开始时
**如何填**：AI 推断
**影响**：决定 `doc_lifespan` 推导

### 5. `doc_lifespan: <duration>`
文档自然生命周期。

格式：`30d` / `60d` / `90d` / `180d` / `permanent`
**推导自** `doc_type`。

## 完成判定（AI agent 必跑）

```
IF docs_updated 非空 OR docs_skip 非空:
    IF docs_skip 非空:
        必须有人类签字才能 mark done
    ELSE:
        AI 自主 mark done
ELSE:
    任务未完成 (缺 docs_updated 或 docs_skip)
```

## 人类签字触发条件

[1] `docs_skip` 非空（跳过文档必给理由）
[2] `doc_type == "plan"` 文档被更新（plan 强制规则）
[3] G2 门禁 block 后用 `--no-verify` 绕过（v0.2 强制签字）
[4] 文档被标记 `deprecated` 或 `archived`（生命周期变更）

## 实战案例

### 案例 1：提现功能开发

任务 body：
```
功能: 实现 withdraw 提现接口
related_docs: [withdraw-spec, withdraw-api, payment-module-spec]
doc_type: spec
doc_lifespan: 90d
```

完成时：
```
docs_updated: [docs/l3/withdraw-spec.md, docs/l2/payment/api.md]
```

AI 自动 mark done。

### 案例 2：性能优化（不改文档）

任务 body：
```
功能: 优化 deposit 接口性能
related_docs: [deposit-api]
doc_type: api
doc_lifespan: 60d
```

完成时：
```
docs_updated: [docs/l2/payment/api.md]  # 更新了 NFR 段落
```

或：
```
docs_skip: [
  { path: "docs/l2/payment/api.md", reason: "本次只改 NFR 性能数字，不动 spec" }
]
```

如果 docs_skip，触发人类签字。

### 案例 3：plan 文档更新

任务 body：
```
功能: 续期 Q2 路线图
related_docs: [q2-roadmap]
doc_type: plan
doc_lifespan: 30d
```

完成时：
```
docs_updated: [docs/l1/plan/q2-roadmap.md]
```

**强制人类签字**（plan 类型特殊规则）。

## 与 NDD 集成

如项目同时用 NDD，AI 任务包可同时含 NDD 字段：

```
# NDD 字段
related_features: [F-WITHDRAW, F-DEPOSIT]
related_specs: [L2/payment-spec, L3/withdraw-spec]

# doc-gov 字段
related_docs: [withdraw-spec]
docs_updated: [...]
doc_type: spec
```

NDD 自动生成 doc-gov 字段。
