use std::path::Path;

use anyhow::{Context, Result};
use chrono::Local;
use colored::*;

use crate::config::Config;
use crate::index::{DocEntry, DocIndex};

/// doc-gov new <id> --type <type> --level <level>
/// 按 type×level 选模板，复制到 docs/{level}/{id}.md，注册到 index.json
pub fn run(project_root: &Path, id: &str, doc_type: &str, level: &str) -> Result<()> {
    // 加载配置
    let config = Config::load_with_fallback(project_root)
        .with_context(|| "加载配置失败")?;

    // 1. 验证 type 存在
    let type_config = config.types.get(doc_type)
        .ok_or_else(|| anyhow::anyhow!(
            "{}: 不存在的 type '{doc_type}'\n  内置 type: business-arch / tech-arch / plan / spec / api / decision / retrospective / changelog\n  列出: doc-gov type list",
            "错误".red().bold()
        ))?
        .clone();

    // 2. 验证 level 格式
    let level_lower = level.to_lowercase();
    if !["l0", "l1", "l2", "l3"].contains(&level_lower.as_str()) {
        anyhow::bail!("错误: level 必须是 L0/L1/L2/L3 之一，收到 '{level}'");
    }

    // 3. 目标路径
    let canonical = project_root.join("docs").join(&level_lower).join(format!("{id}.md"));
    if canonical.exists() {
        anyhow::bail!("错误: 文档已存在: {}", canonical.display());
    }

    // 4. 加载模板（编译期嵌入，与 cwd 无关）
    let template_content = load_embedded_template(&level_lower, doc_type)
        .ok_or_else(|| anyhow::anyhow!(
            "错误: 模板 ({level_lower}, {doc_type}) 不存在\n  \
             支持的 (level, type) 组合详见 SKILL.md § 5.2 二维矩阵"
        ))?;

    // 5. 简单变量替换
    let today = Local::now().format("%Y-%m-%d").to_string();
    let content = template_content
        .replace("{project_name}", id)
        .replace("{module_name}", id)
        .replace("{feature_name}", id)
        .replace("{date}", &today)
        .replace("{related_code_count}", "0")
        .replace("{author}", "<author>");

    // 6. 创建父目录 + 写文件
    if let Some(parent) = canonical.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&canonical, content)
        .with_context(|| format!("写入 {} 失败", canonical.display()))?;

    // 7. 注册到 index.json
    let entry = DocEntry {
        id: id.to_string(),
        doc_type: doc_type.to_string(),
        level: level.to_uppercase(),
        canonical: format!("docs/{level_lower}/{id}.md"),
        state: "draft".to_string(),
        natural_lifespan: type_config.natural_lifespan.clone(),
        last_commit: today.clone(),
        related_code: vec![],
        related_docs: vec![],
    };

    let mut idx = DocIndex::load(project_root)?;
    idx.upsert(entry);
    idx.save(project_root)?;

    // 8. 成功提示
    println!("{}", "✓ 文档创建成功".green().bold());
    println!("  ID:       {id}");
    println!("  Type:     {doc_type}");
    println!("  Level:    {level}");
    println!("  Path:     {}", canonical.display());
    println!("  Lifespan: {}", type_config.natural_lifespan);
    println!();
    println!("下一步:");
    println!("  1. 编辑文档内容");
    println!("  2. doc-gov bind {id} \"src/**/*.py\"  关联代码");
    println!("  3. git add . && git commit            触发 G3 同步门禁");

    // v0.1.2: 写 doc_created 事件
    let _ = crate::events::append(project_root, &crate::events::Event::DocCreated {
        ts: chrono::Utc::now(),
        doc_id: id.to_string(),
        doc_type: doc_type.to_string(),
        level: level.to_string(),
        actor: "AI".to_string(),
    });

    Ok(())
}

/// 编译期嵌入的模板查找
/// 二维矩阵: 16 个 (level, type) 组合
/// L1: 7 模板, L2: 6 模板, L3: 3 模板, L0: 0
fn load_embedded_template(level: &str, doc_type: &str) -> Option<&'static str> {
    match (level, doc_type) {
        // L1
        ("l1", "business-arch") => Some(include_str!("../../templates/L1/business-arch.md.template")),
        ("l1", "tech-arch") => Some(include_str!("../../templates/L1/tech-arch.md.template")),
        ("l1", "plan") => Some(include_str!("../../templates/L1/plan.md.template")),
        ("l1", "spec") => Some(include_str!("../../templates/L1/spec.md.template")),
        ("l1", "decision") => Some(include_str!("../../templates/L1/decision.md.template")),
        ("l1", "retrospective") => Some(include_str!("../../templates/L1/retrospective.md.template")),
        ("l1", "changelog") => Some(include_str!("../../templates/L1/changelog.md.template")),
        // L2
        ("l2", "tech-arch") => Some(include_str!("../../templates/L2/tech-arch.md.template")),
        ("l2", "plan") => Some(include_str!("../../templates/L2/plan.md.template")),
        ("l2", "spec") => Some(include_str!("../../templates/L2/spec.md.template")),
        ("l2", "api") => Some(include_str!("../../templates/L2/api.md.template")),
        ("l2", "decision") => Some(include_str!("../../templates/L2/decision.md.template")),
        ("l2", "retrospective") => Some(include_str!("../../templates/L2/retrospective.md.template")),
        // L3
        ("l3", "plan") => Some(include_str!("../../templates/L3/plan.md.template")),
        ("l3", "spec") => Some(include_str!("../../templates/L3/spec.md.template")),
        ("l3", "api") => Some(include_str!("../../templates/L3/api.md.template")),
        _ => None,
    }
}
