//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 2, criterion 8.
//! GIVEN `tests/reads.rs` names `NOTES.md.bak` and no file names `NOTES.md`
//! WHEN the root-level `NOTES.md` changes THEN `--plan` prints `nothing selected`.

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
fn root_level_data_path_named_only_by_longer_name_selects_nothing() {
    let repo = tempfile::TempDir::new().expect("repo dir");
    let bin = tempfile::TempDir::new().expect("bin dir");
    let r = repo.path();

    git(r, &["init", "-q"]);
    fs::create_dir_all(r.join("scripts")).unwrap();
    fs::create_dir_all(r.join("tests")).unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"),
        r.join("scripts/harness-quick.sh"),
    )
    .expect("copy scripts/harness-quick.sh");
    fs::write(
        r.join("tests/reads.rs"),
        "fn main() {\n    let _ = std::fs::read(\"NOTES.md.bak\");\n}\n",
    )
    .unwrap();
    fs::write(r.join("NOTES.md"), "base\n").unwrap();
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "base"]);
    let base = git(r, &["rev-parse", "HEAD"]);

    fs::write(r.join("NOTES.md"), "changed\n").unwrap();
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "delta"]);

    let path = format!("{}:{}", bin.path().display(), std::env::var("PATH").unwrap_or_default());
    let out = Command::new("sh")
        .current_dir(r)
        .env("PATH", path)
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
