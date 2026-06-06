//! B10: orphan 文件（docs/ 下但不在 index.json）

use std::path::Path;

use crate::index::DocIndex;

use super::{Check, CheckCategory, CheckResult, Severity, Violation};
use crate::config::Config;

pub struct OrphanFileCheck;

impl Check for OrphanFileCheck {
    fn id(&self) -> &'static str { "B10_orphan_file" }
    fn name(&self) -> &'static str { "orphan 文件检测" }
    fn category(&self) -> CheckCategory { CheckCategory::Reference }

    fn run(&self, _project_root: &Path, _index: &DocIndex, _config: &Config) -> anyhow::Result<CheckResult> {
        // v0.1.1 commit 2 实现
        Ok(CheckResult { violations: vec![] })
    }
}
