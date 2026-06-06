# doc-maintenance-system v0.1.0

> 文档维护体系 — 5 支柱 + 4 门禁 + 二维分形（L 层级 × T 类型）

[版本] v0.1.0 | [测试] 21/21 PASS | [二进制] 1.4MB

## 1. 5 行简介

- **做什么**：vibecoding 项目的文档治理（散乱、版本不一、AI 不更新、全重写）
- **为什么**：5 支柱 + 4 门禁，让"改文档"和"改代码"同等的工程化纪律
- **和现有区别**：比 NDD 的 docs-stay-current 更完整（5 支柱 vs 1 规范），平级不依赖

## 2. 3 行快速开始

```bash
# 1. 装 binary
cargo install --path <this-dir>

# 2. 在项目里 init + 装 hook
cd <your-project> && doc-gov init && doc-gov install-hook

# 3. 写第一个文档
doc-gov new my-feat --type spec --level L3
```

## 3. 4 行命令速查

| 命令 | 用途 |
|---|---|
| `doc-gov init` | 初始化（生成 `.doc-gov/` + `docs/`） |
| `doc-gov new <id> --type X --level Y` | 新建文档（按 type×level 选模板） |
| `doc-gov bind <doc> <glob>` | 文档↔代码绑定 |
| `doc-gov check / audit` | 跑门禁 |
| `doc-gov status / diff` | 状态/差异可视化 |
| `doc-gov type list` | 列出 8 内置 type |
| `doc-gov install-hook` | 装 pre-commit hook |

## 4. 5 支柱 + 4 门禁（一句话）

| 支柱 | 门禁 |
|---|---|
| P1 文档分形 | G1 SSoT 一致性 (warn) |
| P2 单一真源 | G2 原子化变更 (block) |
| P3 原子化变更 | G3 触发式同步 (block) |
| P4 触发式同步 | G4 生命周期 (warn) |
| P5 生命周期 | — |

## 5. 链接

- [SKILL.md](SKILL.md) — 完整文档（13 章）
- [references/5-pillars.md](references/5-pillars.md) — 5 支柱详解
- [references/atomic-changes-workflow.md](references/atomic-changes-workflow.md) — 反全重写工作流
- [references/kanban-task-protocol.md](references/kanban-task-protocol.md) — AI 任务包协议
- [examples/empty-project/](examples/empty-project/) — 最小脚手架
- [changelog/0.1.0.md](changelog/0.1.0.md) — v0.1 变更日志
- [tests/e2e.rs](tests/e2e.rs) — 21 个 E2E 测试

## 6. 隐私与合规

- 不收集任何用户数据
- 不联网（除 git 命令外）
- 所有路径用占位符（`<owner>` `<user>` `<project>`）
- commit author 用 `<doc-gov Maintainer (AI)>` + `.local` 假邮箱

## 7. 致谢

- 设计灵感：NDD v0.4+ `docs-stay-current` P0 规范
- 核心理念：Simplicity First + Stable Core
- 实现：Rust 1.74+ / clap v4 / serde / toml / walkdir / chrono / colored
