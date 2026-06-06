use std::path::Path;

use anyhow::Result;
use colored::*;

use crate::events;
use crate::index::DocIndex;

/// doc-gov context <module> — AI 接手包
/// 输出指定模块的: 文档列表 + 状态 + 过期提醒 + 最近事件 + AI 建议
pub fn run(project_root: &Path, module: Option<&str>, format: &str) -> Result<()> {
    let idx = DocIndex::load(project_root)?;
    let all_events = events::read_all(project_root)?;

    // 收集所有 modules
    let modules: Vec<String> = if let Some(m) = module {
        if !idx.modules.contains_key(m) {
            anyhow::bail!("模块 '{m}' 不存在\n  可选: {}", idx.modules.keys().cloned().collect::<Vec<_>>().join(", "));
        }
        vec![m.to_string()]
    } else if !idx.modules.is_empty() {
        idx.modules.keys().cloned().collect()
    } else {
        println!("{}", "ℹ 项目无 module 登记".yellow());
        println!("  hint: 用规范 id 命名 (L{{N}}-{{type}}-{{module}}-{{feature}}) 让 modules 自动聚合");
        return Ok(());
    };

    match format {
        "json" => print_modules_json(&idx, &all_events, &modules)?,
        _ => print_modules_text(&idx, &all_events, &modules),
    }

    Ok(())
}

fn print_modules_text(idx: &DocIndex, all_events: &[events::Event], modules: &[String]) {
    println!("{}", "AI 接手包 (context)".cyan().bold());
    println!();

    for module_name in modules {
        let module = match idx.modules.get(module_name) {
            Some(m) => m,
            None => continue,
        };

        println!("{}", format!("# 模块: {module_name}").cyan());
        println!();

        // 1. 核心文档
        println!("## 核心文档 ({} 个)", module.docs.len());
        for doc_id in &module.docs {
            if let Some(entry) = idx.find(doc_id) {
                let state_label = match entry.state.as_str() {
                    "active" => entry.state.green(),
                    "deprecated" => entry.state.yellow(),
                    "draft" => entry.state.blue(),
                    _ => entry.state.normal(),
                };
                let related = if entry.related_code.is_empty() {
                    String::new()
                } else {
                    format!(" (related: {})", entry.related_code.join(", "))
                };
                println!("  - {} [{}] [{}] → {}{}",
                         doc_id.cyan(), entry.doc_type, state_label, entry.canonical, related.dimmed());
            }
        }
        println!();

        // 2. 关联代码
        if !module.code_globs.is_empty() {
            println!("## 关联代码");
            for glob in &module.code_globs {
                let related_docs = idx.by_code_pattern.get(glob).cloned().unwrap_or_default();
                println!("  - {} → {} 个文档", glob, related_docs.len());
            }
            println!();
        }

        // 3. 状态统计
        let mut by_state: std::collections::BTreeMap<String, usize> = Default::default();
        for doc_id in &module.docs {
            if let Some(e) = idx.find(doc_id) {
                *by_state.entry(e.state.clone()).or_default() += 1;
            }
        }
        println!("## 状态统计");
        for (s, n) in &by_state {
            let colored = match s.as_str() {
                "active" => s.green(),
                "deprecated" => s.yellow(),
                "draft" => s.blue(),
                _ => s.normal(),
            };
            println!("  - {}: {}", colored, n);
        }
        println!();

        // 4. 过期提醒
        let expired: Vec<_> = module.docs.iter()
            .filter_map(|id| idx.find(id))
            .filter(|e| e.state == "active" && is_expired(e))
            .collect();
        if !expired.is_empty() {
            println!("{}", "## ⚠ 过期提醒".yellow().bold());
            for e in &expired {
                println!("  - {} (last_commit={}, lifespan={}, type={})",
                         e.id.red(), e.last_commit, e.natural_lifespan, e.doc_type);
            }
            println!();
        }

        // 5. 最近活动 (events 过滤本 module)
        let module_events: Vec<_> = all_events.iter()
            .filter(|e| {
                let doc_id = match e {
                    events::Event::DocCreated { doc_id, .. }
                    | events::Event::DocBound { doc_id, .. }
                    | events::Event::DocUpdated { doc_id, .. }
                    | events::Event::DocStateChanged { doc_id, .. }
                    | events::Event::GateViolation { doc_id: Some(doc_id), .. } => Some(doc_id.as_str()),
                    _ => None,
                };
                match doc_id {
                    Some(d) => module.docs.iter().any(|md| md == d),
                    None => false,
                }
            })
            .rev()
            .take(5)
            .collect();
        if !module_events.is_empty() {
            println!("## 最近活动 ({} 条)", module_events.len());
            for e in &module_events {
                println!("  {}", events::format_event_human(e));
            }
            println!();
        }

        // 6. AI 建议
        println!("{}", "## AI 任务建议".dimmed());
        if let Some(first) = module.docs.first() {
            println!("  1. 读 {} 了解本模块", first.cyan());
        }
        for glob in &module.code_globs {
            println!("  2. 扫 {} 看代码", glob);
        }
        if !expired.is_empty() {
            println!("  3. 更新过期文档: {}", expired.iter().map(|e| e.id.as_str()).collect::<Vec<_>>().join(", "));
        } else {
            println!("  3. 跑 doc-gov check 看门禁状态");
        }
        println!("  4. 跑 doc-gov lint 看一致性");
        println!();
        println!("{}", "─".repeat(60).dimmed());
        println!();
    }
}

fn is_expired(entry: &crate::index::DocEntry) -> bool {
    if entry.natural_lifespan == "permanent" { return false; }
    let days_str = entry.natural_lifespan.trim_end_matches('d');
    let Ok(lifespan) = days_str.parse::<i64>() else { return false; };
    let Ok(last) = chrono::NaiveDate::parse_from_str(&entry.last_commit, "%Y-%m-%d") else { return false; };
    let today = chrono::Local::now().date_naive();
    (today - last).num_days() > lifespan
}

fn print_modules_json(idx: &DocIndex, _all_events: &[events::Event], modules: &[String]) -> Result<()> {
    let json_modules: Vec<_> = modules.iter()
        .filter_map(|name| {
            idx.modules.get(name).map(|m| {
                serde_json::json!({
                    "module": m.name,
                    "docs": m.docs.iter().filter_map(|id| {
                        idx.find(id).map(|e| serde_json::json!({
                            "id": e.id,
                            "type": e.doc_type,
                            "level": e.level,
                            "state": e.state,
                            "canonical": e.canonical,
                            "last_commit": e.last_commit,
                            "related_code": e.related_code,
                        }))
                    }).collect::<Vec<_>>(),
                    "code_globs": m.code_globs,
                })
            })
        })
        .collect();
    println!("{}", serde_json::to_string_pretty(&json_modules)?);
    Ok(())
}
