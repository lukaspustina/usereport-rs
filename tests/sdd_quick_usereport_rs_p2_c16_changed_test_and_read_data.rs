//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 2, criterion 16.
//! GIVEN a changed `tests/foo.rs` and a changed `skills/a/SKILL.md` read by `tests/reads.rs`
//! WHEN `--plan` runs THEN it prints `test foo` and `test reads` and no `full` line.

use std::fs;
use std::path::Path;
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

fn write(dir: &Path, rel: &str, content: &str) {
    let p = dir.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, content).unwrap();
}

#[test]
fn changed_test_and_data_file_read_by_a_test_plan_only_test_lines() {
    let repo = tempfile::TempDir::new().unwrap();
    let root = repo.path();

    git(root, &["init", "-q"]);
    write(
        root,
        "scripts/harness-quick.sh",
        &fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"))
            .expect("scripts/harness-quick.sh exists"),
    );
    write(root, "tests/foo.rs", "// foo\n");
    write(
        root,
        "tests/reads.rs",
        "const S: &str = include_str!(\"../skills/a/SKILL.md\");\n",
    );
    write(root, "skills/a/SKILL.md", "# a\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "base"]);
    let base = git(root, &["rev-parse", "HEAD"]);

    write(root, "tests/foo.rs", "// foo changed\n");
    write(root, "skills/a/SKILL.md", "# a changed\n");

    let out = Command::new("sh")
        .args(["scripts/harness-quick.sh", "--plan", &base])
        .current_dir(root)
        .output()
        .expect("run script");

    assert!(
        out.status.success(),
        "expected exit 0, got {:?}; stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout), "test foo\ntest reads\n");
}
