use std::path::Path;

use anyhow::Result;
use colored::*;

use crate::lint::{self, CheckCategory, Severity};

/// doc-gov lint — 跑一致性检查
pub fn run(
    project_root: &Path,
    only_check: Option<&str>,
    format: &str,
    auto_fix: bool,
) -> Result<()> {
    println!("{}", "doc-gov lint (一致性检查)".cyan().bold());
    println!();

    // 选 checks
    let checks: Vec<Box<dyn lint::Check>> = if let Some(id) = only_check {
        match lint::check_by_id(id) {
            Some(c) => vec![c],
            None => {
                anyhow::bail!(
                    "未知 check id: '{id}'\n  可选: naming / canonical / type-valid / level-valid / state-valid / last-commit / file-exists / cross-ref / orphan-doc / orphan-file"
                );
            }
        }
    } else {
        lint::all_checks_with_refs()
    };

    // 跑
    let results = lint::run_all(project_root, &checks)?;

    // 聚合
    let mut total_errors = 0;
    let mut total_warnings = 0;
    let mut total_info = 0;
    let mut total_violations = 0;

    for check in &checks {
        let id = check.id();
        let name = check.name();
        let result = results.get(id).cloned().unwrap_or_default();

        total_violations += result.violations.len();
        total_errors += result.error_count();
        total_warnings += result.warning_count();
        total_info += result.info_count();

        // 输出
        match format {
            "json" => print_check_json(check.as_ref(), &result),
            "md" => print_check_md(check.as_ref(), &result),
            _ => print_check_text(check.as_ref(), &result),
        }
    }

    println!();
    println!("{}", "─".repeat(60).dimmed());
    println!(
        "总计: {} 违规 ({} errors, {} warnings, {} info)  来自 {} checks",
        total_violations.to_string().bold(),
        if total_errors > 0 { total_errors.to_string().red().bold() } else { total_errors.to_string().green() },
        if total_warnings > 0 { total_warnings.to_string().yellow() } else { total_warnings.to_string().green() },
        total_info.to_string().dimmed(),
        checks.len()
    );

    if auto_fix && total_violations > 0 {
        println!();
        println!("{}", "ℹ 检测到违规。如需自动修复，跑:".dimmed());
        println!("  doc-gov fix --dry-run        # 预览");
        println!("  doc-gov fix --confirm        # 实际修改");
    }

    // exit code
    if total_errors > 0 {
        std::process::exit(1);
    }

    Ok(())
}

fn print_check_text(check: &dyn lint::Check, result: &lint::CheckResult) {
    if result.violations.is_empty() {
        println!("  {} {:<22} {}", "[OK]".green().bold(), check.id(), check.name());
        return;
    }

    let category_tag = match check.category() {
        CheckCategory::Structure => "[A]".blue(),
        CheckCategory::Reference => "[B]".magenta(),
    };

    let status_label = if result.is_ok() {
        "[WARN]".yellow().bold()
    } else {
        "[FAIL]".red().bold()
    };

    println!("  {} {} {:<22} {} ({} 违规)",
             status_label, category_tag, check.id(), check.name(), result.violations.len());

    for v in &result.violations {
        let where_label = match (&v.doc_id, &v.file) {
            (Some(id), Some(file)) => format!("{id} ({})", file.display()),
            (Some(id), None) => id.clone(),
            (None, Some(file)) => file.display().to_string(),
            (None, None) => "?".to_string(),
        };
        let fix_label = if v.auto_fixable { " [fixable]".cyan() } else { "".normal() };
        println!("      {} {} — {}{}",
                 v.severity.colored(),
                 where_label.dimmed(),
                 v.message,
                 fix_label);
    }
    println!();
}

fn print_check_json(check: &dyn lint::Check, result: &lint::CheckResult) {
    use serde_json::json;
    let violations: Vec<_> = result.violations.iter().map(|v| {
        json!({
            "severity": v.severity.label(),
            "check_id": v.check_id,
            "doc_id": v.doc_id,
            "file": v.file.as_ref().map(|p| p.to_string_lossy().to_string()),
            "message": v.message,
            "auto_fixable": v.auto_fixable,
        })
    }).collect();
    let out = json!({
        "id": check.id(),
        "name": check.name(),
        "category": check.category().label(),
        "is_ok": result.is_ok(),
        "error_count": result.error_count(),
        "warning_count": result.warning_count(),
        "info_count": result.info_count(),
        "violations": violations,
    });
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}

fn print_check_md(check: &dyn lint::Check, result: &lint::CheckResult) {
    println!("## {} — {}", check.id(), check.name());
    println!();
    if result.violations.is_empty() {
        println!("✅ PASS (无违规)");
    } else {
        println!("| severity | doc_id | message | auto-fixable |");
        println!("|---|---|---|---|");
        for v in &result.violations {
            println!("| {} | {} | {} | {} |",
                     v.severity.label(),
                     v.doc_id.as_deref().unwrap_or("-"),
                     v.message,
                     if v.auto_fixable { "✓" } else { "✗" });
        }
    }
    println!();
}
