use std::path::Path;
use std::process::Command;

use anyhow::Result;

use super::GateResult;

/// G2 原子化：基于 git diff --shortstat 检查
/// v0.1 简化算法:
///   - 1-2 个文件被改 + add+del > 200 行 → FAIL (疑似全重写)
///   - 1-2 个文件被改 + add+del > 100 行 → WARN
///   - 3+ 文件被改 + add+del > 500 行 → WARN
///   - 其他 PASS
pub fn check(project_root: &Path, staged_only: bool, _threshold: f64) -> Result<GateResult> {
    let output = if staged_only {
        Command::new("git")
            .arg("diff")
            .arg("--cached")
            .arg("--shortstat")
            .current_dir(project_root)
            .output()
    } else {
        Command::new("git")
            .arg("diff")
            .arg("--shortstat")
            .current_dir(project_root)
            .output()
    };

    let output = match output {
        Ok(o) if o.status.success() => o,
        _ => return Ok(GateResult::Pass),  // 无 git 仓库 → 跳过
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    if stdout.trim().is_empty() {
        return Ok(GateResult::Pass);  // 无变更
    }

    // 解析 shortstat: " N files changed, M insertions(+), K deletions(-)"
    // 或 " N file changed, M insertion(+), K deletion(-)"
    let mut files = 0u64;
    let mut adds = 0u64;
    let mut dels = 0u64;

    for part in stdout.split(',') {
        let part = part.trim();
        if part.contains("file") {
            files = part.split_whitespace().next()
                .and_then(|s| s.parse().ok()).unwrap_or(0);
        } else if part.contains("insertion") {
            adds = part.split_whitespace().next()
                .and_then(|s| s.parse().ok()).unwrap_or(0);
        } else if part.contains("deletion") {
            dels = part.split_whitespace().next()
                .and_then(|s| s.parse().ok()).unwrap_or(0);
        }
    }

    let total_changes = adds + dels;

    if files == 0 {
        return Ok(GateResult::Pass);
    }

    // 判定规则
    if files <= 2 && total_changes > 200 {
        Ok(GateResult::Fail(format!(
            "1-2 文件改 + {total_changes} 行变更 (>200) → 疑似全重写 (files={files}, +{adds}, -{dels})"
        )))
    } else if files <= 2 && total_changes > 100 {
        Ok(GateResult::Warn(format!(
            "1-2 文件改 + {total_changes} 行变更 (>100) → 接近全重写 (files={files}, +{adds}, -{dels})"
        )))
    } else if files >= 3 && total_changes > 500 {
        Ok(GateResult::Warn(format!(
            "{files} 文件改 + {total_changes} 行变更 (>500) → 大型 commit (files={files}, +{adds}, -{dels})"
        )))
    } else {
        Ok(GateResult::Pass)
    }
}
