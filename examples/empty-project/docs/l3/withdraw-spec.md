# withdraw 功能规范

> 文档类型: spec | 层级: L3 | 状态: active
> 父模块: payment
> 父模块规范: [L2/payment/spec](../L2/payment/spec.md)
> 关联代码: 1 个绑定（src/payment/**/*.py）
> 最后更新: 2026-06-06 | natural_lifespan: 90d

## 1. 功能目的（FR）

允许已登录用户从自己的账户提取资金到绑定的银行卡。

## 2. 非功能需求（NFR）

- 性能: 单次提现 P95 < 5s
- 可靠性: 提现请求幂等（同一 idempotency_key 不重复扣款）
- 可维护性: 模块代码 < 500 行

## 3. 接口

```
def withdraw(user_id: str, amount: Decimal, idempotency_key: str) -> WithdrawResult
```

参数:
- `user_id`: str — 用户 ID
- `amount`: Decimal — 金额（必须 > 0）
- `idempotency_key`: str — 幂等键（UUID v4）

返回:
- `WithdrawResult { tx_id, status, error_code }`

## 4. 数据契约

```yaml
amount: Decimal(min=0.01, max=50000)
idempotency_key: str(min=16, max=64)
currency: str(default="CNY")
```

## 5. 错误码

| 错误码 | 含义 | 触发 |
|---|---|---|
| WD001 | 余额不足 | amount > balance |
| WD002 | 金额非法 | amount <= 0 |
| WD003 | 幂等键重复（已成功）| idempotency_key 命中历史 |
| WD004 | 用户不存在 | user_id 查不到 |
| WD005 | 银行卡未绑定 | user.bank_card 为空 |

## 6. 测试用例矩阵

| TC | 输入 | 期望输出 | 实际输出 |
|----|------|---------|---------|
| TC-001 | amount=100, balance=200 | 成功，tx_id=X | — |
| TC-002 | amount=300, balance=200 | WD001 余额不足 | — |
| TC-003 | amount=0 | WD002 金额非法 | — |
| TC-004 | 重复 idempotency_key | 返回原 tx_id | — |
| TC-005 | user_id 不存在 | WD004 | — |

## 7. 关联文档

- 上游: [L2/payment/spec](../L2/payment/spec.md)（待创建）
- 下游: [L3/deposit-spec](deposit-spec.md)（待创建）

## 8. 修订历史

| 日期 | 变更 | 作者 |
|---|---|---|
| 2026-06-06 | 初始创建（脚手架示例）| doc-gov new withdraw --type spec --level L3 |
