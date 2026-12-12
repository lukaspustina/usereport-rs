//! Tests for spec `specs/features/quick-usereport-rs/spec.md` Phase 1, requirement 7.
//! GIVEN a scratch repository with stub `cargo` and `just` WHEN `scripts/harness-quick.sh <base>`
//! selects nothing, test targets or the full contract THEN stdout is exactly the success line
//! and the exit code is 0.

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
        "git {args:?} failed: {}",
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
fn success_prints_expected_line_and_exits_zero() {
    // (name, files written after the base commit, expected stdout)
    let cases: [(&str, &[&str], &str); 3] = [
        ("empty delta", &[], "harness-quick: nothing selected"),
        (
            "test targets",
            &["tests/foo.rs", "tests/bar.rs"],
            "harness-quick: passed: fmt-check clippy test bar foo",
        ),
        (
            "full contract",
            &["src/lib.rs"],
            "harness-quick: passed: harness-verify",
        ),
    ];

    for (name, changed, expected) in cases {
        let repo = tempfile::TempDir::new().unwrap();
        let bins = tempfile::TempDir::new().unwrap();
        let log = bins.path().join("calls.log");

        let script = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"))
            .expect("scripts/harness-quick.sh exists");
        write(repo.path(), "scripts/harness-quick.sh", &script);
        write(repo.path(), "src/lib.rs", "// base\n");
        write(repo.path(), "tests/base.rs", "// base\n");
        git(repo.path(), &["init", "-q"]);
        git(repo.path(), &["add", "-A"]);
        git(repo.path(), &["commit", "-q", "-m", "base"]);
        let base = git(repo.path(), &["rev-parse", "HEAD"]);

        for f in changed {
            write(repo.path(), f, "// changed\n");
        }

        for tool in ["cargo", "just"] {
            let p = bins.path().join(tool);
            fs::write(
                &p,
                format!("#!/bin/sh\necho \"{tool} $*\" >> '{}'\nexit 0\n", log.display()),
            )
            .unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
            }
        }
        let path = format!(
            "{}:{}",
            bins.path().display(),
            std::env::var("PATH").unwrap_or_default()
        );

        let out = Command::new("sh")
            .current_dir(repo.path())
            .env("PATH", path)
            .args(["scripts/harness-quick.sh", &base])
            .output()
            .expect("run script");

        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{name}: stdout={stdout:?} stderr={:?}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(stdout.trim_end(), expected, "{name}: stdout mismatch");
    }
}
