//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 2, criterion 4 (Req 9).
//! GIVEN `tests/reads.rs` contains `include_str!("../skills/a/SKILL.md")` WHEN `skills/a/SKILL.md`
//! changes and `--plan` runs THEN it prints `test reads` and no `full` line.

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
fn data_path_read_only_by_a_test_via_include_str_selects_that_test_and_no_full() {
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
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh");
    write(
        &repo,
        "scripts/harness-quick.sh",
        &fs::read_to_string(&script).expect("scripts/harness-quick.sh exists"),
    );
    write(
        &repo,
        "tests/reads.rs",
        "const S: &str = include_str!(\"../skills/a/SKILL.md\");\n",
    );
    write(&repo, "skills/a/SKILL.md", "# skill\n");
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

    write(&repo, "skills/a/SKILL.md", "# skill changed\n");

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
    assert_eq!(String::from_utf8_lossy(&output.stdout), "test reads\n");
}
