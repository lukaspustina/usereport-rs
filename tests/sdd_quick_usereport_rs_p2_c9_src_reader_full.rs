//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 2, criterion 9.
//! GIVEN `src/x.rs` contains `include_str!("../docs/t.md")` WHEN `docs/t.md` changes
//! THEN `--plan` prints `full docs/t.md`.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
        .args(["-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"])
        .args(args)
        .status()
        .expect("run git");
    assert!(status.success(), "git {args:?} failed");
}

fn write_stub(bin: &Path, name: &str, log: &Path) {
    let path = bin.join(name);
    let body = format!("#!/bin/sh\necho \"{name} $*\" >> '{}'\nexit 0\n", log.display());
    fs::write(&path, body).expect("write stub");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod stub");
}

#[test]
fn plan_prints_full_for_data_path_embedded_by_src() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let repo = tmp.path().join("repo");
    let bin = tmp.path().join("bin");
    let log = tmp.path().join("calls.log");
    fs::create_dir_all(repo.join("scripts")).expect("mkdir scripts");
    fs::create_dir_all(repo.join("src")).expect("mkdir src");
    fs::create_dir_all(repo.join("docs")).expect("mkdir docs");
    fs::create_dir_all(&bin).expect("mkdir bin");
    write_stub(&bin, "cargo", &log);
    write_stub(&bin, "just", &log);

    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh");
    fs::copy(&script, repo.join("scripts/harness-quick.sh")).expect("copy script");

    git(&repo, &["init", "-q"]);
    fs::write(
        repo.join("src/x.rs"),
        "const T: &str = include_str!(\"../docs/t.md\");\n",
    )
    .expect("write src/x.rs");
    fs::write(repo.join("docs/t.md"), "base\n").expect("write docs/t.md");
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    let out = Command::new("git")
        .current_dir(&repo)
        .args(["rev-parse", "HEAD"])
        .output()
        .expect("rev-parse");
    let base = String::from_utf8(out.stdout).expect("utf8").trim().to_string();

    fs::write(repo.join("docs/t.md"), "changed\n").expect("change docs/t.md");
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "change"]);

    let old_path = std::env::var("PATH").unwrap_or_default();
    let output = Command::new("sh")
        .current_dir(&repo)
        .env("PATH", format!("{}:{old_path}", bin.display()))
        .args(["scripts/harness-quick.sh", "--plan", &base])
        .output()
        .expect("run script");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "expected exit 0, got {:?}, stderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.lines().any(|l| l == "full docs/t.md"),
        "expected line \"full docs/t.md\" in stdout, got: {stdout:?}"
    );
}
