# doc-gov example: empty-project
# 复制此目录到你的项目，cd 进去跑 `doc-gov init` 即可

## 这是什么

一个**最小可跑**的 doc-gov 使用示例。包含：
- 1 个业务架构文档 (L1/business-arch)
- 1 个功能规范 (L3/spec)
- 1 个文档↔代码绑定示例
- 项目级 .doc-gov/config.toml

## 快速试用

```bash
# 复制此目录
cp -r examples/empty-project /tmp/my-test
cd /tmp/my-test

# 跑 doc-gov init
doc-gov init

# 查看状态
doc-gov status

# 跑门禁
doc-gov check
doc-gov audit

# 装 pre-commit hook
doc-gov install-hook
```

## 包含的文档

| id | type | level | 用途 |
|---|---|---|---|
| main | business-arch | L1 | 项目业务架构 |
| withdraw-spec | spec | L3 | 提现功能规范 |

## 关联代码

`withdraw-spec` 绑定了 `src/payment/withdraw.py`（示例 glob）。

## 期望门禁结果

合规运行下：
- G1 SSoT: PASS（无重复 ID/path）
- G2 原子化: PASS（默认无变更）
- G3 同步: PASS（文档 mtime ≥ code commit）
- G4 生命周期: PASS（新建文档 last_commit=today）
