//! Tests for spec `specs/features/quick-usereport-rs/spec.md` Phase 1, criterion 16.
//! GIVEN `tests/old.rs` in the base renamed to `tests/new.rs` WHEN `--plan <base>` runs
//! THEN it prints `full tests/old.rs` and `test new` (full lines before test lines).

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

fn write_stub(bin: &Path, name: &str, log: &Path) {
    let path = bin.join(name);
    fs::write(
        &path,
        format!("#!/bin/sh\necho \"{} $*\" >> '{}'\nexit 0\n", name, log.display()),
    )
    .expect("write stub");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod stub");
    }
}

fn plan_lines(rename_committed: bool) -> Vec<String> {
    let repo = tempfile::TempDir::new().expect("tempdir repo");
    let bins = tempfile::TempDir::new().expect("tempdir bin");
    let dir = repo.path();

    git(dir, &["init", "-q"]);
    fs::create_dir_all(dir.join("scripts")).unwrap();
    fs::create_dir_all(dir.join("tests")).unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"),
        dir.join("scripts/harness-quick.sh"),
    )
    .expect("copy script");
    fs::write(dir.join("tests/old.rs"), "#[test]\nfn t() {}\n").unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "base"]);
    let base = git(dir, &["rev-parse", "HEAD"]);

    git(dir, &["mv", "tests/old.rs", "tests/new.rs"]);
    if rename_committed {
        git(dir, &["commit", "-q", "-m", "rename"]);
    }

    let log = bins.path().join("calls.log");
    write_stub(bins.path(), "cargo", &log);
    write_stub(bins.path(), "just", &log);
    let path = format!(
        "{}:{}",
        bins.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );

    let out = Command::new("sh")
        .current_dir(dir)
        .env("PATH", path)
        .args(["scripts/harness-quick.sh", "--plan", &base])
        .output()
        .expect("run script");
    assert!(
        out.status.success(),
        "--plan exited {:?}, stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect()
}

#[test]
fn renamed_test_plans_full_old_then_test_new() {
    for committed in [false, true] {
        let lines = plan_lines(committed);
        assert_eq!(
            lines,
            vec!["full tests/old.rs".to_string(), "test new".to_string()],
            "rename committed={committed}"
        );
    }
}
