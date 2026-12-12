//! Tests for spec `specs/features/quick-usereport-rs/spec.md` Phase 1, criterion 22.
//! GIVEN a changed tests/foo.rs and no `cargo` on PATH WHEN scripts/harness-quick.sh runs
//! with the base THEN it exits 2 with `harness-quick: could not check: cargo not found`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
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

fn write_stub(bin: &Path, name: &str) {
    let path = bin.join(name);
    fs::write(&path, "#!/bin/sh\nexit 0\n").unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn dir_of(tool: &str) -> PathBuf {
    which::which(tool)
        .unwrap_or_else(|_| panic!("{tool} not found"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// PATH with the stub dir plus the directories of sh and git; when one of them also holds a
/// cargo, a private dir of symlinks to the needed tools replaces those directories.
fn path_without_cargo(stub_bin: &Path, private: &Path) -> String {
    let mut dirs = vec![dir_of("sh"), dir_of("git")];
    dirs.dedup();
    if dirs.iter().any(|d| d.join("cargo").exists()) {
        for tool in [
            "sh", "git", "tr", "sort", "cat", "mktemp", "rm", "grep", "sed", "uniq", "head", "dirname", "printf",
            "echo", "wc", "cut", "awk", "basename", "test", "env", "xargs", "tail", "ls", "mkdir", "cp", "mv", "find",
        ] {
            if let Ok(real) = which::which(tool) {
                let _ = std::os::unix::fs::symlink(real, private.join(tool));
            }
        }
        dirs = vec![private.to_path_buf()];
    }
    let mut parts = vec![stub_bin.to_path_buf()];
    parts.extend(dirs);
    std::env::join_paths(parts).unwrap().to_string_lossy().into_owned()
}

#[test]
fn missing_cargo_exits_2_could_not_check() {
    let repo = tempfile::TempDir::new().unwrap();
    let root = repo.path();
    let stub_bin = tempfile::TempDir::new().unwrap();
    let private = tempfile::TempDir::new().unwrap();

    git(root, &["init", "-q"]);
    fs::create_dir_all(root.join("scripts")).unwrap();
    fs::create_dir_all(root.join("tests")).unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"),
        root.join("scripts/harness-quick.sh"),
    )
    .expect("copy harness-quick.sh");
    fs::write(root.join("tests/foo.rs"), "#[test]\nfn a() {}\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "base"]);
    let base = git(root, &["rev-parse", "HEAD"]);

    fs::write(root.join("tests/foo.rs"), "#[test]\nfn a() {}\n#[test]\nfn b() {}\n").unwrap();

    write_stub(stub_bin.path(), "just");
    let path = path_without_cargo(stub_bin.path(), private.path());
    let sh = which::which("sh").expect("sh");

    let out = Command::new(sh)
        .args(["scripts/harness-quick.sh", &base])
        .env("PATH", path)
        .current_dir(root)
        .output()
        .expect("run script");

    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
    assert!(
        stderr.contains("harness-quick: could not check: cargo not found"),
        "stderr: {stderr}"
    );
}
