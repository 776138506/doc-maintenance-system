use std::path::Path;

use anyhow::{Context, Result};
use chrono::Local;
use colored::*;

use crate::index::DocIndex;

/// doc-gov bind <doc-id> <code-glob>
/// 在 .doc-gov/bindings/<doc-id>.toml 写入 glob，并更新 index.json
pub fn run(project_root: &Path, doc_id: &str, code_glob: &str) -> Result<()> {
    let mut idx = DocIndex::load(project_root)?;

    let entry = idx.find(doc_id)
        .ok_or_else(|| anyhow::anyhow!(
            "错误: 文档 '{doc_id}' 不存在\n  列出: doc-gov status"
        ))?
        .clone();

    // 避免重复
    if entry.related_code.contains(&code_glob.to_string()) {
        println!("{}  '{doc_id}' 已绑定 '{code_glob}'，跳过", "ℹ".blue().bold());
        return Ok(());
    }

    // 更新索引
    let mut new_entry = entry.clone();
    new_entry.related_code.push(code_glob.to_string());
    new_entry.last_commit = Local::now().format("%Y-%m-%d").to_string();
    idx.upsert(new_entry);
    idx.save(project_root)?;

    // 写 binding 文件（人类可读 + 工具可解析）
    let binding_path = project_root
        .join(".doc-gov")
        .join("bindings")
        .join(format!("{doc_id}.toml"));
    if let Some(parent) = binding_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let binding_content = format!(
        "# doc-gov binding: {doc_id}\n# 自动生成 by `doc-gov bind`，可手工编辑\n# 最后更新: {}\n\ndoc_id = \"{doc_id}\"\ndoc_canonical = \"{}\"\n\n[[code_patterns]]\nglob = \"{code_glob}\"\nextract = \"function_name\"\n",
        Local::now().format("%Y-%m-%d %H:%M:%S"),
        entry.canonical,
    );
    std::fs::write(&binding_path, binding_content)
        .with_context(|| format!("写入 {} 失败", binding_path.display()))?;

    println!("{}", "✓ 绑定成功".green().bold());
    println!("  Doc:     {doc_id} ({})", entry.canonical);
    println!("  Pattern: {code_glob}");
    println!("  File:    {}", binding_path.display());
    println!("  现在 total: {} 个 code bindings", entry.related_code.len() + 1);
    println!();
    println!("提示:");
    println!("  - 删除绑定: 手动删除 .doc-gov/bindings/{doc_id}.toml 中对应 [[code_patterns]] 段");
    println!("  - 或: doc-gov status 看当前所有绑定");

    // v0.1.2: 写 doc_bound 事件
    let _ = crate::events::append(project_root, &crate::events::Event::DocBound {
        ts: chrono::Utc::now(),
        doc_id: doc_id.to_string(),
        glob: code_glob.to_string(),
        actor: "AI".to_string(),
    });

    Ok(())
}
