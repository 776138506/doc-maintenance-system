use std::path::Path;

use anyhow::Result;
use colored::*;

use crate::config::Config;
use crate::gates::{g1_ssot, g2_atomic, g3_sync, g4_lifecycle, GateResult};

/// doc-gov audit — 4 门禁全跑 + 输出报告
pub fn run(project_root: &Path, level: &str, format: &str) -> Result<()> {
    let config = Config::load_with_fallback(project_root)
        .map_err(|e| anyhow::anyhow!("加载配置失败: {e}"))?;

    let diff_threshold = config.gates.g2_atomic.diff_threshold;

    // 4 门禁全跑
    let g1 = g1_ssot::check(project_root)?;
    let g2 = g2_atomic::check(project_root, false, diff_threshold)?;
    let g3 = g3_sync::check(project_root, false)?;
    let g4 = g4_lifecycle::check(project_root, config.gates.g4_lifecycle.plan_renewal_strict)?;

    match format {
        "json" => print_json(&g1, &g2, &g3, &g4),
        "md" => print_md(&g1, &g2, &g3, &g4),
        _ => print_text(level, &g1, &g2, &g3, &g4),
    }

    // 退出码
    if g1.is_block() || g2.is_block() || g3.is_block() || g4.is_block() {
        std::process::exit(1);
    }

    Ok(())
}

fn print_text(level: &str, g1: &GateResult, g2: &GateResult, g3: &GateResult, g4: &GateResult) {
    println!("{}", "doc-gov audit 报告".cyan().bold());
    println!();
    println!("  范围: {level}");
    println!();

    println!("  {}  G1 SSoT 一致性       {}", "[G1]".bold(), g1.label());
    println!("  {}  G2 原子化变更        {}", "[G2]".bold(), g2.label());
    println!("  {}  G3 触发式同步        {}", "[G3]".bold(), g3.label());
    println!("  {}  G4 生命周期          {}", "[G4]".bold(), g4.label());

    println!();
    let any_block = g1.is_block() || g2.is_block() || g3.is_block() || g4.is_block();
    if any_block {
        println!("{}", "✗ 审计失败: 有 block 级违规".red().bold());
    } else {
        println!("{}", "✓ 审计通过 (有 warn)".green());
    }
}

fn print_json(g1: &GateResult, g2: &GateResult, g3: &GateResult, g4: &GateResult) {
    let result_to_str = |r: &GateResult| match r {
        GateResult::Pass => "pass",
        GateResult::Warn(_) => "warn",
        GateResult::Fail(_) => "fail",
    };
    let result_to_msg = |r: &GateResult| match r {
        GateResult::Pass => "".to_string(),
        GateResult::Warn(m) | GateResult::Fail(m) => m.clone(),
    };
    let json = format!(
        r#"{{
  "gates": {{
    "g1_ssot":       {{ "status": "{}", "message": "{}" }},
    "g2_atomic":     {{ "status": "{}", "message": "{}" }},
    "g3_sync":       {{ "status": "{}", "message": "{}" }},
    "g4_lifecycle":  {{ "status": "{}", "message": "{}" }}
  }}
}}"#,
        result_to_str(g1), result_to_msg(g1),
        result_to_str(g2), result_to_msg(g2),
        result_to_str(g3), result_to_msg(g3),
        result_to_str(g4), result_to_msg(g4),
    );
    println!("{json}");
}

fn print_md(g1: &GateResult, g2: &GateResult, g3: &GateResult, g4: &GateResult) {
    println!("# doc-gov audit 报告\n");
    println!("| Gate | 状态 | 详情 |");
    println!("|---|---|---|");
    println!("| G1 SSoT | {} | {} |", gate_md_status(g1), gate_md_msg(g1));
    println!("| G2 原子化 | {} | {} |", gate_md_status(g2), gate_md_msg(g2));
    println!("| G3 同步 | {} | {} |", gate_md_status(g3), gate_md_msg(g3));
    println!("| G4 生命周期 | {} | {} |", gate_md_status(g4), gate_md_msg(g4));
}

fn gate_md_status(r: &GateResult) -> &'static str {
    match r {
        GateResult::Pass => "✅ PASS",
        GateResult::Warn(_) => "⚠️ WARN",
        GateResult::Fail(_) => "❌ FAIL",
    }
}
fn gate_md_msg(r: &GateResult) -> String {
    match r {
        GateResult::Pass => "—".to_string(),
        GateResult::Warn(m) | GateResult::Fail(m) => m.replace('\n', "<br>"),
    }
}
