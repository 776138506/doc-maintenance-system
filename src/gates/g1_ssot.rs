use std::collections::HashSet;
use std::path::Path;

use anyhow::Result;
use colored::*;

use crate::index::DocIndex;

#[derive(Debug, Clone, PartialEq)]
pub enum GateResult {
    Pass,
    Warn(String),
    Fail(String),
}

impl GateResult {
    pub fn is_block(&self) -> bool {
        matches!(self, Self::Fail(_))
    }
    pub fn is_warn(&self) -> bool {
        matches!(self, Self::Warn(_))
    }
    pub fn label(&self) -> String {
        match self {
            Self::Pass => "PASS".green().to_string(),
            Self::Warn(m) => format!("WARN: {m}").yellow().to_string(),
            Self::Fail(m) => format!("FAIL: {m}").red().bold().to_string(),
        }
    }
}

/// G1 SSoT 一致性：index.json 中每条有唯一 canonical path
pub fn check(project_root: &Path) -> Result<GateResult> {
    let idx = DocIndex::load(project_root)?;

    if idx.docs.is_empty() {
        return Ok(GateResult::Pass);  // 空 = PASS
    }

    let mut seen_paths: HashSet<String> = HashSet::new();
    let mut seen_ids: HashSet<String> = HashSet::new();
    let mut dup_paths = vec![];
    let mut dup_ids = vec![];

    for entry in &idx.docs {
        if !seen_ids.insert(entry.id.clone()) {
            dup_ids.push(entry.id.clone());
        }
        if !seen_paths.insert(entry.canonical.clone()) {
            dup_paths.push(entry.canonical.clone());
        }
    }

    if !dup_ids.is_empty() {
        return Ok(GateResult::Fail(format!(
            "重复 ID: {}", dup_ids.join(", ")
        )));
    }
    if !dup_paths.is_empty() {
        return Ok(GateResult::Fail(format!(
            "重复 canonical path: {}", dup_paths.join(", ")
        )));
    }

    Ok(GateResult::Pass)
}
