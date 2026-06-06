//! A5: state 字段合法性

use std::path::Path;

use crate::index::DocIndex;

use super::{Check, CheckCategory, CheckResult, Severity, Violation};
use crate::config::Config;

const VALID_STATES: &[&str] = &["draft", "active", "frozen", "deprecated", "archived"];

pub struct StateValidCheck;

impl Check for StateValidCheck {
    fn id(&self) -> &'static str { "A5_state_valid" }
    fn name(&self) -> &'static str { "state 字段合法性" }
    fn category(&self) -> CheckCategory { CheckCategory::Structure }

    fn run(&self, _project_root: &Path, index: &DocIndex, _config: &Config) -> anyhow::Result<CheckResult> {
        let mut violations = vec![];

        for entry in &index.docs {
            if !VALID_STATES.contains(&entry.state.as_str()) {
                violations.push(Violation {
                    check_id: "A5_state_valid".to_string(),
                    doc_id: Some(entry.id.clone()),
                    file: None,
                    message: format!(
                        "state='{}' 不是合法状态 (可选: {})",
                        entry.state,
                        VALID_STATES.join(", ")
                    ),
                    severity: Severity::Error,
                    auto_fixable: true,
                });
            }
        }

        Ok(CheckResult { violations })
    }
}
