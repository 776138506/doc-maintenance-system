use std::path::Path;

use anyhow::{Context, Result};
use colored::*;

use crate::config::Config;
use crate::index::{DocEntry, DocIndex};

/// doc-gov init：在当前目录生成 .doc-gov/ + docs/ + index.json
pub fn run(project_root: &Path, minimal: bool, with_templates: bool) -> Result<()> {
    // 加载配置（验证内置 config 可解析）
    let _config = Config::load_builtin()
        .with_context(|| "内置 defaults.toml 解析失败")?;

    // 检查是否已初始化（G1 SSoT 一致性）
    let doc_gov_dir = project_root.join(".doc-gov");
    if doc_gov_dir.join("index.json").exists() {
        anyhow::bail!(
            "{}\n  路径: {}\n  解决: 先删除 .doc-gov/ 再 init，或使用 `doc-gov status` 查看现有",
            "错误: 已存在 .doc-gov/index.json，重复 init 会破坏 SSoT".red().bold(),
            doc_gov_dir.join("index.json").display()
        );
    }

    // 1. 创建 .doc-gov/ 目录
    std::fs::create_dir_all(&doc_gov_dir)
        .with_context(|| format!("创建 {} 失败", doc_gov_dir.display()))?;
    std::fs::create_dir_all(doc_gov_dir.join("bindings"))
        .with_context(|| "创建 .doc-gov/bindings/ 失败")?;

    // 2. 创建 docs/{l0,l1,l2,l3}/ 目录
    for level in &["l0", "l1", "l2", "l3"] {
        std::fs::create_dir_all(project_root.join("docs").join(level))
            .with_context(|| format!("创建 docs/{}/ 失败", level))?;
    }

    // 3. 复制 config.toml 模板到项目级
    let config_dest = doc_gov_dir.join("config.toml");
    let config_template = include_str!("../../templates/.doc-gov/config.toml.template");
    std::fs::write(&config_dest, config_template)
        .with_context(|| format!("写入 {} 失败", config_dest.display()))?;

    // 4. 写空 index.json
    let idx = DocIndex {
        version: "2".to_string(),
        docs: vec![],
        modules: std::collections::BTreeMap::new(),
        by_code_pattern: std::collections::BTreeMap::new(),
    };
    idx.save(project_root)?;

    // 5. minimal 模式跳过 README + 模板
    if !minimal {
        // 创建入口 README
        let readme = project_root.join("docs").join("README.md");
        std::fs::write(
            &readme,
            format!(
                "# 项目文档地图\n\n> 初始化时间: {}\n> 配置: `.doc-gov/config.toml`\n> 索引: `.doc-gov/index.json`\n\n## 快速开始\n\n1. `doc-gov new <id> --type <type> --level <level>` 新建文档\n2. `doc-gov bind <doc-id> <code-glob>` 关联代码\n3. `doc-gov check` 跑门禁\n4. `doc-gov status` 看状态\n\n## 内置 type 列表\n\n- business-arch / tech-arch / plan / spec / api / decision / retrospective / changelog\n\n详见 [SKILL.md](../../SKILL.md)。\n",
                chrono::Local::now().format("%Y-%m-%d")
            ),
        )?;
    }
    // 6. 成功提示
    println!("{}", "✓ doc-gov init 完成".green().bold());
    println!("  生成:");
    println!("    {}", doc_gov_dir.display());
    println!("    {}", project_root.join("docs").display());
    println!("  配置: {}", config_dest.display());
    if with_templates {
        println!("  (with-templates 选项将在 step 5 实现)");
    }
    println!();
    println!("下一步:");
    println!("  1. 编辑 {}", config_dest.display());
    println!("  2. doc-gov new <id> --type spec --level L3");
    println!("  3. doc-gov install-hook");

    // v0.1.2: 写 init 事件
    let _ = crate::events::append(project_root, &crate::events::Event::Init {
        ts: chrono::Utc::now(),
        actor: "AI".to_string(),
    });

    Ok(())
}

/// 内部 helper：给 init 之后手动添加的入口
pub fn add_entry_to_index(
    project_root: &Path,
    entry: DocEntry,
) -> Result<()> {
    let mut idx = DocIndex::load(project_root)?;
    idx.upsert(entry);
    idx.save(project_root)?;
    Ok(())
}
