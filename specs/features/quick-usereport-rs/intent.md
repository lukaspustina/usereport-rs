# Intent: quick-usereport-rs

Required, and approved before the spec: it agrees the problem, the outcome and the scope first.

## Problem

usereport-rs has no `harness-quick` recipe, so `harness verify --quick`, Confirm RED in every
implement phase, the pre-ok verify in review and Markdown-only landings all fall back to the full
contract (`just harness-verify`: fmt-check, clippy over all targets, the whole suite of about 385
tests). A code block runs that full contract about five times, which wastes the operator's and the
agents' time on every change, however small.

## Outcome

`just harness-quick <base>` exists in the root justfile and honours harness's quick contract: it
checks only the delta from `<base>` to the working tree, runs the narrowest test and lint targets
that cover it, and exits 0 green, 1 with a first line `harness-quick: refused: ...` on a failing
check, 2 when it cannot decide. Check: `harness verify --quick` on a branch that changes one test
file runs that test target only, a change to a global input runs every target, and a deliberately
failing test yields exit 1 with the refused line.

## Scope

- Delta detection from `<base>`
    Committed, uncommitted tracked (deletions, both sides of a rename) and untracked files from
    `git ls-files --others --exclude-standard`.
- Path-to-target map
    A changed `tests/<name>.rs` runs `--test <name>`; a change under `src/` runs the lib and bin
    unit tests plus every integration test (the crate is one unit; dependants are all of tests/).
    Lint (fmt-check, clippy) runs on every Rust change.
- Global inputs run everything
    justfile, Cargo.toml, Cargo.lock, rust-toolchain.toml, .rustfmt.toml, .github/workflows,
    harness.toml/adlc.toml, and the fixtures tests read (contrib/, rules/, docs/schemas/,
    skills/*/fixtures).
- Markdown reader scan
    A changed Markdown file selects the tests whose source names its path or parent directory,
    plus any tree-walking test; one whose path another tracked file names (CLAUDE.md, AGENTS.md,
    an index) falls back to the whole suite.
- Block files run harness checks only
    specs/ and .harness/ records run no cargo target.
- Unknown paths run the full contract
    A path the map does not know runs every target, never nothing.
- Exit codes and refused line
    0, 1 with `harness-quick: refused:` first line, 2 when undecidable.

## Non-goals

- No change to harness-verify
    The full contract recipe and its commands stay as they are.
- No per-module unit test selection
    src/ is one crate; mapping src files to single unit-test modules is not attempted.
- No fast-compile recipe
    docs/architecture.md rules it out; the quick recipe uses the same features and profile.
- No CI change
    ci.yml keeps running the full set; `no-ci` keeps the local hooks as gate.
- No network recipes
    audit, deny, machete stay in `just check`, never in the quick path.

## Decisions taken

- Shell script plus thin recipe, as in pdt and site-radiant: keeps the justfile readable (agent, to confirm)
- Markdown reader scan, not whole suite per Markdown change: operator decision for every repository (operator, 2026-12-08)
- Markdown path named by another tracked file falls back to the whole suite: auspex review F1, a false green (operator, 2026-12-08)
- Unknown path runs the full contract, never nothing (operator, 2026-12-07)

## Open questions

- Where the logic lives: scripts/harness-quick.sh or inline in the justfile. Recommendation: scripts/harness-quick.sh, as in site-radiant (Rust), the recipe calling it with `<base>`.
- Whether a src/ change runs all integration tests or only those naming the changed module. Recommendation: all of tests/ plus unit tests; a module-name scan risks false greens through re-exports.

## Affected users and systems

The operator and every agent session in this repository (implement, review, landings), through
`harness verify --quick` and Confirm RED. Touches only this repository's justfile and a new
script; no runtime behaviour of usereport changes.

## Constraints

- Must follow harness's quick contract (`harness help verify`, GETTING-STARTED.md on harness-quick).
- All cargo calls go through the same flags as the contract (`--all-features`, `-D warnings`).
- No network access in the quick path.
- Never a false green: when in doubt, run more.

## Task

Operator decision 2026-12-07: development in every repository must waste less time. This repository has no harness-quick recipe, so every code block runs the full contract about five times (Confirm RED in each phase, the pre-ok verify in review), and harness verify --quick, Confirm RED and Markdown landings fall back to the full contract. Build a recipe harness-quick <base> in the root justfile.

What the recipe must do (harness's contract for it, see harness help verify and GETTING-STARTED.md on harness-quick): check the delta from <base> to the working tree (committed, uncommitted tracked including deletions and both sides of a rename, and untracked files from git ls-files --others --exclude-standard); map each changed path to the narrowest test and lint targets that cover it; run every target when a global input changed (justfile, lockfiles, toolchain pins, CI workflows, harness.toml or adlc.toml, shared config or fixtures the tests read); exit 0 when green, 1 with a first line starting 'harness-quick: refused:' when a check fails, 2 when it cannot decide. A changed Markdown file selects the tests whose source names the changed path or its parent directory (a reader scan, operator decision 2026-12-08, as in pdt and site-radiant), plus any test that walks the whole tree; a changed or deleted Markdown file whose path another tracked file names (CLAUDE.md, AGENTS.md, an index) falls back to the whole suite, since a test may read the path from that file (auspex review F1, a false green); block files (specs, records) run only harness's own checks. A path the map does not know runs the full contract's targets, never nothing. Reference implementation: adlc's justfile recipe harness-quick and internal/quick (the global-input list, the closure over dependants).

Source and figures: ~/.local/state/adlc-speed/m_1206/LOCAL-SCOPE.md (section 9) and repos_all.md beside it; the landed recipes of adlc, pdt (scripts/harness-quick.sh) and site-radiant (scripts/harness-quick.sh) are working models for a Go, a mixed Makefile and a Rust repository.

Write the intent yourself in the template shape (Scope and Non-goals items open with a headline of at most 40 columns) and halt for intent approval; the coordinator shows it to the operator. Never open an AskUserQuestion dialog. Other sessions may work in this repository: resolve rebase conflicts yourself, keeping both sides. Halt and report to speed at every gate.
