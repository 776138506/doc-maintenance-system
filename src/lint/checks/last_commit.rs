//! A6: last_commit 格式 (YYYY-MM-DD) + 合理性 (不能是未来日期)

use std::path::Path;

use chrono::{Duration, Local, NaiveDate};

use crate::index::DocIndex;

use super::{Check, CheckCategory, CheckResult, Severity, Violation};
use crate::config::Config;

pub struct LastCommitCheck;

impl Check for LastCommitCheck {
    fn id(&self) -> &'static str { "A6_last_commit" }
    fn name(&self) -> &'static str { "last_commit 格式" }
    fn category(&self) -> CheckCategory { CheckCategory::Structure }

    fn run(&self, _project_root: &Path, index: &DocIndex, _config: &Config) -> anyhow::Result<CheckResult> {
        let mut violations = vec![];
        let today = Local::now().date_naive();

        for entry in &index.docs {
            if entry.last_commit.is_empty() {
                violations.push(Violation {
                    check_id: "A6_last_commit".to_string(),
                    doc_id: Some(entry.id.clone()),
                    file: None,
                    message: "last_commit 字段为空".to_string(),
                    severity: Severity::Error,
                    auto_fixable: true,  // 可用文件 mtime 推
                });
                continue;
            }

            // 解析 YYYY-MM-DD
            match NaiveDate::parse_from_str(&entry.last_commit, "%Y-%m-%d") {
                Ok(date) => {
                    // 未来日期 → 警告
                    if date > today + Duration::days(1) {
                        violations.push(Violation {
                            check_id: "A6_last_commit".to_string(),
                            doc_id: Some(entry.id.clone()),
                            file: None,
                            message: format!(
                                "last_commit='{}' 是未来日期 (今天={})",
                                entry.last_commit, today
                            ),
                            severity: Severity::Warning,
                            auto_fixable: true,
                        });
                    }
                    // 1970 之前 → 警告
                    if date.year() < 2000 {
                        violations.push(Violation {
                            check_id: "A6_last_commit".to_string(),
                            doc_id: Some(entry.id.clone()),
                            file: None,
                            message: format!("last_commit='{}' 年份过早 (可能数据错)", entry.last_commit),
                            severity: Severity::Warning,
                            auto_fixable: true,
                        });
                    }
                }
                Err(_) => {
                    violations.push(Violation {
                        check_id: "A6_last_commit".to_string(),
                        doc_id: Some(entry.id.clone()),
                        file: None,
                        message: format!(
                            "last_commit='{}' 不是 YYYY-MM-DD 格式",
                            entry.last_commit
                        ),
                        severity: Severity::Error,
                        auto_fixable: true,
                    });
                }
            }
        }

        Ok(CheckResult { violations })
    }
}

// 引入 chrono::Datelike 用于 year() 方法
use chrono::Datelike;
