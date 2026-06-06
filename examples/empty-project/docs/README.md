# 项目文档地图

> 这是 doc-gov init 自动生成的入口文档
> 配置: `.doc-gov/config.toml`
> 索引: `.doc-gov/index.json`

## 快速开始

1. `doc-gov new <id> --type <type> --level <level>` 新建文档
2. `doc-gov bind <doc-id> <code-glob>` 关联代码
3. `doc-gov check` 跑门禁
4. `doc-gov status` 看状态

## 内置 type 列表

| type | 用途 | natural_lifespan |
|---|---|---|
| business-arch | 业务架构（产品定位/核心能力/原则/KPI）| 180d |
| tech-arch | 技术架构（模块/数据流/错误链/可观测性）| 180d |
| plan | 路线图/任务/迭代计划 | 30d |
| spec | 规范/规约（功能/数据契约）| 90d |
| api | 接口文档（请求/响应/错误码）| 60d |
| decision | ADR 决策记录 | 永久 |
| retrospective | 复盘/教训/坑点 | 永久 |
| changelog | 变更日志 | 永久 |

## 文档地图

- [业务架构](l1/main.md) — 产品定位/核心能力/业务原则
- [提现功能规范](l3/withdraw-spec.md) — FR/NFR/数据契约/TC 矩阵

## 修订历史

| 日期 | 变更 | 作者 |
|---|---|---|
| 2026-06-06 | 初始化 | doc-gov init |
