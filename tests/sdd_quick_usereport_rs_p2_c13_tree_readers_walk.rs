//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 2, criterion 13 (Req 11).
//! GIVEN the tree-reader list holds `walk` WHEN any data path changes
//! THEN `--plan` prints `test walk`.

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
fn tree_reader_walk_is_planned_when_an_unnamed_data_path_changes() {
    let tmp = tempfile::TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    let bin = tmp.path().join("bin");
    fs::create_dir_all(&repo).unwrap();
    fs::create_dir_all(&bin).unwrap();

    for name in ["cargo", "just"] {
        let stub = bin.join(name);
        fs::write(&stub, "#!/bin/sh\nexit 0\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

    let original = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"))
        .expect("scripts/harness-quick.sh exists");
    let rewritten: String = original
        .split_inclusive('\n')
        .map(|l| {
            if l.starts_with("TREE_READERS=") {
                "TREE_READERS=\"walk\"\n".to_string()
            } else {
                l.to_string()
            }
        })
        .collect();
    assert_ne!(
        rewritten, original,
        "script must hold a `TREE_READERS=...` assignment line"
    );

    git(&repo, &["init", "-q"]);
    write(&repo, "scripts/harness-quick.sh", &rewritten);
    write(&repo, "skills/z/SKILL.md", "# z\n");
    write(&repo, "tests/walk.rs", "// walk\n");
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

    write(&repo, "skills/z/SKILL.md", "# z changed\n");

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
    assert_eq!(String::from_utf8_lossy(&output.stdout), "test walk\n");
}
