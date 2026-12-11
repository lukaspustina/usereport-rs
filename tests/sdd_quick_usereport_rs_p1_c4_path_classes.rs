//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 1, requirement 4.
//! GIVEN a delta path WHEN `--plan` runs THEN the path falls into exactly one class, first match
//! wins: block selects nothing, test selects its target, full-tests, data (full in Phase 1) and
//! full select the full contract.

use std::fs;
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
        .args(["-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"])
        .args(args)
        .status()
        .expect("run git");
    assert!(status.success(), "git {:?} failed", args);
}

fn write(dir: &Path, rel: &str, body: &str) {
    let p = dir.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, body).unwrap();
}

/// One scratch repo per case: base holds the script and `tests/gone.rs`; the working tree then
/// adds, or for `DELETE` removes, exactly one path. Returns the `--plan` output lines.
fn plan_for(path: &str, delete: bool) -> Vec<String> {
    let tmp = tempfile::TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    let bin = tmp.path().join("bin");
    fs::create_dir_all(&repo).unwrap();
    fs::create_dir_all(&bin).unwrap();
    let log = tmp.path().join("calls.log");
    for tool in ["cargo", "just"] {
        let stub = bin.join(tool);
        fs::write(
            &stub,
            format!("#!/bin/sh\necho \"{tool} $*\" >> '{}'\nexit 0\n", log.display()),
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

    git(&repo, &["init", "-q"]);
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh");
    write(
        &repo,
        "scripts/harness-quick.sh",
        &fs::read_to_string(script).unwrap_or_default(),
    );
    write(&repo, "tests/gone.rs", "// gone\n");
    write(&repo, "base.txt", "base\n");
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);

    if delete {
        fs::remove_file(repo.join(path)).unwrap();
    } else {
        write(&repo, path, "changed\n");
    }

    let old_path = std::env::var("PATH").unwrap_or_default();
    let out = Command::new("sh")
        .current_dir(&repo)
        .env("PATH", format!("{}:{}", bin.display(), old_path))
        .args(["scripts/harness-quick.sh", "--plan", "HEAD"])
        .output()
        .expect("run sh");
    assert!(
        out.status.success(),
        "--plan for {path} exited non-zero, stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect()
}

#[test]
fn each_delta_path_falls_into_exactly_one_class_first_match_wins() {
    // (path, deleted, expected --plan lines)
    let cases: &[(&str, bool, &[&str])] = &[
        // block
        (".harness/m/x.txt", false, &["nothing selected"]),
        (".adlc/state.json", false, &["nothing selected"]),
        ("specs/a/plan.txt", false, &["nothing selected"]),
        // block beats data
        ("specs/x.md", false, &["nothing selected"]),
        // block beats test: not under tests/, so never a target
        (".harness/tests/foo.rs", false, &["nothing selected"]),
        // test
        ("tests/foo.rs", false, &["test foo"]),
        // full (tests): deleted, non-flat, non-rs; beats data for *.md
        ("tests/gone.rs", true, &["full tests/gone.rs"]),
        ("tests/x/y.rs", false, &["full tests/x/y.rs"]),
        ("tests/data.json", false, &["full tests/data.json"]),
        ("tests/x/README.md", false, &["full tests/x/README.md"]),
        // data: no file here reads them, so the reader scan (Phase 2) selects nothing
        ("README.md", false, &["nothing selected"]),
        ("docs/arch.txt", false, &["nothing selected"]),
        ("skills/a/SKILL.md", false, &["nothing selected"]),
        ("sub/docs/note.md", false, &["nothing selected"]),
        // full
        ("src/lib.rs", false, &["full src/lib.rs"]),
        ("LICENSE", false, &["full LICENSE"]),
        ("Cargo.lock", false, &["full Cargo.lock"]),
    ];

    for (path, delete, expected) in cases {
        let got = plan_for(path, *delete);
        let want: Vec<String> = expected.iter().map(|s| s.to_string()).collect();
        assert_eq!(got, want, "wrong --plan output for delta path {path}");
    }
}
