# 5 扩展点设计

> 配套 SKILL.md § 6。本文档展开 v0.1 实现 3 个 + v0.2+ 押后 2 个。

## 核心原则

> **配置驱动 + Stable Core + 3 层加载链**

3 条不可违反：
[1] 所有可扩展项用 toml 文件描述
[2] 核心 API（5 支柱 / 4 门禁 / 6 命令名）永远不变
[3] 内置 → 项目 → 用户 3 层加载，后者覆盖前者

## 5 扩展点详解

### 扩展点 1：type 列表

**v0.1 实现**：
- 内置 8 type（business-arch/tech-arch/plan/spec/api/decision/retrospective/changelog）
- 通过 `defaults.toml` 配 lifespan / default_level / template
- 项目级 config.toml 可覆盖

**v0.2 押后**：
- `extends` 字段支持继承内置 type
- `doc-gov type add/remove` 命令

**v0.3+ 押后**：
- 自定义 type marketplace（远程 git 仓库）

### 扩展点 2：模板路径

**v0.1 实现**：
- `include_str!` 编译期嵌入 16 模板（cwd 无关）
- 项目级 `template_dirs` 列表，可放项目自定义模板
- 加载顺序：项目级覆盖内置

**v0.2 押后**：
- 远程模板仓库（git URL）
- 模板继承（`extends: "L1/business-arch"`）

**v0.3+ 押后**：
- 模板市场 + 评分系统

### 扩展点 3：代码模式

**v0.1 实现**：
- `code_patterns.toml` 配置
- 4 内置模式：rust / python / typescript / go
- glob 匹配 + 简单 extract 名

**v0.2 押后**：
- tree-sitter AST 提取（精确函数名/类名/接口名）
- LSP 智能绑定（从编辑器实时绑定）

**v0.3+ 押后**：
- 语义绑定（基于函数 docstring 而非名字）

### 扩展点 4：门禁规则

**v0.1 实现**：
- 内置 G1/G2/G3/G4 锁死
- 阈值可配置（diff_threshold / fail_on / plan_renewal_strict）

**v0.2 押后**：
- Rust .so/.dll 动态门禁插件
- 用户级 `~/.config/doc-gov/gates/*.rs`

**v0.3+ 押后**：
- WebAssembly 沙箱门禁（多语言）

### 扩展点 5：CLI 子命令

**v0.1 实现**：
- `doc-gov-<plugin>` 独立 binary 自动发现（PATH 中扫）
- 命名空间隔离

**v0.2 押后**：
- 嵌入式 `doc-gov <plugin>:<cmd>` 命名空间

**v0.3+ 押后**：
- 远程插件市场

## 3 层加载链

```
[1] 内置（skill src/config/defaults.toml）
     ↓ 覆盖
[2] 项目级（<project>/.doc-gov/config.toml）
     ↓ 覆盖
[3] 用户级（~/.config/doc-gov/config.toml）
```

**示例**：
```toml
# 用户级覆盖 plan 类型周期
[types.plan]
natural_lifespan = "60d"  # 内置 30d，覆盖
```

加载逻辑：项目级不存在时用内置；项目级存在时字段级覆盖。

## Stable Core（5 永远不变）

[1] **5 支柱**（P1-P5 名称 + 含义）
[2] **4 门禁**（G1/G2/G3/G4 名称 + 行为）
[3] **6 命令名**（init/new/bind/check/audit/status/diff/type/install-hook）
[4] **5 状态机**（draft/active/frozen/deprecated/archived）
[5] **index.json 必填字段**（id/type/level/canonical/state/last_commit）

**v0.x → v1.0 → v2.0 升级不破坏 Stable Core**。

## 扩展点变化策略

### 向后兼容（minor bump）
- 新增 type（如 `runbook`、`tutorial`）→ 自动被项目识别
- 新增模板 → 自动嵌入
- 新增 code pattern → 自动应用

### 不兼容（major bump）
- 改 Stable Core（5 支柱、4 门禁、6 命令名）→ 必须 major 版本 + migration 脚本
- 改 index.json 必填字段 → 必须 major 版本

## 插件开发指南（v0.2 押后）

```rust
// ~/.config/doc-gov/gates/my_gate.rs
// 编译为 libdoc_gov_gate_my.so / .dll

use doc_gov::Gate;

pub struct MyGate;

impl Gate for MyGate {
    fn id(&self) -> &str { "G5_security" }
    fn check(&self, ctx: &GateContext) -> GateResult { ... }
}
```

构建：
```bash
cargo build --release
cp target/release/libdoc_gov_gate_my.so ~/.config/doc-gov/gates/
```

v0.1 不实现，v0.2 详细 spec 待定。
