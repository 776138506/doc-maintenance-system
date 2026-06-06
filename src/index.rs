use std::path::Path;
use std::collections::BTreeMap;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// 文档单元元数据
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DocEntry {
    pub id: String,
    #[serde(rename = "type")]
    pub doc_type: String,
    pub level: String,
    pub canonical: String,
    pub state: String,
    pub natural_lifespan: String,
    pub last_commit: String,
    #[serde(default)]
    pub related_code: Vec<String>,
    #[serde(default)]
    pub related_docs: Vec<String>,
}

/// 模块信息（v0.1.2 新增）
/// 从 id 中提取 module 段（L{N}-type-{module}-feature 格式）
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ModuleInfo {
    pub name: String,
    /// 该模块下的文档 id 列表
    pub docs: Vec<String>,
    /// 该模块关联的 code glob
    #[serde(default)]
    pub code_globs: Vec<String>,
}

/// index.json 顶层结构 (v0.1.2 schema v2)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DocIndex {
    pub version: String,
    pub docs: Vec<DocEntry>,
    /// 模块视图（v0.1.2 新增）：按 module 聚合
    #[serde(default)]
    pub modules: BTreeMap<String, ModuleInfo>,
    /// 反向索引（v0.1.2 新增）：code glob → docs
    #[serde(default)]
    pub by_code_pattern: BTreeMap<String, Vec<String>>,
}

impl DocIndex {
    /// 从 .doc-gov/index.json 加载（如不存在返回空 v2）
    pub fn load(project_root: &Path) -> Result<Self> {
        let path = project_root.join(".doc-gov").join("index.json");
        if !path.exists() {
            return Ok(Self {
                version: "2".to_string(),
                docs: vec![],
                modules: BTreeMap::new(),
                by_code_pattern: BTreeMap::new(),
            });
        }
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        // 尝试 v2 解析，失败回退 v1（仅 docs 字段）
        if let Ok(idx) = serde_json::from_str::<DocIndex>(&content) {
            Ok(idx)
        } else {
            // 旧 v1 schema 兼容：仅 docs 字段
            #[derive(Deserialize)]
            struct V1Index {
                version: String,
                docs: Vec<DocEntry>,
            }
            let v1: V1Index = serde_json::from_str(&content)
                .with_context(|| format!("failed to parse {} (v1 or v2)", path.display()))?;
            let mut idx = DocIndex {
                version: "2".to_string(),  // 自动 bump 到 v2
                docs: v1.docs,
                modules: BTreeMap::new(),
                by_code_pattern: BTreeMap::new(),
            };
            idx.rebuild_views();
            Ok(idx)
        }
    }

    /// 写入 .doc-gov/index.json
    pub fn save(&self, project_root: &Path) -> Result<()> {
        let path = project_root.join(".doc-gov").join("index.json");
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("failed to create {}", parent.display()))?;
        }
        let content = serde_json::to_string_pretty(self)
            .with_context(|| "failed to serialize index")?;
        std::fs::write(&path, content)
            .with_context(|| format!("failed to write {}", path.display()))?;
        Ok(())
    }

    /// 查找指定 id 的文档
    pub fn find(&self, id: &str) -> Option<&DocEntry> {
        self.docs.iter().find(|d| d.id == id)
    }

    /// 添加/更新文档
    pub fn upsert(&mut self, entry: DocEntry) {
        if let Some(existing) = self.docs.iter_mut().find(|d| d.id == entry.id) {
            *existing = entry;
        } else {
            self.docs.push(entry);
        }
        self.rebuild_views();
    }

    /// 重建 modules / by_code_pattern 视图
    /// 从 id 提取 module 段：从 related_code 收集 glob
    pub fn rebuild_views(&mut self) {
        self.modules.clear();
        self.by_code_pattern.clear();

        for entry in &self.docs {
            // 1. 从 id 提取 module: `L{N}-type-{module}-{feature}`
            let module = extract_module_from_id(&entry.id);
            self.modules
                .entry(module.clone())
                .or_insert_with(|| ModuleInfo {
                    name: module,
                    docs: vec![],
                    code_globs: vec![],
                })
                .docs
                .push(entry.id.clone());

            // 2. related_code → by_code_pattern
            for glob in &entry.related_code {
                self.by_code_pattern
                    .entry(glob.clone())
                    .or_default()
                    .push(entry.id.clone());
            }
        }

        // 3. 收集 module 的 code_globs（取并集）
        for entry in &self.docs {
            if let Some(module) = self.modules.get_mut(&extract_module_from_id(&entry.id)) {
                for glob in &entry.related_code {
                    if !module.code_globs.contains(glob) {
                        module.code_globs.push(glob.clone());
                    }
                }
            }
        }
    }
}

/// 从 id 提取 module 段: `L{N}-{type-prefix}-{module}-{feature}`
/// 例: `L2-spec-payment-withdraw` → `payment`
///     `L1-arch-overview` → `overview` (feature 当 module)
///     `withdraw-spec` (旧格式) → `withdraw-spec` (整体)
fn extract_module_from_id(id: &str) -> String {
    let parts: Vec<&str> = id.split('-').collect();
    if parts.len() >= 3 && parts[0].starts_with('L') && parts[0].len() == 2 {
        // 新格式 L{N}-{type}-{module}-{feature}
        // module 是 parts[2]
        parts[2].to_string()
    } else if parts.len() >= 2 && parts[0].starts_with('L') {
        // L{N}-{type} 无 module 段
        parts[1].to_string()
    } else {
        // 旧格式：整体
        id.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_module() {
        assert_eq!(extract_module_from_id("L2-spec-payment-withdraw"), "payment");
        assert_eq!(extract_module_from_id("L1-arch-overview"), "overview");
        assert_eq!(extract_module_from_id("L3-api-auth-login"), "auth");
        assert_eq!(extract_module_from_id("withdraw-spec"), "withdraw-spec");
        assert_eq!(extract_module_from_id("L1-dec-adr-cache"), "adr");
    }
}
