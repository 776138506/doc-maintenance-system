//! A7: index.json 登记的文件必须存在

use std::path::Path;

use crate::index::DocIndex;

use super::{Check, CheckCategory, CheckResult, Severity, Violation};
use crate::config::Config;

pub struct FileExistsCheck;

impl Check for FileExistsCheck {
    fn id(&self) -> &'static str { "A7_file_exists" }
    fn name(&self) -> &'static str { "文件存在性" }
    fn category(&self) -> CheckCategory { CheckCategory::Structure }

    fn run(&self, project_root: &Path, index: &DocIndex, _config: &Config) -> anyhow::Result<CheckResult> {
        let mut violations = vec![];

        for entry in &index.docs {
            let path = project_root.join(&entry.canonical);
            if !path.exists() {
                violations.push(Violation {
                    check_id: "A7_file_exists".to_string(),
                    doc_id: Some(entry.id.clone()),
                    file: Some(path.clone()),
                    message: format!(
                        "登记的文档文件不存在: {} (canonical='{}')",
                        path.display(), entry.canonical
                    ),
                    severity: Severity::Error,
                    auto_fixable: true,  // 可从 index.json 删除此 entry
                });
            }
        }

        Ok(CheckResult { violations })
    }
}
