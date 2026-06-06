use std::path::Path;

use anyhow::Result;
use colored::*;

use crate::events::{self, Event};

/// doc-gov log — 查看维护事件流
pub fn run(
    project_root: &Path,
    doc_id: Option<&str>,
    event_type: Option<&str>,
    since: Option<&str>,
    format: &str,
    limit: usize,
) -> Result<()> {
    let events = events::read_all(project_root)?;
    let filtered = events::filter(events, doc_id, event_type, since);

    if filtered.is_empty() {
        println!("{}", "ℹ 暂无事件".yellow());
        if doc_id.is_some() || event_type.is_some() || since.is_some() {
            println!("  提示: 放宽过滤条件");
        } else {
            println!("  事件文件: .doc-gov/events.jsonl");
            println!("  生成事件: doc-gov init / new / bind / fix 等命令会自动写");
        }
        return Ok(());
    }

    let display: Vec<&Event> = filtered.iter().rev().take(limit).collect::<Vec<_>>().into_iter().collect();

    match format {
        "json" => {
            // JSON Lines 输出
            for e in &display {
                println!("{}", serde_json::to_string(e)?);
            }
        }
        "json-pretty" => {
            println!("[");
            let mut first = true;
            for e in &display {
                if !first { println!(","); }
                first = false;
                print!("  {}", serde_json::to_string_pretty(e)?.replace('\n', "\n  "));
            }
            println!();
            println!("]");
        }
        _ => {
            println!("{}", "doc-gov log (维护事件流)".cyan().bold());
            println!();
            for e in &display {
                println!("  {}", events::format_event_human(e));
            }
            println!();
            println!("{}", format!("显示 {} / {} 事件", display.len(), filtered.len()).dimmed());
        }
    }

    Ok(())
}
