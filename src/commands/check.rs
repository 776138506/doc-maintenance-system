use std::path::Path;

use anyhow::Result;
use colored::*;

use crate::config::Config;
use crate::gates::{g1_ssot, g2_atomic, g3_sync, g4_lifecycle, GateResult};

/// doc-gov check — 跑 G1+G3+G4（G2 由 pre-commit 单独跑）
pub fn run(project_root: &Path, staged_only: bool, fail_on: &str) -> Result<()> {
    let config = Config::load_with_fallback(project_root)
        .map_err(|e| anyhow::anyhow!("加载配置失败: {e}"))?;

    println!("{}", "doc-gov check".cyan().bold());
    println!();

    let mut has_block = false;
    let mut has_warn = false;

    // G1 SSoT
    let g1 = g1_ssot::check(project_root)?;
    print_gate("G1", "SSoT 一致性", &g1);
    if g1.is_block() { has_block = true; }
    if g1.is_warn() { has_warn = true; }

    // G3 触发式同步
    let g3 = g3_sync::check(project_root, staged_only)?;
    print_gate("G3", "触发式同步 (mtime vs commit)", &g3);
    if g3.is_block() { has_block = true; }
    if g3.is_warn() { has_warn = true; }

    // G4 生命周期
    let g4 = g4_lifecycle::check(project_root, config.gates.g4_lifecycle.plan_renewal_strict)?;
    print_gate("G4", "生命周期 (active 超期)", &g4);
    if g4.is_block() { has_block = true; }
    if g4.is_warn() { has_warn = true; }

    println!();
    match fail_on {
        "block" if has_block => {
            println!("{}", "✗ FAIL: 有 block 级违规，请修复后重跑".red().bold());
            std::process::exit(1);
        }
        "warn" if has_block || has_warn => {
            println!("{}", "✗ FAIL: 有违规 (warn 或 block)".red().bold());
            std::process::exit(1);
        }
        "none" => {
            println!("{}", "✓ check 完成 (fail_on=none, 仅展示)".green());
        }
        _ => {
            if has_block {
                println!("{}", "✗ FAIL: 有 block 级违规".red().bold());
                std::process::exit(1);
            }
            println!("{}", "✓ check 通过 (有 warn)".green());
        }
    }

    Ok(())
}

fn print_gate(id: &str, name: &str, result: &GateResult) {
    println!("  {} {:<10} {} {}", "[GATE]".dimmed(), id, name, result.label());
}
