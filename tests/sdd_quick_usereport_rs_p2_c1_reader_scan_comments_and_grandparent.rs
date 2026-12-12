//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 2, criterion 1 (Req 9).
//! GIVEN changed data files WHEN `--plan` runs THEN a path named only in a `///` doc comment and a
//! path whose grandparent directory is the only mention select nothing, while a path named in a
//! `/* ... */` block comment selects the reading test target.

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
fn reader_scan_skips_doc_comments_and_grandparents_but_scans_block_comments() {
    let tmp = tempfile::TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    fs::create_dir_all(&repo).unwrap();

    git(&repo, &["init", "-q"]);
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh");
    write(
        &repo,
        "scripts/harness-quick.sh",
        &fs::read_to_string(&script).expect("scripts/harness-quick.sh exists"),
    );
    write(&repo, "docs/c.md", "c\n");
    write(&repo, "docs/d.md", "d\n");
    write(&repo, "skills/g/h/i.md", "i\n");
    write(&repo, "tests/doc_comment.rs", "/// reads docs/c.md\nfn f() {}\n");
    write(&repo, "tests/block.rs", "/* docs/d.md */\nfn f() {}\n");
    write(&repo, "tests/grand.rs", "fn f() { let _ = \"skills/g/\"; }\n");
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

    write(&repo, "docs/c.md", "c changed\n");
    write(&repo, "docs/d.md", "d changed\n");
    write(&repo, "skills/g/h/i.md", "i changed\n");

    let output = Command::new("sh")
        .current_dir(&repo)
        .args(["scripts/harness-quick.sh", "--plan", &base])
        .output()
        .expect("run script");

    assert!(
        output.status.success(),
        "expected exit 0, got {:?}; stderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "test block\n");
}
