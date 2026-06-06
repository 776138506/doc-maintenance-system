use std::path::Path;
use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

mod commands;
mod config;
mod events;
mod gates;
mod index;
mod lint;

#[derive(Parser, Debug)]
#[command(name = "doc-gov")]
#[command(version = "0.1.0")]
#[command(about = "文档维护体系 CLI — 5 支柱 + 4 门禁 + 二维分形 (L 层级 × T 类型)",
          long_about = None)]
struct Cli {
    #[arg(long, default_value = ".")]
    project_root: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// 初始化：生成 .doc-gov/ + docs/ + index.json
    Init {
        #[arg(long)]
        minimal: bool,
        #[arg(long)]
        with_templates: bool,
    },

    /// 新建文档（按 type×level 自动选模板）
    New {
        id: String,
        #[arg(long)]
        r#type: String,
        #[arg(long)]
        level: String,
    },

    /// 状态机可视化
    Status {
        #[arg(long, default_value = "none")]
        group_by: String,
        #[arg(long, default_value = "table")]
        format: String,
    },

    /// 文档↔代码绑定
    Bind {
        doc_id: String,
        code_glob: String,
    },

    /// 文档 vs 代码 diff
    Diff {
        doc_id: String,
    },

    /// 跑门禁
    Check {
        #[arg(long)]
        staged_only: bool,
        #[arg(long, default_value = "block")]
        fail_on: String,
    },

    /// 4 门禁全跑
    Audit {
        #[arg(long, default_value = "all")]
        level: String,
        #[arg(long, default_value = "text")]
        format: String,
    },

    /// 类型管理
    Type {
        #[arg(default_value = "list")]
        action: String,
        #[arg(default_value = "")]
        name: String,
    },

    /// 装 pre-commit hook
    InstallHook,

    /// 一致性检查
    Lint {
        /// 只跑某个 check (naming/canonical/type-valid/level-valid/state-valid/last-commit/file-exists/cross-ref/orphan-doc/orphan-file)
        #[arg(long)]
        check: Option<String>,
        /// 输出格式
        #[arg(long, default_value = "text")]
        format: String,
        /// 检测到违规时提示自动修复命令
        #[arg(long)]
        auto_fix_hint: bool,
    },

    /// 自动修一致性违规
    Fix {
        /// 实际修改（默认 dry-run）
        #[arg(long)]
        confirm: bool,
        /// 只修某个 check
        #[arg(long)]
        check: Option<String>,
        /// 输出格式
        #[arg(long, default_value = "text")]
        format: String,
    },

    /// 维护事件流
    Log {
        /// 只看某 doc 的事件
        #[arg(long)]
        doc: Option<String>,
        /// 只看某类型
        #[arg(long)]
        r#type: Option<String>,
        /// 时间过滤
        #[arg(long)]
        since: Option<String>,
        /// 输出格式
        #[arg(long, default_value = "text")]
        format: String,
        /// 限制条数
        #[arg(long, default_value = "20")]
        limit: usize,
    },

    /// AI 接手包 (按 module)
    Context {
        /// 模块名 (省略则列所有 modules)
        module: Option<String>,
        /// 输出格式
        #[arg(long, default_value = "text")]
        format: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let project_root = if cli.project_root == PathBuf::from(".") {
        std::env::current_dir()?
    } else {
        cli.project_root.canonicalize().unwrap_or(cli.project_root.clone())
    };

    match cli.command {
        Commands::Init { minimal, with_templates } => {
            commands::init::run(&project_root, minimal, with_templates)?;
        }
        Commands::New { id, r#type, level } => {
            commands::new_doc::run(&project_root, &id, &r#type, &level)?;
        }
        Commands::Status { group_by, format } => {
            commands::status::run(&project_root, commands::status::GroupBy::parse(&group_by), &format)?;
        }
        Commands::Bind { doc_id, code_glob } => {
            commands::bind::run(&project_root, &doc_id, &code_glob)?;
        }
        Commands::Diff { doc_id } => {
            commands::diff::run(&project_root, &doc_id)?;
        }
        Commands::Check { staged_only, fail_on } => {
            commands::check::run(&project_root, staged_only, &fail_on)?;
        }
        Commands::Audit { level, format } => {
            commands::audit::run(&project_root, &level, &format)?;
        }
        Commands::Type { action, name } => {
            let name_opt = if name.is_empty() { None } else { Some(name.as_str()) };
            commands::type_cmd::run(&project_root, commands::type_cmd::TypeAction::parse(&action), name_opt)?;
        }
        Commands::InstallHook => {
            commands::install_hook::run(&project_root)?;
        }
        Commands::Lint { check, format, auto_fix_hint } => {
            commands::lint::run(&project_root, check.as_deref(), &format, auto_fix_hint)?;
        }
        Commands::Fix { confirm, check, format } => {
            let action = if confirm {
                crate::commands::fix::FixAction::Confirm
            } else {
                crate::commands::fix::FixAction::DryRun
            };
            commands::fix::run(&project_root, check.as_deref(), action, &format)?;
        }
        Commands::Log { doc, r#type, since, format, limit } => {
            commands::log::run(&project_root, doc.as_deref(), r#type.as_deref(), since.as_deref(), &format, limit)?;
        }
        Commands::Context { module, format } => {
            commands::context::run(&project_root, module.as_deref(), &format)?;
        }
    }

    Ok(())
}
