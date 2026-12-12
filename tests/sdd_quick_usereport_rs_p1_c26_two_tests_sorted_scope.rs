//! Tests for spec `specs/features/quick-usereport-rs/spec.md` Phase 1, criterion 26.
//! GIVEN changed tests/foo.rs and tests/bar.rs and a green stub cargo WHEN
//! scripts/harness-quick.sh runs with the base THEN stub cargo sees `--test bar --test foo`
//! on clippy and test, and the output ends in `harness-quick: passed: fmt-check clippy test bar foo`.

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
fn two_changed_tests_are_scoped_sorted_and_reported() {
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
    fs::write(root.join("tests/bar.rs"), "#[test]\nfn a() {}\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "base"]);
    let base = git(root, &["rev-parse", "HEAD"]);

    fs::write(root.join("tests/foo.rs"), "#[test]\nfn a() {}\n#[test]\nfn b() {}\n").unwrap();
    fs::write(root.join("tests/bar.rs"), "#[test]\nfn a() {}\n#[test]\nfn b() {}\n").unwrap();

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
        "cargo clippy --all-features --test bar --test foo -- -D warnings",
        "cargo test --all-features --no-fail-fast --test bar --test foo",
    ] {
        assert!(lines.contains(&expected), "missing `{expected}` in calls: {lines:?}");
    }

    let stdout = String::from_utf8_lossy(&out.stdout);
    let last = stdout.trim_end().lines().last().unwrap_or("");
    assert_eq!(last, "harness-quick: passed: fmt-check clippy test bar foo");
}
