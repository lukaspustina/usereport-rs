//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 1, criterion 13.
//! GIVEN a committed change to `src/lib.rs` WHEN scripts/harness-quick.sh runs with the base
//! THEN stub just sees `harness-verify` and no cargo call is made.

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

fn write_stub(bin: &Path, name: &str, log: &Path) {
    let path = bin.join(name);
    fs::write(
        &path,
        format!("#!/bin/sh\necho \"$*\" >> '{}'\nexit 0\n", log.display()),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
fn committed_lib_rs_change_runs_harness_verify_and_no_cargo() {
    let tmp = tempfile::TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    fs::create_dir_all(repo.join("src")).unwrap();
    fs::create_dir_all(repo.join("scripts")).unwrap();
    let script_src = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh");
    fs::copy(&script_src, repo.join("scripts/harness-quick.sh")).expect("scripts/harness-quick.sh must exist");
    fs::write(repo.join("src/lib.rs"), "// base\n").unwrap();

    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    let base = git(&repo, &["rev-parse", "HEAD"]);

    fs::write(repo.join("src/lib.rs"), "// changed\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "change lib"]);

    let bin = tmp.path().join("bin");
    fs::create_dir_all(&bin).unwrap();
    let cargo_log = tmp.path().join("cargo.log");
    let just_log = tmp.path().join("just.log");
    write_stub(&bin, "cargo", &cargo_log);
    write_stub(&bin, "just", &just_log);

    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
    let out = Command::new("sh")
        .args(["scripts/harness-quick.sh", &base])
        .env("PATH", path)
        .current_dir(&repo)
        .output()
        .expect("run sh");

    let just_calls = fs::read_to_string(&just_log).unwrap_or_default();
    assert_eq!(
        just_calls.trim(),
        "harness-verify",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !cargo_log.exists(),
        "cargo must not be called: {:?}",
        fs::read_to_string(&cargo_log)
    );
    assert!(out.status.success(), "expected exit 0, got {:?}", out.status);
}
