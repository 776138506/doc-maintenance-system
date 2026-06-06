use std::path::Path;

use anyhow::Result;
use colored::*;

use crate::config::Config;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TypeAction {
    List,
    Show,
    Add,
    Remove,
}

impl TypeAction {
    pub fn parse(s: &str) -> Self {
        match s {
            "list" => Self::List,
            "show" => Self::Show,
            "add" => Self::Add,
            "remove" | "rm" => Self::Remove,
            _ => Self::List,
        }
    }
}

pub fn run(
    project_root: &Path,
    action: TypeAction,
    name: Option<&str>,
) -> Result<()> {
    let config = Config::load_with_fallback(project_root)?;

    match action {
        TypeAction::List => {
            println!("{}", "文档 type 列表".cyan().bold());
            println!();
            println!("{:<22} {:<10} {:<10} {:<8} {}",
                     "name".bold(), "lifespan".bold(), "level".bold(),
                     "signoff".bold(), "description".bold());
            println!("{}", "-".repeat(96).dimmed());
            let mut types: Vec<_> = config.types.iter().collect();
            types.sort_by_key(|(k, _)| k.as_str());
            for (name, cfg) in types {
                let signoff = if cfg.force_human_signoff_on_skip {
                    "yes".red().bold().to_string()
                } else {
                    "no".dimmed().to_string()
                };
                println!("{:<22} {:<10} {:<10} {:<8} {}",
                         name.green(),
                         cfg.natural_lifespan,
                         cfg.default_level,
                         signoff,
                         cfg.description);
            }
            println!();
            println!("总计: {} 个 type", config.types.len());
            println!();
            println!("来源: 内置 (skill defaults.toml) + 项目级 (.doc-gov/config.toml) + 用户级 (~/.config/doc-gov/config.toml)");
        }
        TypeAction::Show => {
            let name = name.ok_or_else(|| anyhow::anyhow!("错误: show 需要 type 名"))?;
            let cfg = config.types.get(name)
                .ok_or_else(|| anyhow::anyhow!("错误: type '{name}' 不存在"))?;
            println!("{}: {}", "Type".cyan().bold(), name.green().bold());
            println!("  描述:      {}", cfg.description);
            println!("  生命周期:  {}", cfg.natural_lifespan);
            println!("  默认层级:  {}", cfg.default_level);
            println!("  模板:      {}", cfg.template);
            println!("  Gate 覆盖: {:?}", cfg.gate_overrides);
            println!("  强制签字:  {}", if cfg.force_human_signoff_on_skip { "yes".red() } else { "no".dimmed() });
        }
        TypeAction::Add => {
            anyhow::bail!(
                "错误: v0.1 type 锁死，v0.2 支持自定义\n  \
                 现可通过编辑项目级 .doc-gov/config.toml 加 [types.<name>] 段实现\n  \
                 详见: doc-gov type list"
            );
        }
        TypeAction::Remove => {
            anyhow::bail!(
                "错误: v0.1 type 锁死，v0.2 支持自定义\n  \
                 内置 type 不可删除"
            );
        }
    }
    Ok(())
}
