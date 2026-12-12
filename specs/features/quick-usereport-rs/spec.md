# Spec: harness-quick recipe for usereport-rs

Status: Done
Created: 2026-12-11
Finished: 2026-12-11

## Goal

`just harness-quick <base>` exists in the root justfile and runs `scripts/harness-quick.sh <base>`,
which checks the delta from `<base>` to the working tree with the narrowest checks that cover it:
a changed `tests/<name>.rs` runs fmt-check, clippy and `cargo test` for that test target only; a
Markdown or data file runs the test targets whose source names it, or the full contract when `src/`
or another tracked file names it, and nothing when no file names it; harness block files run
nothing; every other path runs the full contract `just harness-verify`. It exits 0 when green, 1
with a first line `harness-quick: refused: <check>` when a check fails, and 2 with
`harness-quick: could not check: <why>` when it cannot decide.

## Non-goals

- No change to `harness-verify`, `check` or any other existing recipe.
- No per-module selection inside `src/`: any change under `src/` runs the full contract.
- No fast-compile profile or feature subset (`docs/architecture.md` rules it out).
- No CI change: `.github/workflows/ci.yml` keeps running the full set.
- No network recipe (audit, deny, machete) in the quick path.

## Context and constraints

- Contract recipe is `harness-verify` (`harness.toml:5-6`); it runs `cargo fmt --check`
  (`justfile:52`), `cargo clippy --workspace --all-targets --all-features -- -D warnings`
  (`justfile:55`) and `cargo test --workspace --all-features --no-fail-fast` (`justfile:44`).
- No `harness-quick` recipe and no `scripts/` directory exist today (`justfile`, repository root).
- One crate with an empty `[workspace]` table (`Cargo.toml:90`); features `default = ["bpf"]`,
  `bin`, `bpf` (`Cargo.toml:28-31`); integration tests are 80 flat files in `tests/`, no
  subdirectories, no `[[test]]` tables, so a test target's name is its file stem.
- `src/` embeds files under `contrib/` (including `contrib/rules/`) through `include_str!` (`src/cli/mod.rs:1726-1741`,
  `src/rule/builtin.rs:10-16`, `src/workload/mod.rs:10-13`).
- Tests read non-Rust files: `skills/usereport-analyze/SKILL.md` and fixtures
  (`tests/sdd_version_2_phase6.rs:179,201-215`), `docs/schemas/llm-output-v1.json`
  (`tests/sdd_version_2_phase6.rs:134`), `README.md` and `.github/workflows/ci.yml`
  (`tests/sdd_version_2_phase0.rs:295,304`). No test walks the whole tree today (no `walkdir`; every
  `read_dir` is in `src/`).
- harness's quick contract (`harness help verify`; adlc `GETTING-STARTED.md:380-391`,
  `internal/feature/extend.go:96-200`): harness calls `just harness-quick <base>` from the worktree
  root with no other input; `<base>` is the receipt commit (verify --quick), the base commit
  (finish, land) or `HEAD` (Confirm RED, with the new tests uncommitted; harness-process
  `skills/implement/SKILL.md:134`). The recipe needs exactly
  one positional parameter. Exit 1 must carry a line starting `harness-quick: refused:`; any other
  non-zero exit makes harness run the full contract.
- harness's own global-input list (`justfile`, `harness.toml`, `adlc.toml`, `scripts/`,
  `.github/workflows/`, ...) skips quick; `Cargo.toml` and `Cargo.lock` are not on it.
- Block files (`harness explain "block files"`): `.harness/`, `.adlc/`, `specs/handoff/*.md`,
  review and plan files under `specs/features/<name>/`; harness does not filter them out of what
  the recipe sees.
- Build and test through `just` only; cargo calls carry `--all-features` (`CLAUDE.md`).
- Working models: site-radiant `scripts/harness-quick.sh` (Rust, `--plan` mode, tests as Rust
  integration tests over a scratch git repository with stub `cargo`/`just` on `PATH`) and pdt
  `scripts/harness-quick.sh` (reader scan with path boundary).

## Requirements

1. The root justfile has a recipe `harness-quick base:` with one doc comment line, which runs
   `scripts/harness-quick.sh {{base}}`, so `just -n harness-quick x` exits 0.
2. The script is POSIX sh (`#!/bin/sh`, no arrays, no bash-only syntax), as both working models are. It takes `[--plan] <base>`, changes to the repository top level
   and exits 2 with `harness-quick: could not check: <why>` when the base is missing, an extra
   argument is given, the directory is not a git work tree, `<base>^{commit}` does not resolve, or
   `just` or `cargo` is not on `PATH` when a check needs it.
3. The delta is the union of `git diff --no-renames --name-only -z <base> --` (committed and
   uncommitted tracked changes, deletions and both sides of a rename) and
   `git ls-files --others --exclude-standard -z`, read NUL-safe (for example through `tr '\0' '\n'` into a temporary file, refusing with exit 2 a
   path that contains a newline), so paths with spaces or non-ASCII
   characters are classified as written. An empty delta selects nothing.
4. Each path of the delta falls into exactly one class by its path, first match wins:
   - block: under `.harness/`, `.adlc/` or `specs/` — selects nothing;
   - test: `tests/<stem>.rs` that exists as a regular file in the working tree — selects the test
     target `<stem>`;
   - full (tests): any other path under `tests/`, a deleted or renamed-away `tests/<stem>.rs`
     included — selects the full contract;
   - data: a `*.md` file anywhere, or any file under the root-level `docs/` or `skills/` — selected
     by the reader scan of requirement 9 (Phase 2; in Phase 1 a data path selects the full contract);
   - full: every other path — selects the full contract.
5. A selection that contains the full contract runs `just harness-verify` and nothing else; it
   fails as `harness-quick: refused: harness-verify`.
6. A selection of test targets without the full contract runs, in this order and stopping at the
   first failure: `cargo fmt --check` (refusal `fmt-check`), then
   `cargo clippy --all-features --test <a> --test <b> ... -- -D warnings` (refusal `clippy`), then
   `cargo test --all-features --no-fail-fast --test <a> --test <b> ...` (refusal `test <a> <b> ...`),
   one `--test` per stem, the stems sorted and de-duplicated. The script calls `cargo` directly
   because no just recipe takes a test target; this is the documented exception to `CLAUDE.md`'s
   "through just" rule, and the script's header comment says so.
7. An empty selection prints `harness-quick: nothing selected` and exits 0; a green run prints
   `harness-quick: passed: fmt-check clippy test <a> <b> ...` or `harness-quick: passed: harness-verify`
   and exits 0.
8. On a failing check the script prints `harness-quick: refused: <check>` as the first line of its
   stdout, then the failing command's captured output on stdout, and exits 1; nothing is printed
   before the refusal line.
9. A data path (requirement 4) is selected by a reader scan over the tracked and untracked `*.rs`
   files under `src/` and `tests/` in the working tree, as fixed strings, ignoring lines whose first
   non-blank characters are `//` (so `///` and `//!` too; block comments are scanned). A file matches
   when a line contains the path followed by end of line or a character that is not a letter, digit,
   `_`, `-` or `.`, or contains the path's parent directory followed by `/` when the parent is not the
   repository root (the parent only, never a grandparent). A match in `tests/<stem>.rs` selects target
   `<stem>`; a match in `src/` selects the full contract. A data path that no file matches, and that
   requirement 10 does not hit, selects nothing.
10. A data path that another tracked file names selects the full contract, since a test may read the
    path from that file; this holds for a changed and a deleted path. The scan is
    `git grep -I -F` over tracked files except block files (requirement 4), `*.rs` under `src/` and
    `tests/` (covered by requirement 9) and the path itself, with the boundary rule of requirement 9
    for the path. When requirements 9 and 10 both hit, the full contract wins.
11. The script holds a space-separated variable `TREE_READERS` of test stems that read the whole tree, empty today; every
    data path also selects each listed target.
12. `--plan` prints the selection, runs no check and exits 0: one `full <path>` line per path that
    selects the full contract, in delta order, then one `test <stem>` line per selected target,
    sorted and de-duplicated, or the single line `nothing selected`. `--plan` lists `test` lines
    beside `full` lines; a real run then executes only `just harness-verify`.
13. The script's tests run in the CI test job (`.github/workflows/ci.yml`, ubuntu and macOS) without
    any CI change: they need only `sh`, `git` and the Rust toolchain, never a real `just`, and every
    scratch-repository commit sets its own identity and disables signing and hooks
    (`-c user.name=test -c user.email=test@example.com -c commit.gpgsign=false -c core.hooksPath=/dev/null`).

## Phase 1 — Recipe, delta and test-target selection

**Depends on:** none
**Requirements:** 1, 2, 3, 4, 5, 6, 7, 8, 12, 13

The recipe and script run end to end: the delta from `<base>`, classes block, test and full (a data
path is treated as full in this phase), the checks for the selection, exit codes 0, 1 and 2,
`--plan`. Tests are Rust integration tests that build a scratch git repository, copy the script in
and put stub `cargo` and `just` on `PATH` that record their arguments.

### Test Scenarios

GIVEN a scratch repository with a committed base WHEN only `tests/foo.rs` changes uncommitted and
`just harness-quick <base>` runs THEN stub cargo sees `fmt --check`, `clippy --all-features --test foo -- -D warnings`
and `test --all-features --no-fail-fast --test foo`, stub just never sees `harness-verify`, and the exit code is 0.
GIVEN the same base WHEN only an untracked `tests/bar.rs` exists THEN `--plan` prints `test bar`.
GIVEN a committed change to `src/lib.rs` WHEN the script runs THEN stub just sees `harness-verify`
and no cargo call is made.
GIVEN a change to `Cargo.lock`, `justfile` or an unknown `LICENSE` WHEN `--plan` runs THEN it prints `full <path>`.
GIVEN a deleted `tests/foo.rs` WHEN `--plan` runs THEN it prints `full tests/foo.rs`.
GIVEN `tests/old.rs` renamed to `tests/new.rs` WHEN `--plan` runs THEN it prints `full tests/old.rs` and `test new`.
GIVEN only `.harness/measurements/step.jsonl` and `specs/features/x/spec.md` changed WHEN the script
runs THEN it prints `harness-quick: nothing selected`, makes no cargo or just call and exits 0.
GIVEN a changed `tests/foo.rs` and a stub cargo that fails on `test` WHEN the script runs THEN the
first output line is `harness-quick: refused: test foo` and the exit code is 1.
GIVEN a stub cargo that fails on `clippy` WHEN the script runs THEN the first line is
`harness-quick: refused: clippy`, the exit code is 1 and `cargo test` is never called.
GIVEN a stub just that fails on `harness-verify` and a changed `src/lib.rs` WHEN the script runs
THEN the first line is `harness-quick: refused: harness-verify` and the exit code is 1.
GIVEN a base `deadbeef` that does not resolve WHEN the script runs THEN it prints
`harness-quick: could not check: ...` and exits 2; GIVEN no argument, `--plan` alone or two bases
THEN it exits 2 as well.
GIVEN a changed `tests/foo.rs` and no `cargo` on `PATH` WHEN the script runs THEN it exits 2 with
`harness-quick: could not check: cargo not found`.
GIVEN an empty delta WHEN the script runs THEN it prints `harness-quick: nothing selected` and exits 0.
GIVEN an untracked `docs/my notes.md` WHEN `--plan` runs THEN it prints `full docs/my notes.md`.
GIVEN an untracked `tests/x/README.md` WHEN `--plan` runs THEN it prints `full tests/x/README.md`.
GIVEN changed `tests/foo.rs` and `tests/bar.rs` and a green stub cargo WHEN the script runs THEN
stub cargo sees `--test bar --test foo` on clippy and test and the output ends in
`harness-quick: passed: fmt-check clippy test bar foo`.
GIVEN the real repository's justfile WHEN the test reads it THEN it holds a recipe line
`harness-quick base:` whose body runs `scripts/harness-quick.sh {{base}}` (a text check, since the
CI test job installs no `just`).

## Phase 2 — Reader scan for Markdown and data files

**Depends on:** Phase 1
**Requirements:** 9, 10, 11

A changed Markdown or data file selects the tests whose source names it or its parent directory,
the full contract when `src/` or another tracked file names it, and nothing when nobody reads it.

### Test Scenarios

GIVEN `tests/reads.rs` contains `include_str!("../skills/a/SKILL.md")` WHEN `skills/a/SKILL.md`
changes and `--plan` runs THEN it prints `test reads` and no `full` line.
GIVEN `tests/reads.rs` names `docs/schemas/` WHEN `docs/schemas/x.json` changes THEN `--plan` prints `test reads`.
GIVEN no file names `docs/notes.md` or `docs/` WHEN it changes THEN `--plan` prints `nothing selected`.
GIVEN the only mention of `docs/notes.md` is a `// docs/notes.md` comment line in a test WHEN it changes THEN `--plan` prints `nothing selected`.
GIVEN a test names `NOTES.md.bak` and no file names `NOTES.md` WHEN the root-level `NOTES.md` changes THEN `--plan` prints `nothing selected` (boundary; a root-level path has no parent rule).
GIVEN `src/x.rs` contains `include_str!("../docs/t.md")` WHEN `docs/t.md` changes THEN `--plan` prints `full docs/t.md`.
GIVEN tracked `CLAUDE.md` names `docs/architecture.md` WHEN `docs/architecture.md` is changed or
deleted THEN `--plan` prints `full docs/architecture.md`.
GIVEN `README.md` changes and only `.harness/` or `specs/handoff/` files name it WHEN `--plan` runs
THEN the block files do not trigger the full contract.
GIVEN a test that reads `README.md` and a changed `README.md` WHEN the script runs THEN stub cargo
runs `test ... --test <that stem>` and exits 0.
GIVEN the tree-reader list holds `walk` WHEN any data path changes THEN `--plan` prints `test walk`.
GIVEN `tests/reads.rs` names `docs/a.md` and tracked `CLAUDE.md` names it too WHEN `docs/a.md`
changes THEN `--plan` prints `full docs/a.md` and the real run calls only `just harness-verify`.
GIVEN a deleted `docs/gone.md` named only by `tests/reads.rs` WHEN `--plan` runs THEN it prints `test reads`.
GIVEN a changed `tests/foo.rs` and a changed `skills/a/SKILL.md` read by `tests/reads.rs` WHEN `--plan`
runs THEN it prints `test foo` and `test reads` and no `full` line.

## Decision log

- Logic in `scripts/harness-quick.sh` called by a one-line recipe over inline justfile logic: keeps the justfile readable, as in site-radiant and pdt (operator, 2026-12-11, intent recommendation taken)
- Any `src/` change runs the full contract over a module-name scan of tests: a scan risks false greens through re-exports (operator, 2026-12-11, intent recommendation taken)
- Markdown reader scan over the whole suite per Markdown change (operator, 2026-12-08)
- Markdown path named by another tracked file falls back to the full contract: auspex review F1 (operator, 2026-12-08)
- Unknown path runs the full contract, never nothing (operator, 2026-12-07)
- Full selection delegates to `just harness-verify` over re-listing its cargo commands: one source for the contract (agent default, confirmed by operator, 2026-12-11)
- `--plan` mode over testing only through stub-recorded calls: lets most scenarios assert the selection without running checks, as in site-radiant (agent default, confirmed by operator, 2026-12-11)
- Tests as Rust integration tests over a scratch repository with stub `cargo`/`just` over shell tests: the suite is Rust and runs under `just harness-verify` unchanged (agent default, confirmed by operator, 2026-12-11)
- All of `specs/` is block (selects nothing) over only harness's narrower block-file list: the intent says specs and records run only harness's own checks, and no test reads `specs/` (agent default, confirmed by operator, 2026-12-11)
- Data class is `*.md`, `docs/**`, `skills/**`; every other non-Rust path runs full: covers every non-Rust file tests read today, unknown stays safe (agent default, confirmed by operator, 2026-12-11)
- Deleted or non-flat `tests/` paths run full over targeted selection: no target remains to run, never a false green (agent default, confirmed by operator, 2026-12-11)
- Test selection runs fmt-check over the whole tree (cheap) and clippy only for the selected test targets (agent default, confirmed by operator, 2026-12-11)
- Reader scan covers `src/` as well as `tests/`, a `src/` hit runs full: `src/` embeds files through `include_str!` (agent default, confirmed by operator, 2026-12-11)
- Tree-reader list exists but is empty: no test walks the tree today; the intent requires the hook (agent default, confirmed by operator, 2026-12-11)
- Script calls `cargo` directly for test targets, documented as the exception to CLAUDE.md's "through just": no recipe takes a test target (dry run, agent default, confirmed by operator, 2026-12-11)
- POSIX sh over bash: both working models (site-radiant, pdt) are `#!/bin/sh`, and it sidesteps macOS bash 3.2 (reading MAJOR, agent default, confirmed by operator, 2026-12-11)
- Non-flat `tests/` paths classify before data, so `tests/x/README.md` runs full (dry run, agent default, confirmed by operator, 2026-12-11)
- NUL-safe delta (`-z`) for paths with spaces or non-ASCII (dry run, agent default, confirmed by operator, 2026-12-11)
- Missing base, extra argument or missing `just`/`cargo` exits 2 (dry run, agent default, confirmed by operator, 2026-12-11)
- `passed:` line names what ran; refusal line first on stdout, captured output after (dry run, agent default, confirmed by operator, 2026-12-11)
- Reader scan: fixed strings, `//`-comment lines skipped, parent only, end of line is a boundary (dry run, agent default, confirmed by operator, 2026-12-11)
- Named-by scan uses `git grep -I -F` over tracked non-block files except `src/`/`tests/` `*.rs`; full wins over a test hit (dry run, agent default, confirmed by operator, 2026-12-11)
- `--plan` prints `full` lines in delta order, then sorted unique `test` lines, both kinds listed together (dry run, agent default, confirmed by operator, 2026-12-11)
- Scratch-repo tests set identity, disable signing and hooks, and check the recipe as justfile text over running a real `just`: CI installs no `just` and the Non-goals exclude a CI change (reading MAJOR, agent default, confirmed by operator, 2026-12-11)
- Confirm RED's `HEAD` base cited from harness-process `skills/implement/SKILL.md:134` (reading MAJOR, agent default, confirmed by operator, 2026-12-11)
- Context names `contrib/rules/` over a root `rules/`, which does not exist (reading MINOR, agent default, confirmed by operator, 2026-12-11)
- BLOCKER specs/features/quick-usereport-rs/spec.md:170 "Scenario 170 says a test that names `docs/notes.md.bak` stays unselected when `docs/notes.md` changes, but requirement 9's parent rule (specs/features/quick-usereport-rs/spec.md:97) matches any line containing the parent `docs` followed by `/`, with no boundary after the slash, so no script can satisfy both": fixed by moving the boundary scenario to a root-level `NOTES.md`, where no parent rule applies (agent default, confirmed by operator, 2026-12-11)
- BLOCKER specs/features/quick-usereport-rs/spec.md:11 "The Goal limits a Markdown or data path to "only the test targets whose source names it", while requirement 10 (specs/features/quick-usereport-rs/spec.md:101) and scenarios 171-173 select the full contract for a data path that `src/` or another tracked file names, so no script can satisfy both": fixed by stating in the Goal that a data path named by `src/` or another tracked file runs the full contract (agent default, confirmed by operator, 2026-12-11)
- Non-goal "no change to harness-verify" names no defect (agent default, confirmed by operator, 2026-12-11)
- Non-goal "no per-module selection inside src/" names no defect (agent default, confirmed by operator, 2026-12-11)
- Non-goal "no fast-compile profile" names no defect (agent default, confirmed by operator, 2026-12-11)
- Non-goal "no CI change" names no defect (agent default, confirmed by operator, 2026-12-11)
- Non-goal "no network recipe" names no defect (agent default, confirmed by operator, 2026-12-11)
- Approved through grant quick-usereport-rs/grant-2: "approve and confirm all" (operator via speed, 2026-12-11) to "approve specs/features/quick-usereport-rs/spec.md as Ready for Implementation, or revise it"

## Open decisions

None.

## Out of scope

- The harness side of quick (receipt extension, global-input skip): adlc `internal/quick`.
- Network checks: `just check` (`justfile:40`).
