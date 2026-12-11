//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 1, requirement 5.
//! GIVEN a delta that selects the full contract and a test target WHEN the script runs THEN
//! only `just harness-verify` runs (no cargo call) and a failure is refused as `harness-verify`.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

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

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(GIT_ID)
        .args(args)
        .current_dir(dir)
        .status()
        .expect("run git");
    assert!(status.success(), "git {args:?} failed");
}

fn write_stub(bin: &Path, name: &str, log: &Path) {
    let path = bin.join(name);
    let body = format!(
        "#!/bin/sh\necho \"$*\" >> '{}'\nexit \"${{STUB_{}_EXIT:-0}}\"\n",
        log.display(),
        name.to_uppercase()
    );
    fs::write(&path, body).expect("write stub");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod stub");
    }
}

fn run(repo: &Path, bin: &Path, base: &str, just_exit: &str) -> Output {
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
    Command::new("sh")
        .args(["scripts/harness-quick.sh", base])
        .current_dir(repo)
        .env("PATH", path)
        .env("STUB_JUST_EXIT", just_exit)
        .output()
        .expect("run script")
}

#[test]
fn full_contract_selection_runs_only_harness_verify() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let repo = tmp.path().join("repo");
    let bin = tmp.path().join("bin");
    fs::create_dir_all(repo.join("scripts")).unwrap();
    fs::create_dir_all(repo.join("src")).unwrap();
    fs::create_dir_all(repo.join("tests")).unwrap();
    fs::create_dir_all(&bin).unwrap();
    let cargo_log = tmp.path().join("cargo.log");
    let just_log = tmp.path().join("just.log");
    write_stub(&bin, "cargo", &cargo_log);
    write_stub(&bin, "just", &just_log);

    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"),
        repo.join("scripts/harness-quick.sh"),
    )
    .expect("copy script");
    fs::write(repo.join("src/lib.rs"), "// base\n").unwrap();
    fs::write(repo.join("tests/foo.rs"), "// base\n").unwrap();
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);

    // Full contract (src/) plus a selected test target.
    fs::write(repo.join("src/lib.rs"), "// changed\n").unwrap();
    fs::write(repo.join("tests/foo.rs"), "// changed\n").unwrap();

    // Failing harness-verify: refused, and cargo is never called.
    let out = run(&repo, &bin, "HEAD", "1");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout.lines().next(),
        Some("harness-quick: refused: harness-verify"),
        "stdout: {stdout}"
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(
        !cargo_log.exists(),
        "cargo was called: {:?}",
        fs::read_to_string(&cargo_log)
    );
    assert_eq!(fs::read_to_string(&just_log).unwrap(), "harness-verify\n");

    // Passing harness-verify: still only that one call.
    fs::remove_file(&just_log).unwrap();
    let out = run(&repo, &bin, "HEAD", "0");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "stdout: {stdout}");
    assert!(
        stdout.contains("harness-quick: passed: harness-verify"),
        "stdout: {stdout}"
    );
    assert!(
        !cargo_log.exists(),
        "cargo was called: {:?}",
        fs::read_to_string(&cargo_log)
    );
    assert_eq!(fs::read_to_string(&just_log).unwrap(), "harness-verify\n");
}
