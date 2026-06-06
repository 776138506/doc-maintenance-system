//! A2: canonical 路径
//! 规则: canonical 字段路径 = `docs/{level_lower}/{module}/{id}.md` 形式 (v0.1.1 约定)
//! 旧形式 `docs/{level}/{id}.md` 仅当 level 与 canonical 中 level 一致时通过

use std::path::Path;

use crate::index::DocIndex;

use super::{Check, CheckCategory, CheckResult, Severity, Violation};
use crate::config::Config;

pub struct CanonicalCheck;

impl Check for CanonicalCheck {
    fn id(&self) -> &'static str { "A2_canonical" }
    fn name(&self) -> &'static str { "canonical 路径规范" }
    fn category(&self) -> CheckCategory { CheckCategory::Structure }

    fn run(&self, _project_root: &Path, index: &DocIndex, _config: &Config) -> anyhow::Result<CheckResult> {
        let mut violations = vec![];

        for entry in &index.docs {
            // 1. canonical 必须以 docs/ 开头
            if !entry.canonical.starts_with("docs/") {
                violations.push(Violation {
                    check_id: "A2_canonical".to_string(),
                    doc_id: Some(entry.id.clone()),
                    file: None,
                    message: format!("canonical='{}' 应以 'docs/' 开头", entry.canonical),
                    severity: Severity::Error,
                    auto_fixable: false,
                });
                continue;
            }

            // 2. canonical 必须含正确的 level 段
            let expected_level_prefix = format!("docs/{}/", entry.level.to_lowercase());
            if !entry.canonical.starts_with(&expected_level_prefix) {
                violations.push(Violation {
                    check_id: "A2_canonical".to_string(),
                    doc_id: Some(entry.id.clone()),
                    file: None,
                    message: format!(
                        "canonical='{}' level 段应为 '{}' (entry.level='{}')",
                        entry.canonical, expected_level_prefix, entry.level
                    ),
                    severity: Severity::Error,
                    auto_fixable: true,
                });
            }

            // 3. canonical 结尾必须是 .md
            if !entry.canonical.ends_with(".md") {
                violations.push(Violation {
                    check_id: "A2_canonical".to_string(),
                    doc_id: Some(entry.id.clone()),
                    file: None,
                    message: format!("canonical='{}' 必须以 .md 结尾", entry.canonical),
                    severity: Severity::Warning,
                    auto_fixable: true,
                });
            }
        }

        Ok(CheckResult { violations })
    }
}
