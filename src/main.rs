use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

mod commands;
mod config;
mod index;

#[derive(Parser, Debug)]
#[command(name = "doc-gov")]
#[command(version = "0.1.0")]
#[command(about = "文档维护体系 CLI — 5 支柱 + 4 门禁 + 二维分形 (L 层级 × T 类型)",
          long_about = None)]
struct Cli {
    /// 项目根目录（默认当前目录）
    #[arg(long, default_value = ".")]
    project_root: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// 初始化：生成 .doc-gov/ + docs/ + index.json
    Init {
        /// 最小化模式：跳过 README 生成
        #[arg(long)]
        minimal: bool,

        /// 同时复制内置模板到项目（v0.1 占位）
        #[arg(long)]
        with_templates: bool,
    },

    /// 新建文档（v0.1 占位，step 6 实现完整功能）
    New {
        /// 文档 ID（kebab-case）
        id: String,

        /// 文档类型
        #[arg(long)]
        r#type: String,

        /// 文档层级 (L0/L1/L2/L3)
        #[arg(long)]
        level: String,
    },

    /// 状态机可视化
    Status {
        /// 分组方式
        #[arg(long, default_value = "none")]
        group_by: String,

        /// 输出格式
        #[arg(long, default_value = "table")]
        format: String,
    },

    /// 文档↔代码绑定（v0.1 占位，step 6 实现）
    Bind {
        doc_id: String,
        code_glob: String,
    },

    /// 跑 G1+G3+G4 门禁（v0.1 占位，step 7 实现）
    Check {
        #[arg(long)]
        staged_only: bool,
        #[arg(long, default_value = "block")]
        fail_on: String,
    },

    /// 4 门禁全跑（v0.1 占位，step 7 实现）
    Audit {
        #[arg(long, default_value = "all")]
        level: String,
        #[arg(long, default_value = "text")]
        format: String,
    },

    /// 文档 vs 代码 diff（v0.1 占位，step 6 实现）
    Diff {
        doc_id: String,
    },

    /// 类型管理（v0.1 占位，step 6 实现）
    Type {
        #[command(subcommand)]
        action: TypeAction,
    },

    /// 装 pre-commit hook（v0.1 占位，step 8 实现）
    InstallHook,
}

#[derive(Subcommand, Debug)]
enum TypeAction {
    List,
    Add { name: String },
    Remove { name: String },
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
            println!("doc-gov new (占位): id={} type={} level={} — 完整功能在 step 6 实现", id, r#type, level);
        }
        Commands::Status { group_by, format } => {
            commands::status::run(&project_root, commands::status::GroupBy::parse(&group_by), &format)?;
        }
        Commands::Bind { doc_id, code_glob } => {
            println!("doc-gov bind (占位): doc_id={} code_glob={} — 完整功能在 step 6 实现", doc_id, code_glob);
        }
        Commands::Check { staged_only, fail_on } => {
            println!("doc-gov check (占位): staged_only={} fail_on={} — 完整功能在 step 7 实现", staged_only, fail_on);
        }
        Commands::Audit { level, format } => {
            println!("doc-gov audit (占位): level={} format={} — 完整功能在 step 7 实现", level, format);
        }
        Commands::Diff { doc_id } => {
            println!("doc-gov diff (占位): doc_id={} — 完整功能在 step 6 实现", doc_id);
        }
        Commands::Type { action } => {
            println!("doc-gov type (占位): action={:?} — 完整功能在 step 6 实现", action);
        }
        Commands::InstallHook => {
            println!("doc-gov install-hook (占位): 完整功能在 step 8 实现");
        }
    }

    Ok(())
}
