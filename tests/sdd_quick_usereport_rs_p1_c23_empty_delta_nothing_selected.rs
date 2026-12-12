//! Tests for spec `specs/features/quick-usereport-rs/spec.md` Phase 1, criterion 23.
//! GIVEN an empty delta (clean scratch repo, base = HEAD) WHEN scripts/harness-quick.sh
//! runs with the base THEN it prints `harness-quick: nothing selected`, exits 0, and
//! neither stub cargo nor stub just is called.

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
fn empty_delta_prints_nothing_selected_and_calls_no_stub() {
    let repo = tempfile::TempDir::new().unwrap();
    let root = repo.path();
    let bin_dir = tempfile::TempDir::new().unwrap();
    let log = bin_dir.path().join("calls.log");
    fs::write(&log, "").unwrap();

    git(root, &["init", "-q"]);
    fs::create_dir_all(root.join("scripts")).unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"),
        root.join("scripts/harness-quick.sh"),
    )
    .expect("copy harness-quick.sh");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "base"]);
    let base = git(root, &["rev-parse", "HEAD"]);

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

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "expected exit 0, got {:?}; stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        stdout.lines().any(|l| l == "harness-quick: nothing selected"),
        "stdout lacks `harness-quick: nothing selected`: {stdout:?}"
    );
    let calls = fs::read_to_string(&log).unwrap();
    assert_eq!(calls, "", "no stub may be called, got: {calls:?}");
}
