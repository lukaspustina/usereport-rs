//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 1, criterion C21.
//! GIVEN a base `deadbeef` that does not resolve WHEN harness-quick runs THEN it prints
//! `harness-quick: could not check: ...` and exits 2; no argument, `--plan` alone or two
//! bases exit 2 as well.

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
    assert!(status.success(), "git {args:?} failed");
}

fn write_stub(bin: &Path, name: &str, body: &str) {
    let path = bin.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("write stub");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod stub");
    }
}

#[test]
fn unresolvable_base_and_bad_arguments_exit_2() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let repo = tmp.path().join("repo");
    let bin = tmp.path().join("bin");
    let log = tmp.path().join("calls.log");
    fs::create_dir_all(repo.join("scripts")).unwrap();
    fs::create_dir_all(repo.join("tests")).unwrap();
    fs::create_dir_all(&bin).unwrap();

    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"),
        repo.join("scripts/harness-quick.sh"),
    )
    .expect("copy script");
    fs::write(repo.join("tests/foo.rs"), "// base\n").unwrap();

    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);

    let log_s = log.display();
    write_stub(&bin, "cargo", &format!("echo \"cargo $*\" >> '{log_s}'\nexit 0"));
    write_stub(&bin, "just", &format!("echo \"just $*\" >> '{log_s}'\nexit 0"));
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());

    let cases: [(&[&str], bool); 4] = [
        (&["deadbeef"], true),
        (&[], false),
        (&["--plan"], false),
        (&["HEAD", "HEAD"], false),
    ];
    for (args, needs_prefix) in cases {
        let output = Command::new("sh")
            .current_dir(&repo)
            .env("PATH", &path)
            .arg("scripts/harness-quick.sh")
            .args(args)
            .output()
            .expect("run script");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(
            output.status.code(),
            Some(2),
            "args {args:?}: stdout {stdout:?} stderr {stderr:?}"
        );
        if needs_prefix {
            let all = format!("{stdout}{stderr}");
            assert!(
                all.lines().any(|l| l.starts_with("harness-quick: could not check:")),
                "args {args:?}: missing prefix, stdout {stdout:?} stderr {stderr:?}"
            );
        }
    }
}
