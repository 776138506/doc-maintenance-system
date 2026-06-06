//! B8: cross-reference 一致性
//! 规则: 文档内 `[xxx-id]` 引用必须存在（占位，commit 2 完整实现）

use std::path::Path;

use crate::index::DocIndex;

use super::{Check, CheckCategory, CheckResult, Severity, Violation};
use crate::config::Config;

pub struct CrossRefCheck;

impl Check for CrossRefCheck {
    fn id(&self) -> &'static str { "B8_cross_ref" }
    fn name(&self) -> &'static str { "cross-reference 一致性" }
    fn category(&self) -> CheckCategory { CheckCategory::Reference }

    fn run(&self, _project_root: &Path, _index: &DocIndex, _config: &Config) -> anyhow::Result<CheckResult> {
        // v0.1.1 commit 2 实现
        Ok(CheckResult { violations: vec![] })
    }
}
