//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 2, criterion 6.
//! GIVEN no file names `docs/notes.md` or `docs/` WHEN `docs/notes.md` changes
//! THEN `scripts/harness-quick.sh --plan <base>` prints `nothing selected`, exits 0
//! and makes no cargo or just call.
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
fn unnamed_data_path_change_plans_nothing_selected_without_cargo_or_just() {
    let repo = tempfile::TempDir::new().expect("repo dir");
    let bin = tempfile::TempDir::new().expect("bin dir");
    let r = repo.path();

    git(r, &["init", "-q"]);
    fs::create_dir_all(r.join("scripts")).unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"),
        r.join("scripts/harness-quick.sh"),
    )
    .expect("copy scripts/harness-quick.sh");
    // The copied script must not itself name the path, or requirement 10 would select it.
    let script = fs::read_to_string(r.join("scripts/harness-quick.sh")).unwrap();
    assert!(!script.contains("docs/notes.md"), "script names docs/notes.md");
    fs::create_dir_all(r.join("docs")).unwrap();
    fs::write(r.join("docs/notes.md"), "one\n").unwrap();
    fs::write(r.join("README.md"), "base\n").unwrap();
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "base"]);
    let base = git(r, &["rev-parse", "HEAD"]);

    fs::write(r.join("docs/notes.md"), "two\n").unwrap();
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", "delta"]);

    let log = bin.path().join("calls.log");
    for name in ["cargo", "just"] {
        let p = bin.path().join(name);
        fs::write(
            &p,
            format!("#!/bin/sh\necho \"{name} $*\" >> '{}'\nexit 0\n", log.display()),
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
    }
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
    let calls = fs::read_to_string(&log).unwrap_or_default();
    assert_eq!(calls, "", "expected no cargo or just call, got: {:?}", calls);
}
