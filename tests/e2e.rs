//! E2E tests for doc-gov CLI
//!
//! 测试链路: init → new → bind → check → audit → status → diff
//! 3 步负向测试 (v5.7.0): 合规 / 违规 / 修后
//!
//! 编译方式: cargo test --release

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use tempfile::TempDir;

fn doc_gov_bin() -> PathBuf {
    // cargo test 跑时 test binary 在 target/release/deps/，主 binary 在 target/release/
    let mut path = std::env::current_exe().expect("current_exe");
    // 上溯 deps/ → release/
    path.pop();
    // 此时可能在 target/release/deps/，再 pop 一次到 target/release/
    if path.ends_with("deps") {
        path.pop();
    }
    let exe_name = if cfg!(windows) { "doc-gov.exe" } else { "doc-gov" };
    path.push(exe_name);
    path
}

fn run_doc_gov(cwd: &std::path::Path, args: &[&str]) -> std::process::Output {
    Command::new(doc_gov_bin())
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("failed to run doc-gov")
}

fn setup_git_repo(cwd: &std::path::Path) {
    Command::new("git").arg("init").arg("-q").arg("-b").arg("main").arg(cwd).output().unwrap();
    Command::new("git").arg("-C").arg(cwd).args(["config", "user.email", "t@t.com"]).output().unwrap();
    Command::new("git").arg("-C").arg(cwd).args(["config", "user.name", "test"]).output().unwrap();
}

#[test]
fn test_01_init_compliance() {
    let tmp = TempDir::new().unwrap();
    let out = run_doc_gov(tmp.path(), &["init", "--minimal"]);
    assert!(out.status.success(), "init should succeed: stderr={}", String::from_utf8_lossy(&out.stderr));

    // 验证文件生成
    assert!(tmp.path().join(".doc-gov").join("index.json").exists());
    assert!(tmp.path().join(".doc-gov").join("config.toml").exists());
    for level in &["l0", "l1", "l2", "l3"] {
        assert!(tmp.path().join("docs").join(level).exists(), "docs/{level} should exist");
    }
}

#[test]
fn test_02_init_violation_duplicate() {
    let tmp = TempDir::new().unwrap();
    let out1 = run_doc_gov(tmp.path(), &["init", "--minimal"]);
    assert!(out1.status.success());

    // 重复 init → 应失败 (G1 SSoT 拦截)
    let out2 = run_doc_gov(tmp.path(), &["init", "--minimal"]);
    assert!(!out2.status.success(), "duplicate init should fail");
    let stderr = String::from_utf8_lossy(&out2.stderr);
    assert!(stderr.contains("index.json"), "error msg should mention index.json: {stderr}");
}

#[test]
fn test_03_init_violation_recovery() {
    let tmp = TempDir::new().unwrap();
    let out1 = run_doc_gov(tmp.path(), &["init", "--minimal"]);
    assert!(out1.status.success());

    // 修后：删除 .doc-gov/，再 init 应成功
    fs::remove_dir_all(tmp.path().join(".doc-gov")).unwrap();
    let out2 = run_doc_gov(tmp.path(), &["init", "--minimal"]);
    assert!(out2.status.success(), "recovered init should succeed: stderr={}", String::from_utf8_lossy(&out2.stderr));
}

#[test]
fn test_10_new_compliance() {
    let tmp = TempDir::new().unwrap();
    let out = run_doc_gov(tmp.path(), &["init", "--minimal"]);
    assert!(out.status.success());

    // new L3 spec
    let out = run_doc_gov(tmp.path(), &["new", "withdraw", "--type", "spec", "--level", "L3"]);
    assert!(out.status.success(), "new should succeed: stderr={}", String::from_utf8_lossy(&out.stderr));

    // 验证文件 + index.json 登记
    let doc_path = tmp.path().join("docs/l3/withdraw.md");
    assert!(doc_path.exists(), "docs/l3/withdraw.md should exist");

    let idx_content = fs::read_to_string(tmp.path().join(".doc-gov/index.json")).unwrap();
    assert!(idx_content.contains("\"id\": \"withdraw\""));
    assert!(idx_content.contains("\"type\": \"spec\""));
    assert!(idx_content.contains("\"level\": \"L3\""));
}

#[test]
fn test_11_new_violation_invalid_type() {
    let tmp = TempDir::new().unwrap();
    run_doc_gov(tmp.path(), &["init", "--minimal"]);

    let out = run_doc_gov(tmp.path(), &["new", "foo", "--type", "nonexistent", "--level", "L3"]);
    assert!(!out.status.success(), "invalid type should fail");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("不存在的 type") || stderr.contains("nonexistent"));
}

#[test]
fn test_12_new_violation_invalid_level() {
    let tmp = TempDir::new().unwrap();
    run_doc_gov(tmp.path(), &["init", "--minimal"]);

    let out = run_doc_gov(tmp.path(), &["new", "foo", "--type", "spec", "--level", "L9"]);
    assert!(!out.status.success(), "invalid level should fail");
}

#[test]
fn test_13_new_violation_duplicate_id() {
    let tmp = TempDir::new().unwrap();
    run_doc_gov(tmp.path(), &["init", "--minimal"]);

    let out1 = run_doc_gov(tmp.path(), &["new", "withdraw", "--type", "spec", "--level", "L3"]);
    assert!(out1.status.success());

    let out2 = run_doc_gov(tmp.path(), &["new", "withdraw", "--type", "spec", "--level", "L3"]);
    assert!(!out2.status.success(), "duplicate id should fail");
    let stderr = String::from_utf8_lossy(&out2.stderr);
    assert!(stderr.contains("已存在"));
}

#[test]
fn test_20_bind_compliance() {
    let tmp = TempDir::new().unwrap();
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "withdraw", "--type", "spec", "--level", "L3"]);

    let out = run_doc_gov(tmp.path(), &["bind", "withdraw", "src/payment/**/*.py"]);
    assert!(out.status.success(), "bind should succeed");

    // 验证 binding 文件 + index.json
    assert!(tmp.path().join(".doc-gov/bindings/withdraw.toml").exists());
    let idx = fs::read_to_string(tmp.path().join(".doc-gov/index.json")).unwrap();
    assert!(idx.contains("src/payment/**/*.py"));
}

#[test]
fn test_21_bind_duplicate_skip() {
    let tmp = TempDir::new().unwrap();
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "withdraw", "--type", "spec", "--level", "L3"]);

    run_doc_gov(tmp.path(), &["bind", "withdraw", "src/payment/**/*.py"]);
    // 重复 bind → 跳过 (不报错)
    let out = run_doc_gov(tmp.path(), &["bind", "withdraw", "src/payment/**/*.py"]);
    assert!(out.status.success(), "duplicate bind should not error");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("已绑定") || stdout.contains("跳过"));
}

#[test]
fn test_30_status_empty() {
    let tmp = TempDir::new().unwrap();
    run_doc_gov(tmp.path(), &["init", "--minimal"]);

    let out = run_doc_gov(tmp.path(), &["status"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("尚未登记") || stdout.contains("总计: 0"));
}

#[test]
fn test_31_status_with_docs() {
    let tmp = TempDir::new().unwrap();
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "withdraw", "--type", "spec", "--level", "L3"]);
    run_doc_gov(tmp.path(), &["new", "deposit", "--type", "api", "--level", "L2"]);

    let out = run_doc_gov(tmp.path(), &["status"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("withdraw"));
    assert!(stdout.contains("deposit"));
    assert!(stdout.contains("总计: 2"));
}

#[test]
fn test_40_audit_all_pass() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "withdraw", "--type", "spec", "--level", "L3"]);

    // 提交让 .doc-gov/ 和 docs/l3/withdraw.md 进入 git
    Command::new("git").arg("-C").arg(tmp.path()).args(["add", "-A"]).output().unwrap();
    Command::new("git").arg("-C").arg(tmp.path()).args(["commit", "-q", "-m", "init"]).output().unwrap();

    let out = run_doc_gov(tmp.path(), &["audit"]);
    assert!(out.status.success(), "clean audit should pass: stderr={}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("G1 SSoT"), "should show G1 gate");
    assert!(stdout.contains("G2 原子化"), "should show G2 gate");
    assert!(stdout.contains("G3"), "should show G3 gate");
    assert!(stdout.contains("G4"), "should show G4 gate");
    assert!(stdout.contains("✓ 审计通过") || stdout.contains("PASS"));
}

#[test]
fn test_41_audit_g4_violation() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "withdraw", "--type", "spec", "--level", "L3"]);

    Command::new("git").arg("-C").arg(tmp.path()).args(["add", "-A"]).output().unwrap();
    Command::new("git").arg("-C").arg(tmp.path()).args(["commit", "-q", "-m", "init"]).output().unwrap();

    // 构造 G4 违规：把 last_commit 改成 200 天前
    let idx_path = tmp.path().join(".doc-gov/index.json");
    let mut idx: serde_json::Value = serde_json::from_str(&fs::read_to_string(&idx_path).unwrap()).unwrap();
    let old_date = chrono::Local::now().date_naive() - chrono::Duration::days(200);
    idx["docs"][0]["last_commit"] = serde_json::Value::String(old_date.to_string());
    idx["docs"][0]["state"] = serde_json::Value::String("active".to_string());
    fs::write(&idx_path, serde_json::to_string_pretty(&idx).unwrap()).unwrap();

    let out = run_doc_gov(tmp.path(), &["audit"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    // G4 应报告过期 (lifespan=90d, age=200d)
    assert!(stdout.contains("G4 生命周期"), "should show G4 gate");
    assert!(stdout.contains("WARN") || stdout.contains("FAIL"), "G4 should report violation: {stdout}");
    assert!(stdout.contains("withdraw"));
}

#[test]
fn test_42_audit_g1_violation() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "withdraw", "--type", "spec", "--level", "L3"]);

    Command::new("git").arg("-C").arg(tmp.path()).args(["add", "-A"]).output().unwrap();
    Command::new("git").arg("-C").arg(tmp.path()).args(["commit", "-q", "-m", "init"]).output().unwrap();

    // 构造 G1 违规：复制一份 entry
    let idx_path = tmp.path().join(".doc-gov/index.json");
    let mut idx: serde_json::Value = serde_json::from_str(&fs::read_to_string(&idx_path).unwrap()).unwrap();
    let first = idx["docs"][0].clone();
    if let Some(arr) = idx["docs"].as_array_mut() {
        arr.push(first);
    }
    fs::write(&idx_path, serde_json::to_string_pretty(&idx).unwrap()).unwrap();

    let out = run_doc_gov(tmp.path(), &["audit"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("FAIL") && stdout.contains("重复"), "G1 should report duplicate ID");
}

#[test]
fn test_50_audit_json_format() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);

    Command::new("git").arg("-C").arg(tmp.path()).args(["add", "-A"]).output().unwrap();
    Command::new("git").arg("-C").arg(tmp.path()).args(["commit", "-q", "-m", "init"]).output().unwrap();

    let out = run_doc_gov(tmp.path(), &["audit", "--format", "json"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"g1_ssot\""));
    assert!(stdout.contains("\"g2_atomic\""));
    assert!(stdout.contains("\"g3_sync\""));
    assert!(stdout.contains("\"g4_lifecycle\""));
}

#[test]
fn test_51_audit_md_format() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);

    Command::new("git").arg("-C").arg(tmp.path()).args(["add", "-A"]).output().unwrap();
    Command::new("git").arg("-C").arg(tmp.path()).args(["commit", "-q", "-m", "init"]).output().unwrap();

    let out = run_doc_gov(tmp.path(), &["audit", "--format", "md"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("# doc-gov audit 报告"));
    assert!(stdout.contains("| G1 SSoT |"));
    assert!(stdout.contains("| G2 原子化 |"));
}

#[test]
fn test_60_type_list() {
    let tmp = TempDir::new().unwrap();
    run_doc_gov(tmp.path(), &["init", "--minimal"]);

    let out = run_doc_gov(tmp.path(), &["type", "list"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    // 8 内置 type 应全列出
    for ty in &["business-arch", "tech-arch", "plan", "spec", "api", "decision", "retrospective", "changelog"] {
        assert!(stdout.contains(ty), "type list should include {ty}");
    }
    assert!(stdout.contains("plan") && stdout.contains("yes") || stdout.contains("signoff"));
}

#[test]
fn test_70_install_hook_no_git() {
    let tmp = TempDir::new().unwrap();
    run_doc_gov(tmp.path(), &["init", "--minimal"]);

    // 无 git 仓库 → 应失败
    let out = run_doc_gov(tmp.path(), &["install-hook"]);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("不是 git 仓库") || stderr.contains("git"));
}

#[test]
fn test_71_install_hook_compliance() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);

    let out = run_doc_gov(tmp.path(), &["install-hook"]);
    assert!(out.status.success(), "install-hook should succeed: stderr={}", String::from_utf8_lossy(&out.stderr));
    assert!(tmp.path().join(".git/hooks/pre-commit").exists());
}

#[test]
fn test_72_install_hook_duplicate() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["install-hook"]);

    let out = run_doc_gov(tmp.path(), &["install-hook"]);
    assert!(!out.status.success(), "duplicate install should fail");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("已存在"));
}

#[test]
fn test_80_full_workflow() {
    // 完整流程测试: init → new → bind → check → audit → status → diff
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());

    let out = run_doc_gov(tmp.path(), &["init", "--minimal"]);
    assert!(out.status.success());

    let out = run_doc_gov(tmp.path(), &["new", "withdraw", "--type", "spec", "--level", "L3"]);
    assert!(out.status.success());

    let out = run_doc_gov(tmp.path(), &["new", "main", "--type", "business-arch", "--level", "L1"]);
    assert!(out.status.success());

    let out = run_doc_gov(tmp.path(), &["bind", "withdraw", "src/**/*.py"]);
    assert!(out.status.success());

    let out = run_doc_gov(tmp.path(), &["status"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("总计: 2"));

    // 提交让 docs 进入 git
    Command::new("git").arg("-C").arg(tmp.path()).args(["add", "-A"]).output().unwrap();
    Command::new("git").arg("-C").arg(tmp.path()).args(["commit", "-q", "-m", "add docs"]).output().unwrap();

    let out = run_doc_gov(tmp.path(), &["check"]);
    assert!(out.status.success(), "check should pass: stderr={}", String::from_utf8_lossy(&out.stderr));

    let out = run_doc_gov(tmp.path(), &["audit"]);
    assert!(out.status.success(), "audit should pass: stderr={}", String::from_utf8_lossy(&out.stderr));

    let out = run_doc_gov(tmp.path(), &["diff", "withdraw"]);
    assert!(out.status.success(), "diff should succeed: stderr={}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("withdraw"));
    assert!(stdout.contains("src/**/*.py"));
}

// =================================================================
// v0.1.1 lint/fix 测试
// =================================================================

#[test]
fn test_90_lint_empty() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);

    // 干净空项目 → lint exit 0
    let out = run_doc_gov(tmp.path(), &["lint"]);
    assert!(out.status.success(), "empty lint should pass: stderr={}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn test_91_lint_clean_with_valid_doc() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    // 创建合规 doc
    let out = run_doc_gov(tmp.path(), &["new", "L3-spec-test-myfeat", "--type", "spec", "--level", "L3"]);
    assert!(out.status.success(), "new with valid id should succeed: stderr={}", String::from_utf8_lossy(&out.stderr));

    // lint 应有 A1 naming PASS
    let out = run_doc_gov(tmp.path(), &["lint"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("A1") || stdout.contains("naming"));
}

#[test]
fn test_92_lint_type_violation() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "my-feat", "--type", "spec", "--level", "L3"]);

    // 制造 type 违规
    let idx_path = tmp.path().join(".doc-gov/index.json");
    let mut idx: serde_json::Value = serde_json::from_str(&fs::read_to_string(&idx_path).unwrap()).unwrap();
    idx["docs"][0]["type"] = serde_json::Value::String("specs".to_string());
    fs::write(&idx_path, serde_json::to_string_pretty(&idx).unwrap()).unwrap();

    // lint 应捕获
    let out = run_doc_gov(tmp.path(), &["lint", "--check", "type-valid"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("FAIL") || stdout.contains("error"), "should detect type violation");
    assert!(stdout.contains("specs"));
    assert!(stdout.contains("spec") && stdout.contains("你可能想"));  // 拼写提示
}

#[test]
fn test_93_lint_level_violation() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "my-feat", "--type", "spec", "--level", "L3"]);

    let idx_path = tmp.path().join(".doc-gov/index.json");
    let mut idx: serde_json::Value = serde_json::from_str(&fs::read_to_string(&idx_path).unwrap()).unwrap();
    idx["docs"][0]["level"] = serde_json::Value::String("L9".to_string());
    fs::write(&idx_path, serde_json::to_string_pretty(&idx).unwrap()).unwrap();

    let out = run_doc_gov(tmp.path(), &["lint", "--check", "level-valid"]);
    assert!(!out.status.success(), "level L9 should fail lint");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("L9"));
}

#[test]
fn test_94_lint_date_violation() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "my-feat", "--type", "spec", "--level", "L3"]);

    let idx_path = tmp.path().join(".doc-gov/index.json");
    let mut idx: serde_json::Value = serde_json::from_str(&fs::read_to_string(&idx_path).unwrap()).unwrap();
    idx["docs"][0]["last_commit"] = serde_json::Value::String("2026/06/06".to_string());  // 错格式
    fs::write(&idx_path, serde_json::to_string_pretty(&idx).unwrap()).unwrap();

    let out = run_doc_gov(tmp.path(), &["lint", "--check", "last-commit"]);
    assert!(!out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("2026/06/06") || stdout.contains("YYYY-MM-DD"));
}

#[test]
fn test_95_lint_file_missing() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "my-feat", "--type", "spec", "--level", "L3"]);
    // 删除文件但 index 仍登记
    fs::remove_file(tmp.path().join("docs/l3/my-feat.md")).unwrap();

    let out = run_doc_gov(tmp.path(), &["lint", "--check", "file-exists"]);
    assert!(!out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("不存在") || stdout.contains("missing"));
}

#[test]
fn test_96_lint_naming_violation() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "my-feat", "--type", "spec", "--level", "L3"]);

    let out = run_doc_gov(tmp.path(), &["lint", "--check", "naming"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("FAIL") || stdout.contains("error"));
    assert!(stdout.contains("my-feat"));
    assert!(stdout.contains("不符合规范") || stdout.contains("L{0-3}"));
}

#[test]
fn test_97_fix_dryrun_no_change() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "my-feat", "--type", "spec", "--level", "L3"]);

    let idx_path = tmp.path().join(".doc-gov/index.json");
    let original = fs::read_to_string(&idx_path).unwrap();
    let mut idx: serde_json::Value = serde_json::from_str(&original).unwrap();
    idx["docs"][0]["type"] = serde_json::Value::String("specs".to_string());
    idx["docs"][0]["level"] = serde_json::Value::String("L9".to_string());
    idx["docs"][0]["last_commit"] = serde_json::Value::String("2026/06/06".to_string());
    fs::write(&idx_path, serde_json::to_string_pretty(&idx).unwrap()).unwrap();

    // dry-run (默认)
    let out = run_doc_gov(tmp.path(), &["fix"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("DRY-RUN"));

    // 验证文件未变
    let after = fs::read_to_string(&idx_path).unwrap();
    assert!(after.contains("specs"), "dry-run should not modify type");
    assert!(after.contains("L9"), "dry-run should not modify level");
}

#[test]
fn test_98_fix_confirm_actually_changes() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "my-feat", "--type", "spec", "--level", "L3"]);

    let idx_path = tmp.path().join(".doc-gov/index.json");
    let mut idx: serde_json::Value = serde_json::from_str(&fs::read_to_string(&idx_path).unwrap()).unwrap();
    idx["docs"][0]["type"] = serde_json::Value::String("specs".to_string());
    idx["docs"][0]["level"] = serde_json::Value::String("L9".to_string());
    idx["docs"][0]["state"] = serde_json::Value::String("weird".to_string());
    idx["docs"][0]["last_commit"] = serde_json::Value::String("2026/06/06".to_string());
    fs::write(&idx_path, serde_json::to_string_pretty(&idx).unwrap()).unwrap();

    // confirm
    let out = run_doc_gov(tmp.path(), &["fix", "--confirm"]);
    assert!(out.status.success(), "fix --confirm should succeed: stderr={}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("已应用"));

    // 验证文件真改
    let after = fs::read_to_string(&idx_path).unwrap();
    assert!(after.contains("\"type\": \"spec\""), "type should be fixed");
    assert!(after.contains("\"level\": \"L3\""), "level should be a valid one (B10 inferred from path): {after}");
    assert!(after.contains("\"state\": \"draft\""), "state should fall back to draft");
    assert!(after.contains("\"last_commit\": \"2026-06-06\""), "date should be normalized");
}

#[test]
fn test_99_full_workflow_with_lint_fix() {
    // init → new → 制造违规 → lint (失败) → fix (修复) → lint (通过)
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "my-feat", "--type", "spec", "--level", "L3"]);

    let idx_path = tmp.path().join(".doc-gov/index.json");
    let mut idx: serde_json::Value = serde_json::from_str(&fs::read_to_string(&idx_path).unwrap()).unwrap();
    idx["docs"][0]["type"] = serde_json::Value::String("specs".to_string());
    idx["docs"][0]["level"] = serde_json::Value::String("L9".to_string());
    fs::write(&idx_path, serde_json::to_string_pretty(&idx).unwrap()).unwrap();

    // lint 失败
    let out = run_doc_gov(tmp.path(), &["lint"]);
    assert!(!out.status.success(), "should fail lint with violations");

    // fix
    let out = run_doc_gov(tmp.path(), &["fix", "--confirm"]);
    assert!(out.status.success());

    // lint 再跑（type/level 已修，但 A1 naming 和 B9 orphan 仍在）
    let out = run_doc_gov(tmp.path(), &["lint", "--check", "type-valid"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    // type-valid 现在应 PASS (type 修回 spec)
    assert!(stdout.contains("OK") || stdout.contains("PASS"), "type-valid should now pass: {stdout}");

    let out = run_doc_gov(tmp.path(), &["lint", "--check", "level-valid"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    // level-valid 现在应 PASS (level 修回 L2)
    assert!(stdout.contains("OK") || stdout.contains("PASS"), "level-valid should now pass: {stdout}");
}

// =================================================================
// v0.1.2 events / log / context 测试
// =================================================================

#[test]
fn test_a0_log_empty() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);

    let out = run_doc_gov(tmp.path(), &["log"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    // log 在 init 后会有 1 条 init 事件
    assert!(stdout.contains("init") || stdout.contains("暂无"), "log should show init event or be empty");
}

#[test]
fn test_a1_events_written_by_init_new_bind() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "L2-spec-test-feat", "--type", "spec", "--level", "L2"]);
    run_doc_gov(tmp.path(), &["bind", "L2-spec-test-feat", "src/**/*.py"]);

    let events_path = tmp.path().join(".doc-gov/events.jsonl");
    assert!(events_path.exists(), "events.jsonl should exist");

    let content = fs::read_to_string(&events_path).unwrap();
    assert!(content.contains("\"event\":\"init\""), "should have init event");
    assert!(content.contains("\"event\":\"doc_created\""), "should have doc_created event");
    assert!(content.contains("\"event\":\"doc_bound\""), "should have doc_bound event");
    assert!(content.contains("L2-spec-test-feat"));
}

#[test]
fn test_a2_log_filter_by_type() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "L2-spec-test-feat", "--type", "spec", "--level", "L2"]);

    let out = run_doc_gov(tmp.path(), &["log", "--type", "doc_created"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("doc_created"));
    assert!(!stdout.contains("init"), "should not show init events");
}

#[test]
fn test_a3_log_filter_by_doc() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "L2-spec-test-feat", "--type", "spec", "--level", "L2"]);

    let out = run_doc_gov(tmp.path(), &["log", "--doc", "L2-spec-test-feat"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("L2-spec-test-feat"));
}

#[test]
fn test_a4_log_json_format() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);

    let out = run_doc_gov(tmp.path(), &["log", "--format", "json"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"event\":\"init\""), "should be valid JSON with event field");
}

#[test]
fn test_a5_index_schema_v2() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);

    let idx_path = tmp.path().join(".doc-gov/index.json");
    let content = fs::read_to_string(&idx_path).unwrap();
    // v0.1.2 应该是 version=2
    assert!(content.contains("\"version\": \"2\""), "should be v2 schema");
    assert!(content.contains("\"modules\""));
    assert!(content.contains("\"by_code_pattern\""));
}

#[test]
fn test_a6_modules_auto_aggregate() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);

    // 加 2 个 payment 文档 + 1 个 auth 文档
    run_doc_gov(tmp.path(), &["new", "L1-arch-payment-overview", "--type", "business-arch", "--level", "L1"]);
    run_doc_gov(tmp.path(), &["new", "L2-spec-payment-withdraw", "--type", "spec", "--level", "L2"]);
    run_doc_gov(tmp.path(), &["new", "L3-api-auth-login", "--type", "api", "--level", "L3"]);

    let idx_path = tmp.path().join(".doc-gov/index.json");
    let idx: serde_json::Value = serde_json::from_str(&fs::read_to_string(&idx_path).unwrap()).unwrap();

    let modules = &idx["modules"];
    assert!(modules["payment"].is_object(), "payment module should exist");
    assert_eq!(modules["payment"]["docs"].as_array().unwrap().len(), 2, "payment should have 2 docs");
    assert!(modules["auth"].is_object(), "auth module should exist");
    assert_eq!(modules["auth"]["docs"].as_array().unwrap().len(), 1, "auth should have 1 doc");
}

#[test]
fn test_a7_by_code_pattern_reverse_index() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "L2-spec-payment-withdraw", "--type", "spec", "--level", "L2"]);
    run_doc_gov(tmp.path(), &["bind", "L2-spec-payment-withdraw", "src/payment/**/*.py"]);

    let idx_path = tmp.path().join(".doc-gov/index.json");
    let idx: serde_json::Value = serde_json::from_str(&fs::read_to_string(&idx_path).unwrap()).unwrap();
    let by_code = &idx["by_code_pattern"];
    assert!(by_code["src/payment/**/*.py"].is_array(), "by_code_pattern entry should exist");
    assert_eq!(by_code["src/payment/**/*.py"][0].as_str().unwrap(), "L2-spec-payment-withdraw");
}

#[test]
fn test_a8_context_no_modules() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);

    // 0 文档 → 无 module
    let out = run_doc_gov(tmp.path(), &["context"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("无 module") || stdout.contains("无文档"));
}

#[test]
fn test_a9_context_with_module() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "L2-spec-payment-withdraw", "--type", "spec", "--level", "L2"]);

    let out = run_doc_gov(tmp.path(), &["context", "payment"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("AI 接手包"));
    assert!(stdout.contains("# 模块: payment"));
    assert!(stdout.contains("L2-spec-payment-withdraw"));
    assert!(stdout.contains("核心文档"));
    assert!(stdout.contains("AI 任务建议"));
}

#[test]
fn test_b0_context_module_not_found() {
    let tmp = TempDir::new().unwrap();
    setup_git_repo(tmp.path());
    run_doc_gov(tmp.path(), &["init", "--minimal"]);
    run_doc_gov(tmp.path(), &["new", "L2-spec-payment-withdraw", "--type", "spec", "--level", "L2"]);

    let out = run_doc_gov(tmp.path(), &["context", "nonexistent"]);
    assert!(!out.status.success(), "unknown module should fail");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("不存在"));
}

#[test]
fn test_b1_v1_to_v2_compat() {
    // 旧 v1 schema (无 modules 字段) 应能自动加载并升级到 v2
    let tmp = TempDir::new().unwrap();
    fs::create_dir_all(tmp.path().join(".doc-gov")).unwrap();
    let v1_content = r#"{
  "version": "1",
  "docs": [
    {
      "id": "L1-arch-payment-old",
      "type": "business-arch",
      "level": "L1",
      "canonical": "docs/l1/L1-arch-payment-old.md",
      "state": "active",
      "natural_lifespan": "180d",
      "last_commit": "2026-06-06",
      "related_code": []
    }
  ]
}"#;
    fs::write(tmp.path().join(".doc-gov/index.json"), v1_content).unwrap();

    // 触发 load (通过 status 命令)
    let out = run_doc_gov(tmp.path(), &["status"]);
    assert!(out.status.success(), "v1 should still load: stderr={}", String::from_utf8_lossy(&out.stderr));

    // 验证 v1 仍能 load 并 rebuild_views 后正常工作
    let out = run_doc_gov(tmp.path(), &["status"]);
    assert!(out.status.success(), "v1 should still load: stderr={}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("L1-arch-payment-old") || stdout.contains("总计: 1"),
            "v1 docs should be visible in status: {stdout}");
}
