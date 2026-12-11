//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 1, criterion 15.
//! GIVEN a base containing `tests/foo.rs` that is then deleted WHEN `--plan <base>` runs
//! THEN it prints `full tests/foo.rs`.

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
    assert!(
        out.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn deleted_test_file_selects_full_in_plan() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let repo = tmp.path().join("repo");
    std::fs::create_dir_all(repo.join("scripts")).unwrap();
    std::fs::create_dir_all(repo.join("tests")).unwrap();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh");
    std::fs::copy(&script, repo.join("scripts/harness-quick.sh")).expect("copy script");
    std::fs::write(repo.join("tests/foo.rs"), "#[test]\nfn t() {}\n").unwrap();

    let bin = tmp.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let log = tmp.path().join("calls.log");
    for name in ["cargo", "just"] {
        let p = bin.join(name);
        std::fs::write(
            &p,
            format!("#!/bin/sh\necho \"{} $*\" >> '{}'\nexit 0\n", name, log.display()),
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    let base = git(&repo, &["rev-parse", "HEAD"]);

    std::fs::remove_file(repo.join("tests/foo.rs")).unwrap();

    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
    let out = Command::new("sh")
        .current_dir(&repo)
        .env("PATH", path)
        .args(["scripts/harness-quick.sh", "--plan", &base])
        .output()
        .expect("run script");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "expected exit 0, stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        stdout.lines().any(|l| l == "full tests/foo.rs"),
        "expected line `full tests/foo.rs`, got: {:?}",
        stdout
    );
}
