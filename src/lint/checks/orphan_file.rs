//! B10: orphan 文件检测
//! 规则: docs/{level}/ 下的 .md 文件不在 index.json 中 → 漏登记
//! 排除: docs/README.md (项目入口)

use std::collections::HashSet;
use std::path::Path;

use walkdir::WalkDir;

use crate::index::DocIndex;

use super::{Check, CheckCategory, CheckResult, Severity, Violation};
use crate::config::Config;

pub struct OrphanFileCheck;

impl Check for OrphanFileCheck {
    fn id(&self) -> &'static str { "B10_orphan_file" }
    fn name(&self) -> &'static str { "orphan 文件检测" }
    fn category(&self) -> CheckCategory { CheckCategory::Reference }

    fn run(&self, project_root: &Path, index: &DocIndex, _config: &Config) -> anyhow::Result<CheckResult> {
        let mut violations = vec![];

        // 1. 已知 canonical paths
        let known: HashSet<String> = index.docs.iter()
            .map(|e| e.canonical.clone())
            .collect();

        // 2. 扫 docs/ 目录
        let docs_dir = project_root.join("docs");
        if !docs_dir.exists() { return Ok(CheckResult { violations }); }

        for entry in WalkDir::new(&docs_dir).into_iter().filter_map(Result::ok) {
            if !entry.file_type().is_file() { continue; }
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("md") { continue; }

            // 排除 docs/README.md
            if path.file_name().and_then(|s| s.to_str()) == Some("README.md") { continue; }

            // 转相对路径
            let rel = path.strip_prefix(project_root)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| path.to_string_lossy().to_string());

            if !known.contains(&rel) {
                violations.push(Violation {
                    check_id: "B10_orphan_file".to_string(),
                    doc_id: None,
                    file: Some(path.to_path_buf()),
                    message: format!(
                        "docs/ 下的文件未登记到 index.json: {rel}"
                    ),
                    severity: Severity::Warning,
                    auto_fixable: true,  // 可补登记
                });
            }
        }

        Ok(CheckResult { violations })
    }
}
