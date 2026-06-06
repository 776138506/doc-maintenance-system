use std::path::Path;

use anyhow::Result;
use chrono::{DateTime, Local, NaiveDate, Utc};

use super::GateResult;
use crate::index::DocIndex;

/// G4 生命周期：active 文档超 natural_lifespan 无 commit → 警告
pub fn check(project_root: &Path, plan_strict: bool) -> Result<GateResult> {
    let idx = DocIndex::load(project_root)?;
    if idx.docs.is_empty() {
        return Ok(GateResult::Pass);
    }

    let today = Local::now().date_naive();
    let mut expired: Vec<String> = vec![];

    for entry in &idx.docs {
        if entry.state != "active" { continue; }

        if entry.natural_lifespan == "permanent" { continue; }

        // 解析 lifespan (30d / 60d / 90d / 180d)
        let days = match parse_lifespan(&entry.natural_lifespan) {
            Some(d) => d,
            None => continue,
        };

        // last_commit 是 YYYY-MM-DD 字符串
        let last_date = match NaiveDate::parse_from_str(&entry.last_commit, "%Y-%m-%d") {
            Ok(d) => d,
            Err(_) => continue,
        };

        let age_days = (today - last_date).num_days();

        if age_days > days {
            let is_plan = entry.doc_type == "plan";
            let msg = format!(
                "{} ({}, 状态={}, last_commit={}, age={}d > lifespan={}d)",
                entry.id,
                entry.doc_type,
                entry.state,
                entry.last_commit,
                age_days,
                days
            );
            if is_plan && plan_strict {
                expired.push(format!("PLAN_STRICT: {msg}"));
            } else {
                expired.push(msg);
            }
        }
    }

    if expired.is_empty() {
        Ok(GateResult::Pass)
    } else {
        let label = if expired.iter().any(|s| s.starts_with("PLAN_STRICT")) {
            "FAIL (plan 过期必签字)"
        } else {
            "WARN"
        };
        Ok(GateResult::Warn(format!(
            "{} {} 个文档过期:\n    {}",
            label,
            expired.len(),
            expired.join("\n    ")
        )))
    }
}

fn parse_lifespan(s: &str) -> Option<i64> {
    if s == "permanent" { return None; }
    let s = s.trim_end_matches('d');
    s.parse::<i64>().ok()
}

// 让 DateTime 类型不被警告
#[allow(dead_code)]
fn _unused() {
    let _: DateTime<Utc> = Utc::now();
    let _: DateTime<Local> = Local::now();
}
