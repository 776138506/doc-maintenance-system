//! doc-gov lint — 一致性检查框架
//!
//! 检查 vs 4 门禁的差异:
//! - 4 门禁: 文档**行为** (同步/原子化/过期), pre-commit 触发, block/warn
//! - lint:  文档**结构** (命名/路径/格式/引用), 命令触发, warn/auto-fix

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::Result;
use colored::*;

use crate::config::Config;
use crate::index::DocIndex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CheckCategory {
    /// A 类: 用户明说要做的（结构合法性）
    Structure,
    /// B 类: 我建议必做的（关联 / orphan）
    Reference,
}

impl CheckCategory {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Structure => "structure",
            Self::Reference => "reference",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// 必修复，lint 退出码非 0
    Error,
    /// 建议修复，lint 退出码仍 0
    Warning,
    /// 仅供参考
    Info,
}

impl Severity {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
        }
    }
    pub fn colored(&self) -> ColoredString {
        match self {
            Self::Error => "error".red().bold(),
            Self::Warning => "warning".yellow(),
            Self::Info => "info".dimmed(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Violation {
    pub check_id: String,
    pub doc_id: Option<String>,
    pub file: Option<PathBuf>,
    pub message: String,
    pub severity: Severity,
    /// 是否可自动修
    pub auto_fixable: bool,
}

#[derive(Debug, Clone, Default)]
pub struct CheckResult {
    pub violations: Vec<Violation>,
}

impl CheckResult {
    pub fn is_ok(&self) -> bool {
        self.violations.iter().all(|v| v.severity != Severity::Error)
    }
    pub fn error_count(&self) -> usize {
        self.violations.iter().filter(|v| v.severity == Severity::Error).count()
    }
    pub fn warning_count(&self) -> usize {
        self.violations.iter().filter(|v| v.severity == Severity::Warning).count()
    }
    pub fn info_count(&self) -> usize {
        self.violations.iter().filter(|v| v.severity == Severity::Info).count()
    }
}

pub trait Check: Send + Sync {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn category(&self) -> CheckCategory;
    fn run(&self, project_root: &Path, index: &DocIndex, config: &Config) -> Result<CheckResult>;
}

/// 检查全局 id 格式：`{level}-{type-prefix}-{module}-{feature}`
pub fn id_naming_regex() -> &'static str {
    r"^L[0-3]-(arch|tech|plan|spec|api|dec|retro|log)-[a-z0-9]+(-[a-z0-9]+)*$"
}

/// 8 内置 type 的 prefix 映射
pub fn type_to_prefix(doc_type: &str) -> Option<&'static str> {
    match doc_type {
        "business-arch" => Some("arch"),
        "tech-arch" => Some("tech"),
        "plan" => Some("plan"),
        "spec" => Some("spec"),
        "api" => Some("api"),
        "decision" => Some("dec"),
        "retrospective" => Some("retro"),
        "changelog" => Some("log"),
        _ => None,
    }
}

pub fn prefix_to_type(prefix: &str) -> Option<&'static str> {
    match prefix {
        "arch" => Some("business-arch"),
        "tech" => Some("tech-arch"),
        "plan" => Some("plan"),
        "spec" => Some("spec"),
        "api" => Some("api"),
        "dec" => Some("decision"),
        "retro" => Some("retrospective"),
        "log" => Some("changelog"),
        _ => None,
    }
}

/// 注册所有可用 checks
pub fn all_checks() -> Vec<Box<dyn Check>> {
    vec![
        Box::new(checks::naming::NamingCheck),
        Box::new(checks::canonical::CanonicalCheck),
        Box::new(checks::type_valid::TypeValidCheck),
        Box::new(checks::level_valid::LevelValidCheck),
        Box::new(checks::state_valid::StateValidCheck),
        Box::new(checks::last_commit::LastCommitCheck),
        Box::new(checks::file_exists::FileExistsCheck),
    ]
}

pub fn all_checks_with_refs() -> Vec<Box<dyn Check>> {
    let mut v = all_checks();
    v.push(Box::new(checks::cross_ref::CrossRefCheck));
    v.push(Box::new(checks::orphan_doc::OrphanDocCheck));
    v.push(Box::new(checks::orphan_file::OrphanFileCheck));
    v
}

pub fn check_by_id(id: &str) -> Option<Box<dyn Check>> {
    match id {
        "naming" => Some(Box::new(checks::naming::NamingCheck)),
        "canonical" => Some(Box::new(checks::canonical::CanonicalCheck)),
        "type-valid" => Some(Box::new(checks::type_valid::TypeValidCheck)),
        "level-valid" => Some(Box::new(checks::level_valid::LevelValidCheck)),
        "state-valid" => Some(Box::new(checks::state_valid::StateValidCheck)),
        "last-commit" => Some(Box::new(checks::last_commit::LastCommitCheck)),
        "file-exists" => Some(Box::new(checks::file_exists::FileExistsCheck)),
        "cross-ref" => Some(Box::new(checks::cross_ref::CrossRefCheck)),
        "orphan-doc" => Some(Box::new(checks::orphan_doc::OrphanDocCheck)),
        "orphan-file" => Some(Box::new(checks::orphan_file::OrphanFileCheck)),
        _ => None,
    }
}

/// 聚合执行：跑所有 checks，合并 violations
pub fn run_all(project_root: &Path, checks: &[Box<dyn Check>]) -> Result<HashMap<String, CheckResult>> {
    let index = DocIndex::load(project_root)?;
    let config = Config::load_with_fallback(project_root)
        .map_err(|e| anyhow::anyhow!("加载配置失败: {e}"))?;

    let mut results = HashMap::new();
    for check in checks {
        let result = check.run(project_root, &index, &config)?;
        results.insert(check.id().to_string(), result);
    }
    Ok(results)
}

pub mod checks;
