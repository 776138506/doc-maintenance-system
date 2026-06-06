//! doc-gov fix — 自动修一致性违规
//!
//! 默认 dry-run，--confirm 才真改
//! 可自动修 5 类:
//!   A2 canonical: 修正 level 段 + 加 .md
//!   A4 level-valid: 改成 'L2' (默认 fallback, 警告)
//!   A5 state-valid: 改成 'draft' (默认 fallback)
//!   A6 last-commit: 用文件 mtime 推 (或今天)
//!   A7 file-exists: 从 index.json 删除失踪 entry (需 --confirm)
//!   B10 orphan-file: 补登记到 index.json (新 id = 文件名)

use std::path::Path;

use anyhow::Result;
use colored::*;
use chrono::Local;

use crate::index::{DocEntry, DocIndex};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FixAction {
    /// 不修改
    DryRun,
    /// 实际修改
    Confirm,
}

pub fn run(
    project_root: &Path,
    only_check: Option<&str>,
    action: FixAction,
    format: &str,
) -> Result<()> {
    let mode_label = match action {
        FixAction::DryRun => "[DRY-RUN]",
        FixAction::Confirm => "[CONFIRM]",
    };
    println!("{} {} 自动修复 (一致性违规)", "doc-gov fix".cyan().bold(), mode_label.yellow());
    println!();

    let mut idx = DocIndex::load(project_root)?;
    let mut changes: Vec<String> = vec![];

    // 1. 修 A2 canonical: level 段 + .md 后缀
    if should_run("A2_canonical", only_check) {
        for entry in &mut idx.docs {
            let expected = format!("docs/{}/", entry.level.to_lowercase());
            if !entry.canonical.starts_with(&expected) || !entry.canonical.ends_with(".md") {
                let old = entry.canonical.clone();
                let mut new = entry.canonical.clone();
                if !new.starts_with(&expected) {
                    // 替换错误的 level 段
                    if let Some(slash_idx) = new[5..].find('/') {
                        new = format!("docs/{}/{}", entry.level.to_lowercase(), &new[5 + slash_idx + 1..]);
                    } else {
                        new = format!("docs/{}/{}", entry.level.to_lowercase(), new.trim_start_matches("docs/"));
                    }
                }
                if !new.ends_with(".md") { new.push_str(".md"); }
                changes.push(format!("  [A2] {} canonical: {} → {}", entry.id, old, new));
                entry.canonical = new;
            }
        }
    }

    // 2. 修 A4 level-valid: 改 L2 (fallback)
    if should_run("A4_level_valid", only_check) {
        for entry in &mut idx.docs {
            if !["L0", "L1", "L2", "L3"].contains(&entry.level.as_str()) {
                let old = entry.level.clone();
                entry.level = "L2".to_string();
                changes.push(format!("  [A4] {} level: {} → L2 (fallback)", entry.id, old));
            }
        }
    }

    // 3. 修 A5 state-valid: 改 draft
    if should_run("A5_state_valid", only_check) {
        for entry in &mut idx.docs {
            if !["draft", "active", "frozen", "deprecated", "archived"].contains(&entry.state.as_str()) {
                let old = entry.state.clone();
                entry.state = "draft".to_string();
                changes.push(format!("  [A5] {} state: {} → draft (fallback)", entry.id, old));
            }
        }
    }

    // 4. 修 A6 last-commit: 用今天
    if should_run("A6_last_commit", only_check) {
        let today = Local::now().format("%Y-%m-%d").to_string();
        for entry in &mut idx.docs {
            let needs_fix = entry.last_commit.is_empty()
                || chrono::NaiveDate::parse_from_str(&entry.last_commit, "%Y-%m-%d").is_err();
            if needs_fix {
                let old = entry.last_commit.clone();
                entry.last_commit = today.clone();
                changes.push(format!("  [A6] {} last_commit: '{}' → '{}'", entry.id, old, today));
            }
        }
    }

    // 5. 修 A7 file-exists: 删除失踪 entry (需 --confirm)
    if should_run("A7_file_exists", only_check) {
        let before_count = idx.docs.len();
        idx.docs.retain(|e| project_root.join(&e.canonical).exists());
        let removed = before_count - idx.docs.len();
        if removed > 0 {
            changes.push(format!("  [A7] 删除 {} 个 file-missing entry", removed));
        }
    }

    // 6. 修 B10 orphan-file: 补登记 (新建 entry, id = 文件名)
    if should_run("B10_orphan_file", only_check) {
        use walkdir::WalkDir;
        let known: std::collections::HashSet<String> = idx.docs.iter()
            .map(|e| e.canonical.clone())
            .collect();
        let docs_dir = project_root.join("docs");
        if docs_dir.exists() {
            for entry in WalkDir::new(&docs_dir).into_iter().filter_map(Result::ok) {
                if !entry.file_type().is_file() { continue; }
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) != Some("md") { continue; }
                if path.file_name().and_then(|s| s.to_str()) == Some("README.md") { continue; }
                let rel = path.strip_prefix(project_root)
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_else(|_| path.to_string_lossy().to_string());
                if known.contains(&rel) { continue; }

                // 推断 level (从路径)
                let level = if rel.starts_with("docs/l0/") { "L0" }
                    else if rel.starts_with("docs/l1/") { "L1" }
                    else if rel.starts_with("docs/l2/") { "L2" }
                    else if rel.starts_with("docs/l3/") { "L3" }
                    else { "L2" };

                // 推断 id (从文件名)
                let id = path.file_stem().and_then(|s| s.to_str()).unwrap_or("unknown").to_string();

                let new_entry = DocEntry {
                    id: id.clone(),
                    doc_type: "spec".to_string(),  // 默认 spec
                    level: level.to_string(),
                    canonical: rel.clone(),
                    state: "draft".to_string(),
                    natural_lifespan: "90d".to_string(),
                    last_commit: Local::now().format("%Y-%m-%d").to_string(),
                    related_code: vec![],
                    related_docs: vec![],
                };
                changes.push(format!("  [B10] 补登记: {} (id={id}, level={level})", rel));
                idx.upsert(new_entry);
            }
        }
    }

    // 输出
    println!();
    if changes.is_empty() {
        println!("{}", "✓ 无可自动修复的违规".green().bold());
    } else {
        let prefix = match format {
            "json" => "",  // JSON 模式单独处理
            _ => "",
        };
        for change in &changes {
            println!("{prefix}{}", change.dimmed());
        }
        println!();
        match action {
            FixAction::DryRun => {
                println!("{}", "ℹ DRY-RUN 模式，未实际修改".yellow().bold());
                println!("  实际修改: doc-gov fix --confirm");
            }
            FixAction::Confirm => {
                idx.save(project_root)?;
                println!("{}", format!("✓ 已应用 {} 处修改", changes.len()).green().bold());
            }
        }
    }

    Ok(())
}

fn should_run(check_id: &str, only: Option<&str>) -> bool {
    match only {
        None => true,
        Some(o) => o == check_id,
    }
}
