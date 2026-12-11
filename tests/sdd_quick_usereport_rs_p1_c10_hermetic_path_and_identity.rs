//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 1, criterion 10 (Req 13).
//! GIVEN a scratch repo, a PATH holding only stub `just`/`cargo` plus the directories of `sh`
//! and `git`, and an empty HOME / GIT_CONFIG_GLOBAL WHEN `sh scripts/harness-quick.sh <base>`
//! runs on a `tests/foo.rs` delta THEN it exits 0 and prints `harness-quick: passed: ...`.

use std::path::{Path, PathBuf};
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

fn git(dir: &Path, envs: &[(&str, &Path)], args: &[&str]) -> String {
    let mut cmd = Command::new(which::which("git").expect("git on PATH"));
    cmd.current_dir(dir).args(GIT_ID).args(args);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("run git");
    assert!(
        out.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn write_stub(bin: &Path, name: &str, log: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let p = bin.join(name);
    std::fs::write(
        &p,
        format!("#!/bin/sh\necho \"{name} $*\" >> '{}'\nexit 0\n", log.display()),
    )
    .unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn script_passes_with_only_stubs_sh_and_git_on_path() {
    let tmp = tempfile::TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    let bin = tmp.path().join("bin");
    let home = tmp.path().join("home");
    for d in [&repo, &bin, &home] {
        std::fs::create_dir_all(d).unwrap();
    }
    let log = tmp.path().join("stub.log");
    write_stub(&bin, "just", &log);
    write_stub(&bin, "cargo", &log);

    let empty_cfg = home.join("gitconfig");
    std::fs::write(&empty_cfg, "").unwrap();
    let envs: [(&str, &Path); 2] = [("HOME", &home), ("GIT_CONFIG_GLOBAL", &empty_cfg)];

    git(&repo, &envs, &["init", "-q"]);
    std::fs::create_dir_all(repo.join("scripts")).unwrap();
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"),
        repo.join("scripts/harness-quick.sh"),
    )
    .expect("scripts/harness-quick.sh must exist");
    git(&repo, &envs, &["add", "-A"]);
    git(&repo, &envs, &["commit", "-q", "-m", "base"]);
    let base = git(&repo, &envs, &["rev-parse", "HEAD"]);

    std::fs::create_dir_all(repo.join("tests")).unwrap();
    std::fs::write(repo.join("tests/foo.rs"), "#[test]\nfn t() {}\n").unwrap();
    git(&repo, &envs, &["add", "-A"]);
    git(&repo, &envs, &["commit", "-q", "-m", "delta"]);

    let mut dirs: Vec<PathBuf> = vec![bin.clone()];
    for tool in ["sh", "git"] {
        let d = which::which(tool).unwrap().parent().unwrap().to_path_buf();
        if !dirs.contains(&d) {
            dirs.push(d);
        }
    }
    let path = std::env::join_paths(dirs).unwrap();

    let out = Command::new(which::which("sh").unwrap())
        .current_dir(&repo)
        .args(["scripts/harness-quick.sh", &base])
        .env_clear()
        .env("PATH", path)
        .env("HOME", &home)
        .env("GIT_CONFIG_GLOBAL", &empty_cfg)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("run script");

    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "exit {:?}\nstdout: {stdout}\nstderr: {stderr}",
        out.status.code()
    );
    assert!(
        stdout.contains("harness-quick: passed:") || stderr.contains("harness-quick: passed:"),
        "expected 'harness-quick: passed:' line\nstdout: {stdout}\nstderr: {stderr}"
    );
}
