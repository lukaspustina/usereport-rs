//! Tests for spec `specs/features/quick-usereport-rs/spec.md` Phase 1, requirement 2.
//! GIVEN scripts/harness-quick.sh WHEN the base is missing, an extra argument is given, the
//! directory is no git work tree, the base does not resolve, or just/cargo is not on PATH
//! THEN it exits 2 printing `harness-quick: could not check: <why>`; the script is POSIX sh.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SCRIPT_REL: &str = "scripts/harness-quick.sh";

fn script_source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(SCRIPT_REL)
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
}

fn commit(dir: &Path, msg: &str) {
    git(
        dir,
        &[
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
            "commit",
            "-q",
            "-m",
            msg,
        ],
    );
}

fn install_script(dir: &Path) {
    fs::create_dir_all(dir.join("scripts")).unwrap();
    fs::copy(script_source(), dir.join(SCRIPT_REL)).expect("copy scripts/harness-quick.sh");
}

fn stub(bin: &Path, name: &str) {
    let path = bin.join(name);
    fs::write(&path, "#!/bin/sh\nexit 0\n").unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

/// Scratch repo with a base commit and a second commit that changes Rust source.
fn scratch_repo() -> tempfile::TempDir {
    let td = tempfile::TempDir::new().unwrap();
    let d = td.path();
    git(d, &["init", "-q", "-b", "main"]);
    install_script(d);
    fs::create_dir_all(d.join("src")).unwrap();
    fs::write(d.join("src/lib.rs"), "pub fn a() {}\n").unwrap();
    git(d, &["add", "-A"]);
    commit(d, "base");
    fs::write(d.join("src/lib.rs"), "pub fn a() {}\npub fn b() {}\n").unwrap();
    git(d, &["add", "-A"]);
    commit(d, "change");
    td
}

struct Case {
    name: &'static str,
    args: &'static [&'static str],
    in_git: bool,
    stubs: &'static [&'static str],
    expect: &'static str,
}

#[test]
fn script_is_posix_sh_and_exits_2_with_could_not_check() {
    let src = fs::read_to_string(script_source()).expect("scripts/harness-quick.sh exists");
    assert_eq!(
        src.lines().next(),
        Some("#!/bin/sh"),
        "first line must be the sh shebang"
    );

    let cases = [
        Case {
            name: "missing base",
            args: &[],
            in_git: true,
            stubs: &["just", "cargo"],
            expect: "",
        },
        Case {
            name: "--plan alone",
            args: &["--plan"],
            in_git: true,
            stubs: &["just", "cargo"],
            expect: "",
        },
        Case {
            name: "extra argument",
            args: &["HEAD~1", "extra"],
            in_git: true,
            stubs: &["just", "cargo"],
            expect: "",
        },
        Case {
            name: "not a work tree",
            args: &["HEAD~1"],
            in_git: false,
            stubs: &["just", "cargo"],
            expect: "",
        },
        Case {
            name: "unresolvable base",
            args: &["no-such-ref"],
            in_git: true,
            stubs: &["just", "cargo"],
            expect: "",
        },
        Case {
            name: "cargo missing",
            args: &["HEAD~1"],
            in_git: true,
            stubs: &["just"],
            expect: "cargo not found",
        },
        Case {
            name: "just missing",
            args: &["HEAD~1"],
            in_git: true,
            stubs: &["cargo"],
            expect: "just not found",
        },
    ];

    for c in cases {
        let repo;
        let plain;
        let dir: &Path = if c.in_git {
            repo = scratch_repo();
            repo.path()
        } else {
            plain = tempfile::TempDir::new().unwrap();
            install_script(plain.path());
            plain.path()
        };
        let bin = tempfile::TempDir::new().unwrap();
        for s in c.stubs {
            stub(bin.path(), s);
        }
        let path = format!("{}:/usr/bin:/bin", bin.path().display());

        let out = Command::new("sh")
            .current_dir(dir)
            .env("PATH", path)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .arg(SCRIPT_REL)
            .args(c.args)
            .output()
            .expect("run sh");

        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            out.status.code(),
            Some(2),
            "{}: expected exit 2, output: {:?}",
            c.name,
            text
        );
        assert!(
            text.contains("harness-quick: could not check: "),
            "{}: missing diagnostic, output: {:?}",
            c.name,
            text
        );
        assert!(
            text.contains(c.expect),
            "{}: expected {:?} in {:?}",
            c.name,
            c.expect,
            text
        );
    }
}
