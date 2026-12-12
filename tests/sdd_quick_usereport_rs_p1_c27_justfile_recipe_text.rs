//! Tests for spec `specs/features/quick-usereport-rs/spec.md` Phase 1, criterion 27.
//! GIVEN the real repository's `justfile` WHEN read THEN it holds a recipe line
//! `harness-quick base:` whose indented body runs `scripts/harness-quick.sh {{base}}`,
//! and `scripts/harness-quick.sh` exists. A text check: the CI test job installs no `just`.

use std::path::Path;

const REPO_ROOT: &str = env!("CARGO_MANIFEST_DIR");

#[test]
fn justfile_recipe_harness_quick_runs_the_script_with_base() {
    let justfile = std::fs::read_to_string(Path::new(REPO_ROOT).join("justfile")).expect("justfile must be readable");
    let lines: Vec<&str> = justfile.lines().collect();

    let header = lines
        .iter()
        .position(|l| l.trim_end() == "harness-quick base:")
        .expect("justfile must hold a recipe line `harness-quick base:`");

    let body: Vec<&str> = lines[header + 1..]
        .iter()
        .take_while(|l| l.starts_with(' ') || l.starts_with('\t') || l.trim().is_empty())
        .copied()
        .filter(|l| !l.trim().is_empty())
        .collect();

    assert!(
        body.iter().any(|l| l.contains("scripts/harness-quick.sh {{base}}")),
        "recipe body must run `scripts/harness-quick.sh {{{{base}}}}`; body was:\n{}",
        body.join("\n")
    );

    assert!(
        Path::new(REPO_ROOT).join("scripts/harness-quick.sh").is_file(),
        "scripts/harness-quick.sh must exist"
    );
}
