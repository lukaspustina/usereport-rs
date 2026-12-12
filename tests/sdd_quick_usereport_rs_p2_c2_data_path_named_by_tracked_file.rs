//! Tests for SDD `specs/features/quick-usereport-rs/spec.md` Phase 2, criterion 2 (Req 10).
//! GIVEN a changed data path `docs/a.md` WHEN `--plan <base>` runs THEN a tracked non-Rust file
//! naming it (boundary rule) selects `full docs/a.md`; a file naming only `docs/a.md.bak`, or the
//! path naming itself, selects `nothing selected`.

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
fn tracked_non_rust_file_naming_a_data_path_selects_full_contract() {
    // (label, other tracked file, its content, expected --plan stdout)
    let cases: [(&str, &str, &str, &str); 5] = [
        (
            "named at end of line",
            "config/list.txt",
            "docs/a.md\n",
            "full docs/a.md\n",
        ),
        (
            "named before a space",
            "config/list.txt",
            "see docs/a.md here\n",
            "full docs/a.md\n",
        ),
        (
            "only a longer name",
            "config/list.txt",
            "docs/a.md.bak\n",
            "nothing selected\n",
        ),
        (
            "only a dashed name",
            "config/list.txt",
            "docs/a.md-old\n",
            "nothing selected\n",
        ),
        (
            "changed file names itself",
            "docs/a.md",
            "docs/a.md\n",
            "nothing selected\n",
        ),
    ];

    for (label, other, content, expected) in cases {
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
            &fs::read_to_string(&script).expect("scripts/harness-quick.sh exists"),
        );
        write(&repo, "docs/a.md", "# a\n");
        if other != "docs/a.md" {
            write(&repo, other, content);
        }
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

        // The changed data path is docs/a.md; the other file is already tracked at the base.
        write(
            &repo,
            "docs/a.md",
            if other == "docs/a.md" { content } else { "# a changed\n" },
        );

        let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
        let output = Command::new("sh")
            .current_dir(&repo)
            .env("PATH", path)
            .args(["scripts/harness-quick.sh", "--plan", &base])
            .output()
            .expect("run script");

        assert!(
            output.status.success(),
            "{label}: expected exit 0, got {:?}; stderr: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(stdout, expected, "{label}");
    }
}
