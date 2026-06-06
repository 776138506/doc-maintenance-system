use std::path::Path;

use anyhow::Result;

/// doc-gov audit — 4 门禁全跑（占位，step 7 实现完整逻辑）
pub fn run(project_root: &Path, _level: &str, _format: &str) -> Result<()> {
    println!("doc-gov audit (step 6 占位): project_root={}", project_root.display());
    println!("完整门禁逻辑在 step 7 实现");
    Ok(())
}
