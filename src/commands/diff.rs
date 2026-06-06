use std::path::Path;
use std::process::Command;

use anyhow::Result;
use colored::*;

use crate::index::DocIndex;

/// doc-gov diff <doc-id>
/// 列出与该文档关联的代码文件最近是否有变更，而文档未更新
pub fn run(project_root: &Path, doc_id: &str) -> Result<()> {
    let idx = DocIndex::load(project_root)?;

    let entry = idx.find(doc_id)
        .ok_or_else(|| anyhow::anyhow!(
            "错误: 文档 '{doc_id}' 不存在\n  列出: doc-gov status"
        ))?;

    if entry.related_code.is_empty() {
        println!("{}", "ℹ 该文档无关联代码，跳过 diff".yellow());
        println!("  添加绑定: doc-gov bind {doc_id} \"src/**/*.py\"");
        return Ok(());
    }

    println!("{}", format!("diff: {doc_id} ({})", entry.canonical).cyan().bold());
    println!();
    println!("关联代码模式 ({} 个):", entry.related_code.len());
    for p in &entry.related_code {
        println!("  - {p}");
    }
    println!();

    // 对每个 glob 跑 git log --since 找出最近变更的代码
    for glob in &entry.related_code {
        let output = Command::new("git")
            .arg("log")
            .arg("--pretty=format:%h %ad %s")
            .arg("--date=short")
            .arg("--")
            .arg(glob)
            .current_dir(project_root)
            .output();

        match output {
            Ok(out) if out.status.success() => {
                let stdout = String::from_utf8_lossy(&out.stdout);
                let lines: Vec<&str> = stdout.lines().take(5).collect();
                if lines.is_empty() {
                    println!("{} {}", "○".dimmed(), glob);
                    println!("    无 git 历史");
                } else {
                    println!("{} {} (最近 {} 次 commit):", "●".green(), glob, lines.len());
                    for line in lines {
                        println!("    {line}");
                    }
                }
            }
            _ => {
                println!("{} {} (无 git 仓库或 glob 不匹配)", "○".dimmed(), glob);
            }
        }
        println!();
    }

    // 文档侧：mtime
    let doc_path = project_root.join(&entry.canonical);
    if doc_path.exists() {
        let metadata = std::fs::metadata(&doc_path)?;
        let mtime = metadata.modified()?;
        let datetime: chrono::DateTime<chrono::Local> = mtime.into();
        println!("文档 mtime: {}", datetime.format("%Y-%m-%d %H:%M:%S"));
    } else {
        println!("{} 文档文件不存在: {}", "⚠".yellow().bold(), doc_path.display());
    }

    Ok(())
}
