# AI 友好索引 + 维护日志 + 接手包

> 配套 SKILL.md § 13。v0.1.2 新增能力。

## 核心理念

> **人类读 README.md / 入口文档。AI 读机器可读索引 + 事件流。**

v0.1.0 的 `.doc-gov/index.json` 只回答"有哪些文档"。v0.1.2 加 2 个视图：

[1] **modules** — 按模块聚合（AI 接手某模块时直接拿到该模块的所有文档）
[2] **by_code_pattern** — 反向索引（"我改了 src/payment/*，需要更新哪些文档？"）

## index.json schema v2

```json
{
  "version": "2",
  "docs": [
    {
      "id": "L2-spec-payment-withdraw",
      "type": "spec",
      "level": "L2",
      "canonical": "docs/l2/L2-spec-payment-withdraw.md",
      "state": "active",
      "natural_lifespan": "90d",
      "last_commit": "2026-06-06",
      "related_code": ["src/payment/**/*.py"]
    }
  ],
  "modules": {
    "payment": {
      "name": "payment",
      "docs": ["L1-arch-payment-overview", "L2-spec-payment-withdraw"],
      "code_globs": ["src/payment/**/*.py"]
    }
  },
  "by_code_pattern": {
    "src/payment/**/*.py": ["L2-spec-payment-withdraw"]
  }
}
```

### modules 提取算法

从 id 提取 module 段：`L{N}-{type-prefix}-{module}-{feature}`

| id | module |
|---|---|
| `L2-spec-payment-withdraw` | payment |
| `L1-arch-overview` | overview (feature 当 module) |
| `L3-api-auth-login` | auth |
| `L1-dec-adr-cache` | adr |
| `withdraw-spec` (旧格式) | `withdraw-spec` (整体) |

### v1 → v2 兼容

- 旧 v1 schema 自动 load
- rebuild_views() 自动从 docs 重建 modules + by_code_pattern
- 仅 `upsert()` 触发写回，pure load 不写（避免无谓 IO）

## 维护日志 events.jsonl

### 9 事件类型

| 类别 | 事件 | 字段 |
|---|---|---|
| doc | doc_created | ts / doc_id / doc_type / level / actor |
| doc | doc_bound | ts / doc_id / glob / actor |
| doc | doc_updated | ts / doc_id / actor |
| doc | doc_state_changed | ts / doc_id / from / to / reason / actor |
| gate | gate_run | ts / gates / result / actor |
| gate | gate_passed | ts / gates / actor |
| gate | gate_violation | ts / gate / doc_id / msg / actor |
| system | init | ts / actor |
| system | hook_installed | ts / path / actor |

v0.1.2 集成 5 类（v0.2 加剩余 4 类）。

### 文件格式

每行一个 JSON object（JSONL）：

```
{"event":"init","ts":"2026-06-06T09:13:19.163Z","actor":"AI"}
{"event":"doc_created","ts":"2026-06-06T09:13:19.230Z","doc_id":"L2-spec-...","doc_type":"spec","level":"L2","actor":"AI"}
{"event":"doc_bound","ts":"2026-06-06T09:13:19.291Z","doc_id":"L2-spec-...","glob":"src/payment/**","actor":"AI"}
```

**append-only** —— 不重写历史。

### log 命令

```bash
doc-gov log                          # 最近 20 条
doc-gov log --doc <id>               # 某文档所有事件
doc-gov log --type doc_bound         # 只看某类型
doc-gov log --since 7d               # 7 天内
doc-gov log --format json            # jsonl 格式 (AI 友好)
doc-gov log --format json-pretty     # 缩进 JSON
doc-gov log --limit 50              # 限制条数
```

## AI 接手包 context

### 命令

```bash
doc-gov context                      # 列所有 modules
doc-gov context <module>             # 某 module 详情
doc-gov context <module> --format json
```

### 6 节输出

[1] **核心文档** — id + type + state + canonical + related_code
[2] **关联代码** — code_globs + 反向索引
[3] **状态统计** — active/draft/deprecated 计数
[4] **⚠ 过期提醒** — active + last_commit 超期
[5] **最近活动** — events 过滤本 module，5 条
[6] **AI 任务建议** — 按状态动态（过期时建议更新，否则建议跑 check）

### 实战：5 分钟接手 payment 模块

```bash
$ doc-gov context payment

AI 接手包 (context)

# 模块: payment

## 核心文档 (3 个)
  - L1-arch-payment-overview [business-arch] [active]
  - L2-spec-payment-withdraw [spec] [active]
  - L3-api-payment-charge [api] [draft]

## 关联代码
  - src/payment/**/*.py → 3 个文档

## 状态统计
  - active: 2
  - draft: 1

## ⚠ 过期提醒
  - L1-arch-payment-overview (last_commit=2025-11-18, age=200d > 180d)

## 最近活动 (3 条)
  [2026-06-06 17:13] doc_bound: L2-spec-payment-withdraw ← src/payment/**
  [2026-06-06 17:13] doc_created: L2-spec-payment-withdraw
  [2026-06-06 17:13] init

## AI 任务建议
  1. 读 L1-arch-payment-overview 了解本模块
  2. 扫 src/payment/**/*.py 看代码
  3. 更新过期文档: L1-arch-payment-overview
  4. 跑 doc-gov check 看门禁状态
```

AI 拿到这输出 = 5 分钟知道：
- 模块有哪些文档
- 哪些已过期需更新
- 最近有什么变更
- 下一步该做什么

## 实战工作流

### 接管新项目

```bash
git clone <repo>
cd <repo>
doc-gov init            # 已存在会拦截，先 rename 旧 .doc-gov
doc-gov context         # 看所有 modules
doc-gov context auth    # 看 auth 模块
doc-gov log             # 看最近活动
```

### 日常开发

```bash
doc-gov new L2-spec-myfeat --type spec --level L2
doc-gov bind L2-spec-myfeat "src/myfeat/**/*.py"
doc-gov log --doc L2-spec-myfeat   # 验证事件流
```

### 文档大改

```bash
doc-gov context <module>            # 接手包
# ... 改文档 ...
git add . && git commit
doc-gov log --since 1d              # 验证事件
```

## 性能考虑

- `events.jsonl` 永远 append：性能 O(1) 写
- 读取 O(n) 但 n 通常 < 1000（每事件约 200 字节 → 200KB 上限够用 1 年）
- 大型项目（>10K 事件）考虑按月切分 `events-2026-06.jsonl`（v0.2 实现）

## 隐私

- `actor` 字段默认 `"AI"`（占位符）
- 真实用户名/邮箱不应写入 events.jsonl
- 路径用相对路径（`docs/l2/...`），不用绝对路径
