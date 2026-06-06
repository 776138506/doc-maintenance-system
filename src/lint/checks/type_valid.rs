//! A3: type 字段合法性
//! 规则: type 必须是 8 内置 type 之一（v0.1 锁死，v0.2 加 extends）

use std::path::Path;

use crate::index::DocIndex;

use super::{Check, CheckCategory, CheckResult, Severity, Violation};
use crate::config::Config;

const VALID_TYPES: &[&str] = &[
    "business-arch", "tech-arch", "plan", "spec", "api",
    "decision", "retrospective", "changelog",
];

pub struct TypeValidCheck;

impl Check for TypeValidCheck {
    fn id(&self) -> &'static str { "A3_type_valid" }
    fn name(&self) -> &'static str { "type 字段合法性" }
    fn category(&self) -> CheckCategory { CheckCategory::Structure }

    fn run(&self, _project_root: &Path, index: &DocIndex, _config: &Config) -> anyhow::Result<CheckResult> {
        let mut violations = vec![];

        for entry in &index.docs {
            if !VALID_TYPES.contains(&entry.doc_type.as_str()) {
                let mut similar = VALID_TYPES.iter()
                    .filter(|t| levenshtein(t, &entry.doc_type) <= 2)
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>();
                similar.truncate(3);
                let msg = if !similar.is_empty() {
                    format!(
                        "type='{}' 不是 8 内置 type 之一 (你可能想: {})",
                        entry.doc_type,
                        similar.join(", ")
                    )
                } else {
                    format!(
                        "type='{}' 不是 8 内置 type 之一 (可选: {})",
                        entry.doc_type,
                        VALID_TYPES.join(", ")
                    )
                };
                violations.push(Violation {
                    check_id: "A3_type_valid".to_string(),
                    doc_id: Some(entry.id.clone()),
                    file: None,
                    message: msg,
                    severity: Severity::Error,
                    auto_fixable: false,
                });
            }
        }

        Ok(CheckResult { violations })
    }
}

/// Levenshtein 距离（用于"你是不是写错了"提示）
fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr = vec![0; b.len() + 1];
    for i in 1..=a.len() {
        curr[0] = i;
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            curr[j] = (curr[j - 1] + 1)
                .min(prev[j] + 1)
                .min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
}
