use std::path::Path;

use anyhow::Result;
use colored::*;

use crate::index::DocIndex;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GroupBy {
    Type,
    Level,
    None,
}

impl GroupBy {
    pub fn parse(s: &str) -> Self {
        match s {
            "type" => Self::Type,
            "level" => Self::Level,
            _ => Self::None,
        }
    }
}

/// doc-gov status：状态机可视化
pub fn run(project_root: &Path, group_by: GroupBy, format: &str) -> Result<()> {
    let idx = DocIndex::load(project_root)?;

    if idx.docs.is_empty() {
        println!("{}", "尚未登记任何文档".yellow());
        println!("  使用 `doc-gov new <id> --type <type> --level <level>` 新建");
        return Ok(());
    }

    match format {
        "json" => {
            println!("{}", serde_json::to_string_pretty(&idx)?);
        }
        "md" => {
            print_markdown(&idx);
        }
        _ => {
            print_table(&idx, group_by);
        }
    }

    Ok(())
}

fn print_table(idx: &DocIndex, group_by: GroupBy) {
    println!("{}", "文档状态机".cyan().bold());
    println!();
    println!("{:<24} {:<8} {:<6} {:<10} {:<12} {}",
             "id".bold(), "type".bold(), "level".bold(),
             "state".bold(), "lifespan".bold(), "canonical".bold());
    println!("{}", "-".repeat(96).dimmed());

    match group_by {
        GroupBy::None => {
            for entry in &idx.docs {
                print_row(entry);
            }
        }
        GroupBy::Type => {
            let mut by_type: std::collections::BTreeMap<String, Vec<_>> = Default::default();
            for e in &idx.docs {
                by_type.entry(e.doc_type.clone()).or_default().push(e);
            }
            for (t, entries) in by_type {
                println!("\n{}", format!("[{}] ({} 个)", t, entries.len()).yellow().bold());
                for e in entries {
                    print_row(e);
                }
            }
        }
        GroupBy::Level => {
            let mut by_level: std::collections::BTreeMap<String, Vec<_>> = Default::default();
            for e in &idx.docs {
                by_level.entry(e.level.clone()).or_default().push(e);
            }
            for (l, entries) in by_level {
                println!("\n{}", format!("[{}] ({} 个)", l, entries.len()).magenta().bold());
                for e in entries {
                    print_row(e);
                }
            }
        }
    }

    println!();
    print_summary(idx);
}

fn print_row(entry: &crate::index::DocEntry) {
    let state_colored = match entry.state.as_str() {
        "active" => entry.state.green(),
        "draft" => entry.state.blue(),
        "frozen" => entry.state.cyan(),
        "deprecated" => entry.state.yellow(),
        "archived" => entry.state.dimmed(),
        _ => entry.state.normal(),
    };
    println!("{:<24} {:<8} {:<6} {:<10} {:<12} {}",
             entry.id,
             entry.doc_type,
             entry.level,
             state_colored,
             entry.natural_lifespan,
             entry.canonical);
}

fn print_summary(idx: &DocIndex) {
    let total = idx.docs.len();
    let mut by_state: std::collections::BTreeMap<String, usize> = Default::default();
    for e in &idx.docs {
        *by_state.entry(e.state.clone()).or_default() += 1;
    }
    let summary: Vec<String> = by_state.iter()
        .map(|(s, n)| format!("{}={}", s, n))
        .collect();
    println!("总计: {} 个文档 ({})",
             total.to_string().bold(),
             summary.join(", ").dimmed());
}

fn print_markdown(idx: &DocIndex) {
    println!("# 文档状态机");
    println!();
    println!("| id | type | level | state | lifespan | canonical |");
    println!("|---|---|---|---|---|---|");
    for e in &idx.docs {
        println!("| {} | {} | {} | {} | {} | `{}` |",
                 e.id, e.doc_type, e.level, e.state, e.natural_lifespan, e.canonical);
    }
    println!();
    println!("**总计**: {} 个文档", idx.docs.len());
}
