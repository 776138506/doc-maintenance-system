//! doc-gov events — 维护事件流 (append-only jsonl)
//!
//! 8 事件类型分 4 类:
//!   doc 事件: doc_created / doc_bound / doc_updated / doc_state_changed
//!   gate 事件: gate_run / gate_passed / gate_violation
//!   system 事件: init / hook_installed

use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

use anyhow::{Context, Result};
use chrono::{DateTime, Local, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "event")]
pub enum Event {
    #[serde(rename = "doc_created")]
    DocCreated {
        ts: DateTime<Utc>,
        doc_id: String,
        doc_type: String,
        level: String,
        actor: String,
    },
    #[serde(rename = "doc_bound")]
    DocBound {
        ts: DateTime<Utc>,
        doc_id: String,
        glob: String,
        actor: String,
    },
    #[serde(rename = "doc_updated")]
    DocUpdated {
        ts: DateTime<Utc>,
        doc_id: String,
        actor: String,
    },
    #[serde(rename = "doc_state_changed")]
    DocStateChanged {
        ts: DateTime<Utc>,
        doc_id: String,
        from: String,
        to: String,
        reason: Option<String>,
        actor: String,
    },
    #[serde(rename = "gate_run")]
    GateRun {
        ts: DateTime<Utc>,
        gates: Vec<String>,
        result: String,  // "pass" / "warn" / "fail"
        actor: String,
    },
    #[serde(rename = "gate_passed")]
    GatePassed {
        ts: DateTime<Utc>,
        gates: Vec<String>,
        actor: String,
    },
    #[serde(rename = "gate_violation")]
    GateViolation {
        ts: DateTime<Utc>,
        gate: String,
        doc_id: Option<String>,
        msg: String,
        actor: String,
    },
    #[serde(rename = "init")]
    Init {
        ts: DateTime<Utc>,
        actor: String,
    },
    #[serde(rename = "hook_installed")]
    HookInstalled {
        ts: DateTime<Utc>,
        path: String,
        actor: String,
    },
}

impl Event {
    pub fn ts(&self) -> DateTime<Utc> {
        match self {
            Self::DocCreated { ts, .. }
            | Self::DocBound { ts, .. }
            | Self::DocUpdated { ts, .. }
            | Self::DocStateChanged { ts, .. }
            | Self::GateRun { ts, .. }
            | Self::GatePassed { ts, .. }
            | Self::GateViolation { ts, .. }
            | Self::Init { ts, .. }
            | Self::HookInstalled { ts, .. } => *ts,
        }
    }

    pub fn event_type(&self) -> &'static str {
        match self {
            Self::DocCreated { .. } => "doc_created",
            Self::DocBound { .. } => "doc_bound",
            Self::DocUpdated { .. } => "doc_updated",
            Self::DocStateChanged { .. } => "doc_state_changed",
            Self::GateRun { .. } => "gate_run",
            Self::GatePassed { .. } => "gate_passed",
            Self::GateViolation { .. } => "gate_violation",
            Self::Init { .. } => "init",
            Self::HookInstalled { .. } => "hook_installed",
        }
    }
}

pub fn events_path(project_root: &Path) -> std::path::PathBuf {
    project_root.join(".doc-gov").join("events.jsonl")
}

/// 追加一个事件到 events.jsonl（append-only）
pub fn append(project_root: &Path, event: &Event) -> Result<()> {
    let path = events_path(project_root);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .with_context(|| format!("failed to open {}", path.display()))?;
    let line = serde_json::to_string(event)
        .with_context(|| "failed to serialize event")?;
    writeln!(f, "{line}")?;
    Ok(())
}

/// 读取所有事件
pub fn read_all(project_root: &Path) -> Result<Vec<Event>> {
    let path = events_path(project_root);
    if !path.exists() { return Ok(vec![]); }

    let f = File::open(&path)
        .with_context(|| format!("failed to open {}", path.display()))?;
    let reader = BufReader::new(f);
    let mut events = vec![];
    for (i, line) in reader.lines().enumerate() {
        let line = line.with_context(|| format!("failed to read line {}", i + 1))?;
        if line.trim().is_empty() { continue; }
        let event: Event = serde_json::from_str(&line)
            .with_context(|| format!("failed to parse event at line {}", i + 1))?;
        events.push(event);
    }
    Ok(events)
}

/// 过滤事件
pub fn filter(
    events: Vec<Event>,
    doc_id: Option<&str>,
    event_type: Option<&str>,
    since: Option<&str>,
) -> Vec<Event> {
    events.into_iter().filter(|e| {
        if let Some(d) = doc_id {
            let e_doc_id = match e {
                Event::DocCreated { doc_id, .. }
                | Event::DocBound { doc_id, .. }
                | Event::DocUpdated { doc_id, .. }
                | Event::DocStateChanged { doc_id, .. }
                | Event::GateViolation { doc_id: Some(doc_id), .. } => Some(doc_id.as_str()),
                _ => None,
            };
            if e_doc_id != Some(d) { return false; }
        }
        if let Some(t) = event_type {
            if e.event_type() != t { return false; }
        }
        if let Some(s) = since {
            // 简单解析: "7d" / "24h" / "1w" → 减对应时间
            if let Some(secs) = parse_duration_secs(s) {
                let since_ts = Utc::now() - chrono::Duration::seconds(secs);
                if e.ts() < since_ts { return false; }
            }
        }
        true
    }).collect()
}

fn parse_duration_secs(s: &str) -> Option<i64> {
    let s = s.trim();
    if let Some(num) = s.strip_suffix('d') {
        num.parse::<i64>().ok().map(|n| n * 86400)
    } else if let Some(num) = s.strip_suffix('h') {
        num.parse::<i64>().ok().map(|n| n * 3600)
    } else if let Some(num) = s.strip_suffix('w') {
        num.parse::<i64>().ok().map(|n| n * 7 * 86400)
    } else {
        None
    }
}

/// 格式化事件为人类可读行
pub fn format_event_human(e: &Event) -> String {
    let ts_local: DateTime<Local> = e.ts().with_timezone(&Local);
    let ts_str = ts_local.format("%Y-%m-%d %H:%M:%S");
    match e {
        Event::DocCreated { doc_id, doc_type, level, actor, .. } => {
            format!("[{}] doc_created: {} (type={}, level={}, actor={})",
                    ts_str, doc_id, doc_type, level, actor)
        }
        Event::DocBound { doc_id, glob, actor, .. } => {
            format!("[{}] doc_bound: {} ← {} (actor={})",
                    ts_str, doc_id, glob, actor)
        }
        Event::DocUpdated { doc_id, actor, .. } => {
            format!("[{}] doc_updated: {} (actor={})", ts_str, doc_id, actor)
        }
        Event::DocStateChanged { doc_id, from, to, reason, actor, .. } => {
            let reason_str = reason.as_deref().map(|r| format!(" reason={r}")).unwrap_or_default();
            format!("[{}] doc_state_changed: {} {} → {} (actor={}){}",
                    ts_str, doc_id, from, to, actor, reason_str)
        }
        Event::GateRun { gates, result, actor, .. } => {
            format!("[{}] gate_run: [{}] result={} (actor={})",
                    ts_str, gates.join(","), result, actor)
        }
        Event::GatePassed { gates, actor, .. } => {
            format!("[{}] gate_passed: [{}] (actor={})",
                    ts_str, gates.join(","), actor)
        }
        Event::GateViolation { gate, doc_id, msg, actor, .. } => {
            let doc_str = doc_id.as_deref().unwrap_or("-");
            format!("[{}] gate_violation: {} doc={} msg=\"{}\" (actor={})",
                    ts_str, gate, doc_str, msg, actor)
        }
        Event::Init { actor, .. } => {
            format!("[{}] init (actor={})", ts_str, actor)
        }
        Event::HookInstalled { path, actor, .. } => {
            format!("[{}] hook_installed: {} (actor={})", ts_str, path, actor)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_event_serialize() {
        let e = Event::Init { ts: Utc::now(), actor: "AI".to_string() };
        let s = serde_json::to_string(&e).unwrap();
        assert!(s.contains("\"event\":\"init\""));
    }

    #[test]
    fn test_filter_by_type() {
        let events = vec![
            Event::Init { ts: Utc::now(), actor: "AI".to_string() },
            Event::DocCreated {
                ts: Utc::now(),
                doc_id: "x".to_string(),
                doc_type: "spec".to_string(),
                level: "L3".to_string(),
                actor: "AI".to_string(),
            },
        ];
        let filtered = filter(events, None, Some("init"), None);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].event_type(), "init");
    }

    #[test]
    fn test_parse_duration() {
        assert_eq!(parse_duration_secs("7d"), Some(7 * 86400));
        assert_eq!(parse_duration_secs("24h"), Some(24 * 3600));
        assert_eq!(parse_duration_secs("1w"), Some(7 * 86400));
        assert_eq!(parse_duration_secs("invalid"), None);
    }
}
