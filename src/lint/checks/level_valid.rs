//! A4: level 字段合法性

use std::path::Path;

use crate::index::DocIndex;

use super::{Check, CheckCategory, CheckResult, Severity, Violation};
use crate::config::Config;

const VALID_LEVELS: &[&str] = &["L0", "L1", "L2", "L3"];

pub struct LevelValidCheck;

impl Check for LevelValidCheck {
    fn id(&self) -> &'static str { "A4_level_valid" }
    fn name(&self) -> &'static str { "level 字段合法性" }
    fn category(&self) -> CheckCategory { CheckCategory::Structure }

    fn run(&self, _project_root: &Path, index: &DocIndex, _config: &Config) -> anyhow::Result<CheckResult> {
        let mut violations = vec![];

        for entry in &index.docs {
            if !VALID_LEVELS.contains(&entry.level.as_str()) {
                violations.push(Violation {
                    check_id: "A4_level_valid".to_string(),
                    doc_id: Some(entry.id.clone()),
                    file: None,
                    message: format!(
                        "level='{}' 不是合法值 (可选: {})",
                        entry.level,
                        VALID_LEVELS.join(", ")
                    ),
                    severity: Severity::Error,
                    auto_fixable: true,
                });
            }
        }

        Ok(CheckResult { violations })
    }
}
