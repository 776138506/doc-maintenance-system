//! B9: orphan 文档（无 related_code 且不被引用的孤儿）

use std::path::Path;

use crate::index::DocIndex;

use super::{Check, CheckCategory, CheckResult, Severity, Violation};
use crate::config::Config;

pub struct OrphanDocCheck;

impl Check for OrphanDocCheck {
    fn id(&self) -> &'static str { "B9_orphan_doc" }
    fn name(&self) -> &'static str { "orphan 文档检测" }
    fn category(&self) -> CheckCategory { CheckCategory::Reference }

    fn run(&self, _project_root: &Path, _index: &DocIndex, _config: &Config) -> anyhow::Result<CheckResult> {
        // v0.1.1 commit 2 实现
        Ok(CheckResult { violations: vec![] })
    }
}
