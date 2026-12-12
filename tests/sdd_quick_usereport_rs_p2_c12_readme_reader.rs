//! Tests for spec `specs/features/quick-usereport-rs/spec.md` Phase 2, criterion 12.
//! GIVEN tests/readme_check.rs reading README.md via include_str! and a changed README.md
//! WHEN scripts/harness-quick.sh runs for real with stub cargo and just on PATH
//! THEN stub cargo runs `test ... --test readme_check`, just is never called, exit code 0.

use std::fs;
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn write_stub(bin: &Path, name: &str, log: &Path) {
    let path = bin.join(name);
    fs::write(
        &path,
        format!("#!/bin/sh\necho \"{name} $*\" >> \"{}\"\nexit 0\n", log.display()),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
fn changed_readme_read_by_a_test_selects_that_test_target_only() {
    let repo = tempfile::TempDir::new().unwrap();
    let root = repo.path();
    let bin_dir = tempfile::TempDir::new().unwrap();
    let log = bin_dir.path().join("calls.log");
    fs::write(&log, "").unwrap();

    git(root, &["init", "-q"]);
    fs::create_dir_all(root.join("scripts")).unwrap();
    fs::create_dir_all(root.join("tests")).unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"),
        root.join("scripts/harness-quick.sh"),
    )
    .expect("copy harness-quick.sh");
    fs::write(root.join("README.md"), "# Title\n").unwrap();
    fs::write(
        root.join("tests/readme_check.rs"),
        "#[test]\nfn a() {\n    let _ = include_str!(\"../README.md\");\n}\n",
    )
    .unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "base"]);
    let base = git(root, &["rev-parse", "HEAD"]);

    fs::write(root.join("README.md"), "# Title\n\nMore.\n").unwrap();

    write_stub(bin_dir.path(), "cargo", &log);
    write_stub(bin_dir.path(), "just", &log);
    let path = format!(
        "{}:{}",
        bin_dir.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );

    let out = Command::new("sh")
        .args(["scripts/harness-quick.sh", &base])
        .env("PATH", path)
        .current_dir(root)
        .output()
        .expect("run script");

    assert!(
        out.status.success(),
        "expected exit 0, got {:?}; stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );

    let calls = fs::read_to_string(&log).unwrap();
    let lines: Vec<&str> = calls.lines().collect();
    let expected = "cargo test --all-features --no-fail-fast --test readme_check";
    assert!(lines.contains(&expected), "missing `{expected}` in calls: {lines:?}");
    assert!(
        !lines.iter().any(|l| l.starts_with("just ")),
        "just must not be called, calls: {lines:?}"
    );
}
