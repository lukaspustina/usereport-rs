//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 2, criterion 3 (Req 11).
//! GIVEN `scripts/harness-quick.sh` THEN it assigns an empty `TREE_READERS`, and WHEN the list is
//! `walk other` and a data path nobody names changed THEN `--plan` prints `test other` and
//! `test walk` (sorted) and no `full` line.

use std::fs;
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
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
        .status()
        .expect("run git");
    assert!(status.success(), "git {:?} failed", args);
}

fn write(dir: &Path, rel: &str, content: &str) {
    let p = dir.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, content).unwrap();
}

#[test]
fn tree_readers_is_empty_today_and_each_listed_target_joins_a_data_path() {
    let script_src = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"))
        .expect("scripts/harness-quick.sh exists");

    // (a) the real script assigns an empty list
    assert!(
        script_src
            .lines()
            .any(|l| l == "TREE_READERS=" || l == "TREE_READERS=\"\""),
        "expected an empty `TREE_READERS=` assignment line"
    );

    // (b) a copy with the list filled in
    let rewritten: String = script_src
        .lines()
        .map(|l| {
            if l.starts_with("TREE_READERS=") {
                "TREE_READERS=\"walk other\"".to_string()
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";

    let tmp = tempfile::TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    let bin = tmp.path().join("bin");
    let log = tmp.path().join("calls.log");
    fs::create_dir_all(&repo).unwrap();
    fs::create_dir_all(&bin).unwrap();

    for name in ["cargo", "just"] {
        let stub = bin.join(name);
        fs::write(
            &stub,
            format!("#!/bin/sh\necho \"{} $*\" >> '{}'\nexit 0\n", name, log.display()),
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

    git(&repo, &["init", "-q"]);
    write(&repo, "scripts/harness-quick.sh", &rewritten);
    write(&repo, "docs/x.md", "x\n");
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    let base = String::from_utf8(
        Command::new("git")
            .current_dir(&repo)
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap()
    .trim()
    .to_string();

    write(&repo, "docs/x.md", "x changed\n");

    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
    let output = Command::new("sh")
        .current_dir(&repo)
        .env("PATH", path)
        .args(["scripts/harness-quick.sh", "--plan", &base])
        .output()
        .expect("run script");

    assert!(
        output.status.success(),
        "expected exit 0, got {:?}; stderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "test other\ntest walk\n");
}
