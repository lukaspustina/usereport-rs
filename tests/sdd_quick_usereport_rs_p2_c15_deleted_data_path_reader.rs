//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 2, criterion 15.
//! GIVEN a deleted `docs/gone.md` (committed in base, deleted in the working tree) named only by
//! `tests/reads.rs` WHEN `--plan <base>` runs THEN it prints `test reads` and no `full` line.

use std::fs;
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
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
fn deleted_data_path_named_only_by_a_test_selects_that_test() {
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
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).unwrap();
    }

    git(&repo, &["init", "-q"]);
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh");
    write(
        &repo,
        "scripts/harness-quick.sh",
        &fs::read_to_string(&script).expect("scripts/harness-quick.sh exists"),
    );
    write(&repo, "docs/gone.md", "# gone\n");
    write(
        &repo,
        "tests/reads.rs",
        "#[test]\nfn t() {\n    let _ = std::fs::read_to_string(\"docs/gone.md\");\n}\n",
    );
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    let base = git(&repo, &["rev-parse", "HEAD"]);

    fs::remove_file(repo.join("docs/gone.md")).unwrap();

    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
    let out = Command::new("sh")
        .current_dir(&repo)
        .env("PATH", path)
        .args(["scripts/harness-quick.sh", "--plan", &base])
        .output()
        .expect("run script");

    assert!(
        out.status.success(),
        "expected exit 0, stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout), "test reads\n");
}
