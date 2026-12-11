//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 2, criterion 10.
//! GIVEN tracked `CLAUDE.md` names `docs/architecture.md` WHEN `docs/architecture.md` is changed
//! or deleted THEN `--plan` prints `full docs/architecture.md`.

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

fn plan_after(mutate: impl FnOnce(&Path)) -> (bool, String, String) {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let repo = tmp.path().join("repo");
    std::fs::create_dir_all(repo.join("scripts")).unwrap();
    std::fs::create_dir_all(repo.join("docs")).unwrap();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh");
    std::fs::copy(&script, repo.join("scripts/harness-quick.sh")).expect("copy script");
    std::fs::write(repo.join("docs/architecture.md"), "# Architecture\n").unwrap();
    std::fs::write(
        repo.join("CLAUDE.md"),
        "# CLAUDE.md\n\nSee docs/architecture.md for the layout.\n",
    )
    .unwrap();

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

    mutate(&repo);

    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
    let out = Command::new("sh")
        .current_dir(&repo)
        .env("PATH", path)
        .args(["scripts/harness-quick.sh", "--plan", &base])
        .output()
        .expect("run script");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

#[test]
fn changed_path_named_by_claude_md_selects_full() {
    let (ok, stdout, stderr) = plan_after(|repo| {
        std::fs::write(repo.join("docs/architecture.md"), "# Architecture\n\nchanged\n").unwrap();
    });
    assert!(ok, "expected exit 0, stderr: {stderr}");
    assert!(
        stdout.lines().any(|l| l == "full docs/architecture.md"),
        "expected line `full docs/architecture.md`, got: {stdout:?}"
    );
}

#[test]
fn deleted_path_named_by_claude_md_selects_full() {
    let (ok, stdout, stderr) = plan_after(|repo| {
        std::fs::remove_file(repo.join("docs/architecture.md")).unwrap();
    });
    assert!(ok, "expected exit 0, stderr: {stderr}");
    assert!(
        stdout.lines().any(|l| l == "full docs/architecture.md"),
        "expected line `full docs/architecture.md`, got: {stdout:?}"
    );
}
