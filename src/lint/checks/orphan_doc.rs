//! B9: orphan 文档检测
//! 规则: doc 既无 related_code，又不被任何 other doc 引用 → orphan
//! 排除: business-arch / changelog 顶层文档（默认不被引用）

use std::collections::HashSet;
use std::path::Path;
use std::sync::OnceLock;

use regex::Regex;

use crate::index::DocIndex;

use super::{Check, CheckCategory, CheckResult, Severity, Violation};
use crate::config::Config;

static REF_REGEX: OnceLock<Regex> = OnceLock::new();

fn ref_regex() -> &'static Regex {
    REF_REGEX.get_or_init(|| {
        Regex::new(r"\[([a-zA-Z0-9_-]+)\]").expect("ref regex compile")
    })
}

pub struct OrphanDocCheck;

impl Check for OrphanDocCheck {
    fn id(&self) -> &'static str { "B9_orphan_doc" }
    fn name(&self) -> &'static str { "orphan 文档检测" }
    fn category(&self) -> CheckCategory { CheckCategory::Reference }

    fn run(&self, project_root: &Path, index: &DocIndex, _config: &Config) -> anyhow::Result<CheckResult> {
        let mut violations = vec![];

        // 1. 收集所有被引用的 id
        let mut referenced: HashSet<String> = HashSet::new();
        for entry in &index.docs {
            let path = project_root.join(&entry.canonical);
            if !path.exists() { continue; }
            if let Ok(content) = std::fs::read_to_string(&path) {
                for cap in ref_regex().captures_iter(&content) {
                    let id = cap.get(1).unwrap().as_str().to_string();
                    if id.starts_with('L') {
                        referenced.insert(id);
                    }
                }
            }
        }

        // 2. 找 orphan: 无 related_code 且 不被引用
        // 例外: L1 顶层 type (business-arch / changelog) 不需要被引用
        for entry in &index.docs {
            if !entry.related_code.is_empty() { continue; }
            if referenced.contains(&entry.id) { continue; }

            // 顶层 type 例外
            let is_top_level = entry.level == "L1"
                && (entry.doc_type == "business-arch" || entry.doc_type == "changelog");
            if is_top_level { continue; }

            violations.push(Violation {
                check_id: "B9_orphan_doc".to_string(),
                doc_id: Some(entry.id.clone()),
                file: Some(project_root.join(&entry.canonical)),
                message: format!(
                    "文档孤立: 无 related_code 且不被任何文档引用 (level={}, type={})",
                    entry.level, entry.doc_type
                ),
                severity: Severity::Info,
                auto_fixable: false,  // 删除需人工决策
            });
        }

        Ok(CheckResult { violations })
    }
}
