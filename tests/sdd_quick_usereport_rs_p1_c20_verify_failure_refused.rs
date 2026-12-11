//! Tests for spec `specs/features/quick-usereport-rs/spec.md` Phase 1, criterion 20.
//! GIVEN a stub just that fails on `harness-verify` and a changed `src/lib.rs`
//! WHEN the script runs THEN the first line is `harness-quick: refused: harness-verify`
//! and the exit code is 1.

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
    assert!(out.status.success(), "git {:?} failed: {:?}", args, out);
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

#[test]
fn failing_harness_verify_is_refused_with_exit_1() {
    let tmp = tempfile::TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    let bin = tmp.path().join("bin");
    fs::create_dir_all(repo.join("scripts")).unwrap();
    fs::create_dir_all(repo.join("src")).unwrap();
    fs::create_dir_all(&bin).unwrap();

    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh");
    fs::copy(&script, repo.join("scripts/harness-quick.sh")).expect("copy harness-quick.sh");

    let log = tmp.path().join("calls.log");
    let ok = format!("#!/bin/sh\necho \"$*\" >> '{}'\nexit 0\n", log.display());
    let failing_just = format!(
        "#!/bin/sh\necho \"just $*\" >> '{}'\ncase \"$*\" in *harness-verify*) exit 1;; esac\nexit 0\n",
        log.display()
    );
    for (name, body) in [("cargo", ok.as_str()), ("just", failing_just.as_str())] {
        let p = bin.join(name);
        fs::write(&p, body).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

    git(&repo, &["init", "-q"]);
    fs::write(repo.join("src/lib.rs"), "// base\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    let base = git(&repo, &["rev-parse", "HEAD"]);

    fs::write(repo.join("src/lib.rs"), "// changed\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "change"]);

    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
    let out = Command::new("sh")
        .current_dir(&repo)
        .env("PATH", path)
        .args(["scripts/harness-quick.sh", &base])
        .output()
        .expect("run script");

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout.lines().next(),
        Some("harness-quick: refused: harness-verify"),
        "stdout was: {stdout:?}"
    );
    assert_eq!(out.status.code(), Some(1));
}
