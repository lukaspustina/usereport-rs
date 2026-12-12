//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 2, criterion 14 (Req 10).
//! GIVEN `tests/reads.rs` names `docs/a.md` and tracked `CLAUDE.md` names it too WHEN `docs/a.md`
//! changes THEN `--plan` prints `full docs/a.md` (and no `test reads` line), and the real run
//! calls only `just harness-verify` (no cargo call).

use std::fs;
use std::path::Path;
use std::process::Command;

const GIT_ID: [&str; 8] = [
    "-c",
    "user.name=test",
    "-c",
    "user.email=test@example.com",
    "-c",
    "commit.gpgsign=false",
    "-c",
    "core.hooksPath=/dev/null",
];

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(GIT_ID)
        .args(args)
        .current_dir(dir)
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

fn write_stub(bin: &Path, name: &str, log: &Path) {
    let path = bin.join(name);
    fs::write(
        &path,
        format!("#!/bin/sh\necho \"$*\" >> '{}'\nexit 0\n", log.display()),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
fn data_path_named_by_test_and_tracked_file_selects_full_contract() {
    let tmp = tempfile::TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    let bin = tmp.path().join("bin");
    fs::create_dir_all(&repo).unwrap();
    fs::create_dir_all(&bin).unwrap();
    let cargo_log = tmp.path().join("cargo.log");
    let just_log = tmp.path().join("just.log");
    write_stub(&bin, "cargo", &cargo_log);
    write_stub(&bin, "just", &just_log);

    git(&repo, &["init", "-q"]);
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/harness-quick.sh");
    write(
        &repo,
        "scripts/harness-quick.sh",
        &fs::read_to_string(&script).expect("scripts/harness-quick.sh exists"),
    );
    write(&repo, "docs/a.md", "# a\n");
    write(
        &repo,
        "tests/reads.rs",
        "#[test]\nfn r() { let _ = include_str!(\"../docs/a.md\"); }\n",
    );
    write(&repo, "CLAUDE.md", "See docs/a.md for details.\n");
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    let base = git(&repo, &["rev-parse", "HEAD"]);

    write(&repo, "docs/a.md", "# a changed\n");
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "change doc"]);

    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());

    let plan = Command::new("sh")
        .current_dir(&repo)
        .env("PATH", &path)
        .args(["scripts/harness-quick.sh", "--plan", &base])
        .output()
        .expect("run plan");
    assert!(
        plan.status.success(),
        "plan failed: {}",
        String::from_utf8_lossy(&plan.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&plan.stdout), "full docs/a.md\n");

    let run = Command::new("sh")
        .current_dir(&repo)
        .env("PATH", &path)
        .args(["scripts/harness-quick.sh", &base])
        .output()
        .expect("run script");
    assert!(
        run.status.success(),
        "run failed: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        fs::read_to_string(&just_log).unwrap_or_default().trim(),
        "harness-verify"
    );
    assert!(
        !cargo_log.exists(),
        "cargo must not be called: {:?}",
        fs::read_to_string(&cargo_log)
    );
}
