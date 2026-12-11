//! Tests for spec `specs/features/quick-usereport-rs/spec.md` Phase 1, criterion 1.
//! GIVEN the root justfile WHEN read as text THEN it has a recipe `harness-quick base:`
//! with exactly one `# ...` doc comment line directly above it, whose body runs
//! `scripts/harness-quick.sh {{base}}`.

use std::path::Path;

const REPO_ROOT: &str = env!("CARGO_MANIFEST_DIR");

#[test]
fn justfile_has_documented_harness_quick_recipe_running_the_script() {
    let content = std::fs::read_to_string(Path::new(REPO_ROOT).join("justfile")).expect("failed to read justfile");
    let lines: Vec<&str> = content.lines().collect();

    let idx = lines
        .iter()
        .position(|l| l.trim_end() == "harness-quick base:")
        .expect("justfile must contain a recipe line `harness-quick base:`");

    assert!(idx >= 1, "recipe must have a doc comment line above it");
    let doc = lines[idx - 1];
    assert!(
        doc.starts_with("# ") && doc.trim().len() > 1,
        "line directly above the recipe must be a `# ...` doc comment, got: {doc:?}"
    );
    assert!(
        idx < 2 || !lines[idx - 2].starts_with('#'),
        "the doc comment must be one line, but the line above it is also a comment: {:?}",
        lines[idx - 2]
    );

    let body: Vec<&str> = lines[idx + 1..]
        .iter()
        .take_while(|l| l.starts_with(' ') || l.starts_with('\t'))
        .map(|l| l.trim())
        .collect();
    assert!(
        body.contains(&"scripts/harness-quick.sh {{base}}"),
        "recipe body must run `scripts/harness-quick.sh {{{{base}}}}`, got: {body:?}"
    );
}
