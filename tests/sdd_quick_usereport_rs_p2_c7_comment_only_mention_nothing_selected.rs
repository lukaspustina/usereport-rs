//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 2, criterion 7.
//! GIVEN the only mention of `docs/notes.md` is a `// docs/notes.md` comment line in
//! `tests/reads.rs` WHEN `docs/notes.md` changes THEN `--plan <base>` prints `nothing selected`.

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

#[test]
fn comment_only_mention_of_data_path_prints_nothing_selected() {
    let repo = tempfile::TempDir::new().expect("repo dir");
    let r = repo.path();

    git(r, &["init", "-q"]);
    fs::create_dir_all(r.join("scripts")).unwrap();
    fs::create_dir_all(r.join("docs")).unwrap();
    fs::create_dir_all(r.join("tests")).unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"),
        r.join("scripts/harness-quick.sh"),
    )
    .expect("copy scripts/harness-quick.sh");
    fs::write(r.join("docs/notes.md"), "old\n").unwrap();
    fs::write(r.join("tests/reads.rs"), "// docs/notes.md\n#[test]\nfn t() {}\n").unwrap();
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "base"]);
    let base = git(r, &["rev-parse", "HEAD"]);

    fs::write(r.join("docs/notes.md"), "new\n").unwrap();
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "delta"]);

    let out = Command::new("sh")
        .current_dir(r)
        .args(["scripts/harness-quick.sh", "--plan", &base])
        .output()
        .expect("run script");

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "expected exit 0, got {:?}; stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(stdout.trim_end(), "nothing selected", "got: {:?}", stdout);
}
