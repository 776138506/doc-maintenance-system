//! B8: cross-reference 一致性
//! 规则: 文档 markdown 内 `[L{N}-xxx-id]` 或 `[xxx-id]` 引用必须存在
//! v0.1.1 实现: 扫 canonical 文件，提取 `[xxx-id]` 模式（不含路径/URL）

use std::collections::HashSet;
use std::path::Path;
use std::sync::OnceLock;

use regex::Regex;

use crate::index::DocIndex;

use super::{Check, CheckCategory, CheckResult, Severity, Violation};
use crate::config::Config;

static REF_REGEX: OnceLock<Regex> = OnceLock::new();

fn ref_regex() -> &'static Regex {
    REF_REGEX.get_or_init(|| {
        // 匹配 markdown 链接里的 [text](path) — 排除 http(s)://, ./, ../, 纯文件
        // 简化为：匹配方括号内 id-like 字符串
        Regex::new(r"\[([a-zA-Z0-9_-]+)\]").expect("ref regex compile")
    })
}

pub struct CrossRefCheck;

impl Check for CrossRefCheck {
    fn id(&self) -> &'static str { "B8_cross_ref" }
    fn name(&self) -> &'static str { "cross-reference 一致性" }
    fn category(&self) -> CheckCategory { CheckCategory::Reference }

    fn run(&self, project_root: &Path, index: &DocIndex, _config: &Config) -> anyhow::Result<CheckResult> {
        let mut violations = vec![];
        let known_ids: HashSet<&str> = index.docs.iter().map(|e| e.id.as_str()).collect();

        // 已知 markdown 关键词 (不应被误判为 doc id)
        let md_keywords: HashSet<&str> = [
            "x", "y", "z", "i", "j", "k", "n", "m", "a", "b", "c",
            "WARN", "FAIL", "PASS", "OK", "TODO", "FIXME", "NOTE",
            "API", "URL", "JSON", "YAML", "TOML", "SQL", "HTTP", "HTTPS",
        ].iter().copied().collect();

        for entry in &index.docs {
            let path = project_root.join(&entry.canonical);
            if !path.exists() { continue; }

            let content = match std::fs::read_to_string(&path) {
                Ok(s) => s,
                Err(_) => continue,
            };

            for cap in ref_regex().captures_iter(&content) {
                let referenced_id = cap.get(1).unwrap().as_str();

                // 跳过 markdown 关键词
                if md_keywords.contains(referenced_id) { continue; }

                // 跳过自身引用
                if referenced_id == entry.id { continue; }

                // 检查是否在已知 ids 中
                if !known_ids.contains(referenced_id) {
                    // 双重检查: 是否是 L1/L2/L3- 前缀的 id-like 字符串 (像 doc id)
                    if referenced_id.starts_with("L") && referenced_id.chars().nth(1).map_or(false, |c| c.is_ascii_digit()) {
                        violations.push(Violation {
                            check_id: "B8_cross_ref".to_string(),
                            doc_id: Some(entry.id.clone()),
                            file: Some(path.clone()),
                            message: format!(
                                "引用了不存在的 doc id: '[{referenced_id}]' (当前 doc={})",
                                entry.id
                            ),
                            severity: Severity::Warning,
                            auto_fixable: false,
                        });
                    }
                    // 否则可能是普通 markdown 文本，跳过
                }
            }
        }

        Ok(CheckResult { violations })
    }
}
