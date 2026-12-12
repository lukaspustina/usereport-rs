//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 1, criterion 25.
//! GIVEN an untracked `tests/x/README.md` WHEN `--plan <base>` runs
//! THEN it prints `full tests/x/README.md` (a path under tests/ that is not tests/<stem>.rs
//! is full, before the data class).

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
fn untracked_readme_under_tests_subdir_plans_full() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let repo = tmp.path().join("repo");
    let bin = tmp.path().join("bin");
    let log = tmp.path().join("calls.log");
    std::fs::create_dir_all(repo.join("scripts")).unwrap();
    std::fs::create_dir_all(&bin).unwrap();

    for tool in ["cargo", "just"] {
        let stub = bin.join(tool);
        std::fs::write(
            &stub,
            format!("#!/bin/sh\necho \"{tool} $*\" >> '{}'\nexit 0\n", log.display()),
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh");
    std::fs::copy(&script, repo.join("scripts/harness-quick.sh")).expect("copy harness-quick.sh");

    git(&repo, &["init", "-q"]);
    std::fs::write(repo.join("README.md"), "base\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    let base = git(&repo, &["rev-parse", "HEAD"]);

    std::fs::create_dir_all(repo.join("tests/x")).unwrap();
    std::fs::write(repo.join("tests/x/README.md"), "data\n").unwrap();

    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
    let out = Command::new("sh")
        .current_dir(&repo)
        .env("PATH", path)
        .args(["scripts/harness-quick.sh", "--plan", &base])
        .output()
        .expect("run script");

    assert!(
        out.status.success(),
        "expected exit 0, got {:?}; stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout), "full tests/x/README.md\n");
}
