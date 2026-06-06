use std::path::Path;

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

/// index.json 顶层结构
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DocIndex {
    pub version: String,
    pub docs: Vec<DocEntry>,
}

impl DocIndex {
    /// 从 .doc-gov/index.json 加载（如不存在返回空）
    pub fn load(project_root: &Path) -> Result<Self> {
        let path = project_root.join(".doc-gov").join("index.json");
        if !path.exists() {
            return Ok(Self {
                version: "1".to_string(),
                docs: vec![],
            });
        }
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        let idx: DocIndex = serde_json::from_str(&content)
            .with_context(|| format!("failed to parse {}", path.display()))?;
        Ok(idx)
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
    }
}
