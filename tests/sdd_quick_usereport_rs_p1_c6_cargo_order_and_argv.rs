//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 1, requirement 6.
//! GIVEN changed test targets WHEN `scripts/harness-quick.sh` runs THEN cargo is called as
//! `fmt --check`, `clippy ... -- -D warnings`, `test ...` in that order, one `--test` per sorted
//! stem, and the first failing call stops the run with its refusal line.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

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

fn write_stub(bin: &Path, name: &str) {
    let path = bin.join(name);
    let body = format!(
        "#!/bin/sh\necho \"{name} $*\" >> \"$STUB_LOG\"\n\
         echo \"stub {name} output\"\n\
         if [ \"$1\" = \"$STUB_FAIL_ON\" ]; then exit 1; fi\nexit 0\n"
    );
    fs::write(&path, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn run_case(fail_on: &str) -> (Output, Vec<String>) {
    let tmp = tempfile::TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    let bin = tmp.path().join("bin");
    fs::create_dir_all(repo.join("scripts")).unwrap();
    fs::create_dir_all(repo.join("tests")).unwrap();
    fs::create_dir_all(&bin).unwrap();
    let log = tmp.path().join("calls.log");
    fs::write(&log, "").unwrap();

    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh"),
        repo.join("scripts/harness-quick.sh"),
    )
    .expect("scripts/harness-quick.sh exists");
    fs::write(repo.join("tests/foo.rs"), "// base\n").unwrap();
    fs::write(repo.join("tests/bar.rs"), "// base\n").unwrap();
    git(&repo_init(&repo), &["add", "-A"]);
    git(&repo, &["commit", "-m", "base"]);

    fs::write(repo.join("tests/foo.rs"), "// changed\n").unwrap();
    fs::write(repo.join("tests/bar.rs"), "// changed\n").unwrap();
    fs::write(repo.join("tests/aaa.rs"), "// new\n").unwrap();

    write_stub(&bin, "cargo");
    write_stub(&bin, "just");

    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let out = Command::new("sh")
        .current_dir(&repo)
        .args(["scripts/harness-quick.sh", "HEAD"])
        .env("PATH", path)
        .env("STUB_LOG", &log)
        .env("STUB_FAIL_ON", fail_on)
        .output()
        .expect("run script");
    let calls = fs::read_to_string(&log).unwrap().lines().map(String::from).collect();
    (out, calls)
}

fn repo_init(repo: &Path) -> std::path::PathBuf {
    git(repo, &["init", "-q"]);
    repo.to_path_buf()
}

#[test]
fn cargo_calls_run_in_order_with_exact_argv_and_stop_at_first_failure() {
    let fmt = "cargo fmt --check";
    let clippy = "cargo clippy --all-features --test aaa --test bar --test foo -- -D warnings";
    let test = "cargo test --all-features --no-fail-fast --test aaa --test bar --test foo";

    // (failing cargo subcommand, expected calls, expected first stdout line, expected exit code)
    let table: [(&str, Vec<&str>, &str, i32); 4] = [
        (
            "",
            vec![fmt, clippy, test],
            "harness-quick: passed: fmt-check clippy test aaa bar foo",
            0,
        ),
        ("fmt", vec![fmt], "harness-quick: refused: fmt-check", 1),
        ("clippy", vec![fmt, clippy], "harness-quick: refused: clippy", 1),
        (
            "test",
            vec![fmt, clippy, test],
            "harness-quick: refused: test aaa bar foo",
            1,
        ),
    ];

    for (fail_on, expected_calls, expected_line, expected_code) in table {
        let (out, calls) = run_case(fail_on);
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(expected_code), "fail_on={fail_on:?}: {stdout}");
        assert_eq!(calls, expected_calls, "fail_on={fail_on:?}: cargo calls");
        let want_line = |l: &str| l == expected_line;
        if expected_code == 1 {
            assert_eq!(stdout.lines().next(), Some(expected_line), "fail_on={fail_on:?}");
        } else {
            assert!(stdout.lines().any(want_line), "fail_on={fail_on:?}: {stdout}");
        }
    }
}
