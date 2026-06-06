use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

/// 内置 type 配置
#[derive(Debug, Clone, Deserialize)]
pub struct TypeConfig {
    pub description: String,
    pub natural_lifespan: String,
    pub default_level: String,
    pub template: String,
    #[serde(default)]
    pub gate_overrides: Vec<String>,
    #[serde(default)]
    pub force_human_signoff_on_skip: bool,
}

/// 4 门禁阈值
#[derive(Debug, Clone, Deserialize, Default)]
pub struct GatesConfig {
    #[serde(default)]
    pub g1_ssot: GateThresholds,
    #[serde(default)]
    pub g2_atomic: GateThresholds,
    #[serde(default)]
    pub g3_sync: GateThresholds,
    #[serde(default)]
    pub g4_lifecycle: GateThresholds,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct GateThresholds {
    #[serde(default = "default_fail_on")]
    pub fail_on: String,
    #[serde(default = "default_diff_threshold")]
    pub diff_threshold: f64,
    #[serde(default)]
    pub check_staged_only: bool,
    #[serde(default = "default_true")]
    pub plan_renewal_strict: bool,
}

fn default_fail_on() -> String { "warn".to_string() }
fn default_diff_threshold() -> f64 { 0.6 }
fn default_true() -> bool { true }

/// 加载链配置
#[derive(Debug, Clone, Deserialize, Default)]
pub struct LoadConfig {
    #[serde(default = "default_template_dirs")]
    pub template_dirs: Vec<String>,
}

fn default_template_dirs() -> Vec<String> {
    vec![".doc-gov/templates".to_string()]
}

/// 代码模式
#[derive(Debug, Clone, Deserialize)]
pub struct CodePattern {
    pub name: String,
    pub glob: String,
    pub extract: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

/// 顶层配置
#[derive(Debug, Clone, Deserialize, Default)]
pub struct Config {
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default)]
    pub load: LoadConfig,
    #[serde(default)]
    pub types: std::collections::HashMap<String, TypeConfig>,
    #[serde(default)]
    pub gates: GatesConfig,
    #[serde(default)]
    pub code_patterns: Vec<CodePattern>,
}

fn default_version() -> String { "1".to_string() }

impl Config {
    /// 加载链：内置 → 项目级 → 用户级，后者覆盖前者
    pub fn load_with_fallback(project_root: &Path) -> Result<Self> {
        // 起点：内置默认
        let mut merged = Self::load_builtin()?;

        // 覆盖：项目级
        let project_config = project_root.join(".doc-gov").join("config.toml");
        if project_config.exists() {
            let proj = Self::load_from(&project_config)?;
            merged.merge_with(&proj);
        }

        // 覆盖：用户级
        if let Some(home) = dirs_home() {
            let user_config = home.join(".config").join("doc-gov").join("config.toml");
            if user_config.exists() {
                let user = Self::load_from(&user_config)?;
                merged.merge_with(&user);
            }
        }

        Ok(merged)
    }

    /// 加载内置默认（编译期嵌入）
    pub fn load_builtin() -> Result<Self> {
        let raw = include_str!("defaults.toml");
        let cfg: Config = toml::from_str(raw)
            .with_context(|| "failed to parse built-in defaults.toml")?;
        Ok(cfg)
    }

    /// 从文件加载
    pub fn load_from(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        let cfg: Config = toml::from_str(&content)
            .with_context(|| format!("failed to parse {}", path.display()))?;
        Ok(cfg)
    }

    /// 合并配置（other 覆盖 self）
    pub fn merge_with(&mut self, other: &Config) {
        if !other.version.is_empty() {
            self.version = other.version.clone();
        }
        if !other.load.template_dirs.is_empty() {
            self.load.template_dirs = other.load.template_dirs.clone();
        }
        for (k, v) in &other.types {
            self.types.insert(k.clone(), v.clone());
        }
        // 门禁阈值按字段覆盖（src 覆盖 dst，dst 为 base）
        self.gates.g1_ssot = Self::merge_gate(&other.gates.g1_ssot, &self.gates.g1_ssot);
        self.gates.g2_atomic = Self::merge_gate(&other.gates.g2_atomic, &self.gates.g2_atomic);
        self.gates.g3_sync = Self::merge_gate(&other.gates.g3_sync, &self.gates.g3_sync);
        self.gates.g4_lifecycle = Self::merge_gate(&other.gates.g4_lifecycle, &self.gates.g4_lifecycle);
        for p in &other.code_patterns {
            self.code_patterns.push(p.clone());
        }
    }

    /// 合并门禁阈值：src 覆盖 dst，返回新值（src 非默认字段覆盖 dst）
    fn merge_gate(src: &GateThresholds, dst: &GateThresholds) -> GateThresholds {
        let mut result = dst.clone();
        if !src.fail_on.is_empty() && src.fail_on != "warn" {
            result.fail_on = src.fail_on.clone();
        }
        if (src.diff_threshold - 0.6).abs() > f64::EPSILON {
            result.diff_threshold = src.diff_threshold;
        }
        if src.check_staged_only {
            result.check_staged_only = true;
        }
        if !src.plan_renewal_strict {
            result.plan_renewal_strict = false;
        }
        result
    }
}

fn dirs_home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}
