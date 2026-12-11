//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 1, requirement 8.
//! GIVEN a stub cargo that prints a marker and fails on `clippy` WHEN harness-quick runs
//! THEN stdout line 1 is `harness-quick: refused: clippy`, the marker follows on stdout
//! and the exit code is 1.

use std::fs;
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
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
        .status()
        .expect("run git");
    assert!(status.success(), "git {args:?} failed");
}

fn write_stub(bin: &Path, name: &str, body: &str) {
    let path = bin.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("write stub");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod stub");
    }
}

#[test]
fn failing_clippy_prints_refusal_first_then_captured_output_and_exits_1() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let repo = tmp.path().join("repo");
    let bin = tmp.path().join("bin");
    let log = tmp.path().join("calls.log");
    fs::create_dir_all(repo.join("scripts")).unwrap();
    fs::create_dir_all(repo.join("tests")).unwrap();
    fs::create_dir_all(&bin).unwrap();

    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"),
        repo.join("scripts/harness-quick.sh"),
    )
    .expect("copy script");
    fs::write(repo.join("tests/foo.rs"), "// base\n").unwrap();

    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    fs::write(repo.join("tests/foo.rs"), "// changed\n").unwrap();

    let log_s = log.display();
    write_stub(
        &bin,
        "cargo",
        &format!(
            "echo \"cargo $*\" >> '{log_s}'\nif [ \"$1\" = clippy ]; then echo CLIPPY_MARKER_LINE; exit 1; fi\nexit 0"
        ),
    );
    write_stub(&bin, "just", &format!("echo \"just $*\" >> '{log_s}'\nexit 0"));

    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
    let output = Command::new("sh")
        .current_dir(&repo)
        .env("PATH", path)
        .args(["scripts/harness-quick.sh", "HEAD"])
        .output()
        .expect("run script");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        lines.first().copied(),
        Some("harness-quick: refused: clippy"),
        "stdout was: {stdout:?}"
    );
    assert!(
        lines.iter().skip(1).any(|l| l.contains("CLIPPY_MARKER_LINE")),
        "marker missing after refusal line, stdout was: {stdout:?}"
    );
    assert_eq!(output.status.code(), Some(1), "stdout was: {stdout:?}");
}
