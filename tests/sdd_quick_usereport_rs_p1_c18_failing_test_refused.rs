//! Tests for spec `specs/features/quick-usereport-rs/spec.md` Phase 1, criterion 18.
//! GIVEN a changed `tests/foo.rs` and a stub cargo that fails (exit 1) on `test`
//! WHEN `scripts/harness-quick.sh <base>` runs THEN the first stdout line is
//! `harness-quick: refused: test foo` and the exit code is 1.

use std::fs;
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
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
        .output()
        .expect("run git");
    assert!(out.status.success(), "git {:?} failed: {:?}", args, out);
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn write_stub(bin: &Path, name: &str, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    let path = bin.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn failing_cargo_test_is_refused_as_test_foo() {
    let repo = tempfile::TempDir::new().unwrap();
    let bins = tempfile::TempDir::new().unwrap();
    let dir = repo.path();

    git(dir, &["init", "-q"]);
    fs::create_dir_all(dir.join("scripts")).unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"),
        dir.join("scripts/harness-quick.sh"),
    )
    .unwrap();
    fs::write(dir.join("README.txt"), "base\n").unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", "base"]);
    let base = git(dir, &["rev-parse", "HEAD"]);

    fs::create_dir_all(dir.join("tests")).unwrap();
    fs::write(dir.join("tests/foo.rs"), "#[test]\nfn t() {}\n").unwrap();

    let log = bins.path().join("calls.log");
    let body = format!(
        "echo \"$@\" >> '{}'\nif [ \"$1\" = test ]; then echo 'stub cargo: test failed'; exit 1; fi\nexit 0",
        log.display()
    );
    write_stub(bins.path(), "cargo", &body);
    write_stub(
        bins.path(),
        "just",
        &format!("echo \"$@\" >> '{}'\nexit 0", log.display()),
    );

    let path = format!(
        "{}:{}",
        bins.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let out = Command::new("sh")
        .current_dir(dir)
        .env("PATH", path)
        .args(["scripts/harness-quick.sh", &base])
        .output()
        .expect("run script");

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout.lines().next(),
        Some("harness-quick: refused: test foo"),
        "stdout: {stdout:?}"
    );
    assert_eq!(out.status.code(), Some(1), "stdout: {stdout:?}");
}
