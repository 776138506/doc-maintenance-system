use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use colored::*;

/// doc-gov install-hook — 装 pre-commit hook 到 .git/hooks/pre-commit
/// hook 内容: 调 doc-gov check --staged-only --fail-on block
pub fn run(project_root: &Path) -> Result<()> {
    // 1. 检查 .git/hooks 目录
    let git_dir = project_root.join(".git");
    if !git_dir.exists() {
        anyhow::bail!(
            "{}: 项目不是 git 仓库\n  解决: 先 `git init` 再装 hook",
            "错误".red().bold()
        );
    }
    let hooks_dir = git_dir.join("hooks");
    if !hooks_dir.exists() {
        std::fs::create_dir_all(&hooks_dir)
            .with_context(|| format!("创建 {} 失败", hooks_dir.display()))?;
    }

    // 2. 检查现有 hook
    let hook_path = hooks_dir.join("pre-commit");
    if hook_path.exists() {
        anyhow::bail!(
            "{}: pre-commit hook 已存在 ({})\n  解决: 先手动备份/删除现有 hook，再装",
            "错误".red().bold(),
            hook_path.display()
        );
    }

    // 3. 写 pre-commit 脚本
    let hook_content = r#"#!/usr/bin/env bash
# doc-gov pre-commit hook (auto-installed)
# 调 doc-gov check --staged-only，违规时阻断 commit

set -e

# 找 doc-gov binary（PATH → ~/.local/bin → cargo bin）
if ! command -v doc-gov >/dev/null 2>&1; then
    DOC_GOV_BIN="$HOME/.local/bin/doc-gov"
    if [ -x "$DOC_GOV_BIN" ]; then
        export PATH="$HOME/.local/bin:$PATH"
    fi
fi

if ! command -v doc-gov >/dev/null 2>&1; then
    echo "doc-gov: warning — binary not found in PATH, skipping check"
    echo "  Install: cargo install --path <skill-src>/doc-maintenance-system"
    exit 0
fi

echo "[doc-gov] Running pre-commit gate checks..."
doc-gov check --staged-only --fail-on block

EXIT=$?
if [ $EXIT -ne 0 ]; then
    echo ""
    echo "[doc-gov] ✗ Pre-commit gate failed. Use --no-verify to bypass (NOT recommended)."
    exit $EXIT
fi
echo "[doc-gov] ✓ All gates passed"
exit 0
"#;

    std::fs::write(&hook_path, hook_content)
        .with_context(|| format!("写入 {} 失败", hook_path.display()))?;

    // 4. chmod +x (Unix)
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(&hook_path)?.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&hook_path, perms)?;
    }

    // 5. 验证：git config core.hooksPath（如有 warning 给提示）
    let core_hooks_path = Command::new("git")
        .arg("config")
        .arg("--get")
        .arg("core.hooksPath")
        .current_dir(project_root)
        .output();
    if let Ok(out) = core_hooks_path {
        if out.status.success() && !out.stdout.is_empty() {
            let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
            println!("{}", format!("⚠ 注意: core.hooksPath 已配置为 '{path}'，git 不会用 .git/hooks/").yellow());
            println!("  你可能需要手动将 pre-commit 复制到: {path}/pre-commit");
        }
    }

    // 6. 成功提示
    println!("{}", "✓ pre-commit hook 安装成功".green().bold());
    println!("  Path:  {}", hook_path.display());
    println!("  Hook:  调 doc-gov check --staged-only --fail-on block");
    println!();
    println!("下次 git commit 时自动跑 4 门禁检查：");
    println!("  G1 SSoT 一致性");
    println!("  G2 原子化变更 (全重写检测)");
    println!("  G3 触发式同步 (docs mtime ≥ code commit)");
    println!("  G4 生命周期 (active 文档超期)");
    println!();
    println!("绕过: git commit --no-verify (不推荐)");

    // v0.1.2: 写 hook_installed 事件
    let _ = crate::events::append(project_root, &crate::events::Event::HookInstalled {
        ts: chrono::Utc::now(),
        path: hook_path.to_string_lossy().to_string(),
        actor: "AI".to_string(),
    });

    Ok(())
}
