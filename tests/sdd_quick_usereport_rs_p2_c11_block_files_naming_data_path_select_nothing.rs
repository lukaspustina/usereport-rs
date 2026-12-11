//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 2, criterion 11.
//! GIVEN `README.md` changed and only `.harness/` and `specs/handoff/` tracked files name it
//! WHEN `--plan <base>` runs THEN the block files do not trigger the full contract: the output
//! is `nothing selected` and has no `full` line.

use std::fs;
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
        .args(["-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"])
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
fn plan_ignores_block_files_naming_a_changed_data_path() {
    let repo = tempfile::TempDir::new().expect("repo dir");
    let bin = tempfile::TempDir::new().expect("bin dir");
    let r = repo.path();

    git(r, &["init", "-q"]);
    fs::create_dir_all(r.join("scripts")).unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"),
        r.join("scripts/harness-quick.sh"),
    )
    .expect("copy scripts/harness-quick.sh");
    fs::write(r.join("README.md"), "base\n").unwrap();
    fs::create_dir_all(r.join(".harness/measurements")).unwrap();
    fs::write(r.join(".harness/measurements/step.jsonl"), "{\"file\":\"README.md\"}\n").unwrap();
    fs::create_dir_all(r.join("specs/handoff")).unwrap();
    fs::write(r.join("specs/handoff/feature-x.md"), "see README.md\n").unwrap();
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "base"]);
    let base = git(r, &["rev-parse", "HEAD"]);

    fs::write(r.join("README.md"), "changed\n").unwrap();
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "delta"]);

    for name in ["cargo", "just"] {
        let p = bin.path().join(name);
        fs::write(&p, "#!/bin/sh\nexit 0\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = format!("{}:{}", bin.path().display(), std::env::var("PATH").unwrap_or_default());

    let out = Command::new("sh")
        .current_dir(r)
        .env("PATH", path)
        .args(["scripts/harness-quick.sh", "--plan", &base])
        .output()
        .expect("run script");

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "expected exit 0, got {:?}; stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(stdout.trim_end(), "nothing selected", "got: {:?}", stdout);
    assert!(
        !stdout.lines().any(|l| l.starts_with("full ")),
        "expected no full line, got: {:?}",
        stdout
    );
}
