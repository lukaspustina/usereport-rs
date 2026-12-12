//! Tests for spec `specs/features/quick-usereport-rs/spec.md` Phase 1, criterion 11.
//! GIVEN a scratch repo with a committed base containing tests/foo.rs WHEN only
//! tests/foo.rs changes uncommitted and scripts/harness-quick.sh runs with the base
//! THEN stub cargo sees fmt --check, clippy and test scoped to `--test foo`, stub just
//! never sees harness-verify, and the exit code is 0.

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
fn tests_only_delta_runs_scoped_checks_without_harness_verify() {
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
    fs::write(root.join("tests/foo.rs"), "#[test]\nfn a() {}\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "base"]);
    let base = git(root, &["rev-parse", "HEAD"]);

    fs::write(root.join("tests/foo.rs"), "#[test]\nfn a() {}\n#[test]\nfn b() {}\n").unwrap();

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
    for expected in [
        "cargo fmt --check",
        "cargo clippy --all-features --test foo -- -D warnings",
        "cargo test --all-features --no-fail-fast --test foo",
    ] {
        assert!(lines.contains(&expected), "missing `{expected}` in calls: {lines:?}");
    }
    assert!(
        !calls.contains("harness-verify"),
        "just must not see harness-verify, calls: {lines:?}"
    );
}
