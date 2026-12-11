//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 1, requirement 3.
//! GIVEN paths with spaces, non-ASCII characters or a newline, or no change at all
//! WHEN `scripts/harness-quick.sh --plan <base>` runs THEN the paths are classified as written,
//! a newline path is refused with exit 2 and an empty delta selects nothing.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
        .args(["-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"])
        .args(args)
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {:?}: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
}

fn write(dir: &Path, rel: &str, body: &str) {
    let p = dir.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, body).unwrap();
}

/// Scratch repo with the script and a base commit holding two tracked data files.
fn scratch() -> tempfile::TempDir {
    let td = tempfile::TempDir::new().unwrap();
    let d = td.path();
    git(d, &["init", "-q"]);
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh");
    fs::create_dir_all(d.join("scripts")).unwrap();
    fs::copy(&script, d.join("scripts/harness-quick.sh")).expect("copy script");
    write(d, "assets/kept notes.txt", "a\n");
    write(d, "assets/gone ü.txt", "a\n");
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "base"]);
    td
}

fn plan(d: &Path) -> Output {
    // Stub cargo and just on PATH: a plan must run no check.
    let bin = tempfile::TempDir::new().unwrap();
    for name in ["cargo", "just"] {
        let p = bin.path().join(name);
        fs::write(&p, "#!/bin/sh\nexit 0\n").unwrap();
        Command::new("chmod").arg("+x").arg(&p).status().unwrap();
    }
    let path = format!("{}:{}", bin.path().display(), std::env::var("PATH").unwrap());
    Command::new("sh")
        .current_dir(d)
        .env("PATH", path)
        .args(["scripts/harness-quick.sh", "--plan", "HEAD"])
        .output()
        .expect("run script")
}

#[test]
fn delta_is_read_nul_safe_and_newline_paths_are_refused() {
    // (label, setup, expected exit code, expected stdout)
    type Setup = fn(&Path);
    let cases: Vec<(&str, Setup, i32, &str)> = vec![
        (
            "untracked path with space",
            |d| write(d, "assets/my notes.txt", "x\n"),
            0,
            "full assets/my notes.txt\n",
        ),
        (
            "untracked non-ASCII path",
            |d| write(d, "assets/näme ü.txt", "x\n"),
            0,
            "full assets/näme ü.txt\n",
        ),
        (
            "uncommitted edit of tracked path with space",
            |d| write(d, "assets/kept notes.txt", "changed\n"),
            0,
            "full assets/kept notes.txt\n",
        ),
        (
            "uncommitted deletion of tracked non-ASCII path",
            |d| fs::remove_file(d.join("assets/gone ü.txt")).unwrap(),
            0,
            "full assets/gone ü.txt\n",
        ),
        ("empty delta", |_| {}, 0, "nothing selected\n"),
        (
            "untracked path with newline",
            |d| write(d, "docs/a\nb.md", "x\n"),
            2,
            "",
        ),
    ];

    for (label, setup, code, stdout) in cases {
        let td = scratch();
        setup(td.path());
        let out = plan(td.path());
        let got = String::from_utf8_lossy(&out.stdout).into_owned();
        assert_eq!(
            out.status.code(),
            Some(code),
            "{label}: exit code; stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(got, stdout, "{label}: stdout");
    }
}
