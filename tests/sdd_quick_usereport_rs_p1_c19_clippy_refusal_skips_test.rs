//! Tests for spec `specs/features/quick-usereport-rs/spec.md` Phase 1, criterion 19.
//! GIVEN a changed `tests/foo.rs` and a stub cargo that fails on `clippy` WHEN the script runs
//! THEN the first stdout line is `harness-quick: refused: clippy`, the exit code is 1 and
//! `cargo test` is never called.

use std::fs;
use std::path::Path;
use std::process::Command;

const GIT_ID: [&str; 8] = [
    "-c",
    "user.name=test",
    "-c",
    "user.email=test@example.com",
    "-c",
    "commit.gpgsign=false",
    "-c",
    "core.hooksPath=/dev/null",
];

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(GIT_ID)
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

fn write_stub(bin: &Path, name: &str, log: &Path, fail_on: Option<&str>) {
    let fail = match fail_on {
        Some(arg) => format!("if [ \"$1\" = \"{arg}\" ]; then exit 1; fi\n"),
        None => String::new(),
    };
    let body = format!("#!/bin/sh\necho \"$*\" >> \"{}\"\n{fail}exit 0\n", log.display());
    let path = bin.join(name);
    fs::write(&path, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
fn clippy_failure_is_refused_and_cargo_test_never_runs() {
    let repo = tempfile::TempDir::new().unwrap();
    let dir = repo.path();
    fs::create_dir_all(dir.join("scripts")).unwrap();
    fs::create_dir_all(dir.join("tests")).unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"),
        dir.join("scripts/harness-quick.sh"),
    )
    .expect("scripts/harness-quick.sh must exist");
    fs::write(dir.join("README.txt"), "base\n").unwrap();
    git(dir, &["init", "-q"]);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "base"]);
    let base = git(dir, &["rev-parse", "HEAD"]);

    fs::write(dir.join("tests/foo.rs"), "#[test]\nfn t() {}\n").unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "change"]);

    let stubs = tempfile::TempDir::new().unwrap();
    let log = stubs.path().join("calls.log");
    fs::write(&log, "").unwrap();
    write_stub(stubs.path(), "cargo", &log, Some("clippy"));
    write_stub(stubs.path(), "just", &log, None);

    let path = format!(
        "{}:{}",
        stubs.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let out = Command::new("sh")
        .args(["scripts/harness-quick.sh", &base])
        .env("PATH", path)
        .current_dir(dir)
        .output()
        .expect("run sh");

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout.lines().next(),
        Some("harness-quick: refused: clippy"),
        "stdout: {stdout}"
    );
    assert_eq!(
        out.status.code(),
        Some(1),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let calls = fs::read_to_string(&log).unwrap();
    assert!(
        calls.lines().any(|l| l.starts_with("clippy")),
        "clippy was never called: {calls:?}"
    );
    assert!(
        !calls.lines().any(|l| l.starts_with("test")),
        "cargo test must not run after a clippy refusal: {calls:?}"
    );
}
