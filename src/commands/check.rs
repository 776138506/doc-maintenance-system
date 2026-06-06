use std::path::Path;

use anyhow::Result;

/// doc-gov check — 跑 G1+G3+G4 门禁（占位，step 7 实现完整逻辑）
pub fn run(project_root: &Path, _staged_only: bool, _fail_on: &str) -> Result<()> {
    println!("doc-gov check (step 6 占位): project_root={}", project_root.display());
    println!("完整门禁逻辑在 step 7 实现");
    Ok(())
}
