use std::path::Path;
use std::process::Command;

use anyhow::Result;
use chrono::{DateTime, Local, Utc};

use super::GateResult;
use crate::index::DocIndex;

/// G3 触发式同步：docs mtime < code commit time → 文档过期
pub fn check(project_root: &Path, _staged_only: bool) -> Result<GateResult> {
    let idx = DocIndex::load(project_root)?;
    if idx.docs.is_empty() {
        return Ok(GateResult::Pass);
    }

    let mut stale: Vec<String> = vec![];

    for entry in &idx.docs {
        if entry.related_code.is_empty() {
            continue;  // 无关联代码 → 跳过
        }
        for glob in &entry.related_code {
            let output = Command::new("git")
                .arg("log")
                .arg("-1")
                .arg("--format=%ct")
                .arg("--")
                .arg(glob)
                .current_dir(project_root)
                .output();

            let commit_ts = match output {
                Ok(o) if o.status.success() => {
                    let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
                    s.parse::<i64>().unwrap_or(0)
                }
                _ => continue,  // 无 git 或无 commit → 跳过
            };

            if commit_ts == 0 { continue; }

            // 文档 mtime
            let doc_path = project_root.join(&entry.canonical);
            let doc_mtime = match std::fs::metadata(&doc_path) {
                Ok(m) => m.modified().ok().and_then(|t| {
                    let dt: DateTime<Utc> = t.into();
                    Some(dt.timestamp())
                }).unwrap_or(0),
                Err(_) => 0,
            };

            if doc_mtime < commit_ts {
                let commit_dt: DateTime<Local> = DateTime::from_timestamp(commit_ts, 0)
                    .map(|t| t.with_timezone(&Local))
                    .unwrap_or_else(|| Local::now());
                stale.push(format!(
                    "{} (code {} 改于 {})",
                    entry.id,
                    glob,
                    commit_dt.format("%Y-%m-%d")
                ));
            }
        }
    }

    if stale.is_empty() {
        Ok(GateResult::Pass)
    } else {
        Ok(GateResult::Warn(format!(
            "{} 个文档可能过期:\n    {}",
            stale.len(),
            stale.join("\n    ")
        )))
    }
}
