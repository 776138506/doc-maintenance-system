//! A1: id 命名规范
//! 规则: id 匹配 `^L[0-3]-(arch|tech|plan|spec|api|dec|retro|log)-[a-z0-9]+(-[a-z0-9]+)*$`
//! 同时校验 id 的 type-prefix 与 entry.type 一致

use std::path::Path;
use std::sync::OnceLock;

use regex::Regex;
use serde_json::Value;

use crate::index::DocIndex;

use super::{Check, CheckCategory, CheckResult, Severity, Violation};
use crate::config::Config;

static ID_REGEX: OnceLock<Regex> = OnceLock::new();

fn id_regex() -> &'static Regex {
    ID_REGEX.get_or_init(|| {
        Regex::new(r"^L[0-3]-(arch|tech|plan|spec|api|dec|retro|log)-[a-z0-9]+(-[a-z0-9]+)*$")
            .expect("id regex should compile")
    })
}

pub struct NamingCheck;

impl Check for NamingCheck {
    fn id(&self) -> &'static str { "A1_naming" }
    fn name(&self) -> &'static str { "id 命名规范" }
    fn category(&self) -> CheckCategory { CheckCategory::Structure }

    fn run(&self, _project_root: &Path, index: &DocIndex, _config: &Config) -> anyhow::Result<CheckResult> {
        let mut violations = vec![];

        for entry in &index.docs {
            // 1. 格式校验
            if !id_regex().is_match(&entry.id) {
                let msg = format!(
                    "id '{}' 不符合规范 (期望: L{{0-3}}-{{arch|tech|plan|spec|api|dec|retro|log}}-{{module}}-{{feature}})",
                    entry.id
                );
                violations.push(Violation {
                    check_id: "A1_naming".to_string(),
                    doc_id: Some(entry.id.clone()),
                    file: None,
                    message: msg,
                    severity: Severity::Error,
                    auto_fixable: false,  // 改 id 会破坏引用，需人工
                });
                continue;
            }

            // 2. type-prefix 与 entry.type 一致
            let parts: Vec<&str> = entry.id.split('-').collect();
            if parts.len() >= 2 {
                let prefix = parts[1];
                if let Some(expected_type) = super::super::prefix_to_type(prefix) {
                    if expected_type != entry.doc_type {
                        let msg = format!(
                            "id prefix '{}' 对应 type '{}'，但 entry.type='{}'",
                            prefix, expected_type, entry.doc_type
                        );
                        violations.push(Violation {
                            check_id: "A1_naming".to_string(),
                            doc_id: Some(entry.id.clone()),
                            file: None,
                            message: msg,
                            severity: Severity::Error,
                            auto_fixable: true,  // 可用 entry.type 修 id prefix
                        });
                    }
                }
            }
        }

        // 让 Value 类型不被警告
        let _ = std::any::type_name::<Value>();

        Ok(CheckResult { violations })
    }
}
