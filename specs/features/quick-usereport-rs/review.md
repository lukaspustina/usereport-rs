## b51d88f..56da5c8

### Reader

COUNTS blockers=0 majors=0 minors=0
LENSES engineering, security, testing

I traced `scripts/harness-quick.sh` and the `harness-quick` recipe in the `justfile`, then checked them against spec requirements 1-13 and the actual readers in this repository. The checks covered:

- The NUL-safe delta, including deletions, both sides of a rename and untracked files.
- First-match path classification: block paths, `tests/<stem>.rs` present or deleted, nested `tests/`, data paths and everything else.
- The `git grep` named-by-a-tracked-file rule, with its exclusions and boundary check.
- The reader scan: skipped comment lines, the path boundary and the parent-only rule. A hit in `src/` or in nested `tests/` escalates to the full contract.
- Exit codes 0, 1 and 2, including `cnc` inside `data()`, which runs in the main shell.
- `--plan` output and the `cargo` argv compared with `just harness-verify`.

I also checked the real data readers: the `include_str!` calls in `tests/sdd_version_2_phase6.rs`, `tests/sdd_version_2_phase0.rs` and `src/`, and `Cargo.toml` naming `README.md`. No test reads `specs/`, `.harness/` or `.adlc/`. I found no input that yields a wrong selection, a wrong exit code or a test that cannot fail.
### Spec reader

COUNTS blockers=0 majors=0 minors=1
REQUIREMENTS met=13 partial=0 missed=0 contradicted=0
MINOR | scripts/harness-quick.sh:24 | The script appends `/usr/bin:/bin` to the caller's `PATH` when `mktemp` is missing, which is a side effect no requirement names, and it can find a `cargo` or `just` that was not on the `PATH` it was given. | Unrequested behaviour. Requirement 2 case: caller `PATH` holds `sh` and `git` but no `mktemp` and no `cargo`; `/usr/bin/cargo` exists (as with Debian/Ubuntu `apt install cargo`); delta is `tests/foo.rs`. Line 24 extends `PATH`, line 191 `command -v cargo` then succeeds, and the real `cargo fmt --check` runs where requirement 2 asks for exit 2.

```quote scripts/harness-quick.sh:23
# The coreutils may live outside a minimal PATH (macOS keeps them in /usr/bin).
command -v mktemp >/dev/null 2>&1 || PATH=$PATH:/usr/bin:/bin
```

```quote specs/features/quick-usereport-rs/spec.md:62
2. The script is POSIX sh (`#!/bin/sh`, no arrays, no bash-only syntax), as both working models are. It takes `[--plan] <base>`, changes to the repository top level
   and exits 2 with `harness-quick: could not check: <why>` when the base is missing, an extra
   argument is given, the directory is not a git work tree, `<base>^{commit}` does not resolve, or
   `just` or `cargo` is not on `PATH` when a check needs it.
```

```quote scripts/harness-quick.sh:188
if [ -s "$tmp/full" ]; then
    command -v just >/dev/null 2>&1 || cnc "just not found"
fi
command -v cargo >/dev/null 2>&1 || cnc "cargo not found"
```

What I traced for the requirements I marked met (1-13):

- 1: `justfile` adds the doc comment line and `harness-quick base:` with the body `scripts/harness-quick.sh {{base}}`. The script is committed with mode 100755.
- 2: The script checks argument count (`--plan` alone, no argument and two bases all exit 2), changes to the top level, checks `rev-parse --verify "$base^{commit}"`, and looks up `just` only for a full selection and `cargo` before any real check. It uses only POSIX constructs.
- 3: The script takes `git diff --no-renames --name-only -z "$base" --` plus `ls-files --others --exclude-standard -z`. A newline check on the raw bytes leads to exit 2. Paths are de-duplicated after `tr '\0' '\n'`.
- 4: The `case` order is block, `tests/*/*` full, `tests/*.rs` with `[ -f ]` as test (otherwise full), `tests/*` full, `*.md|docs/*|skills/*` data, and everything else full.
- 5-8: A full selection calls only `just harness-verify`. A test selection runs fmt, then clippy, then test with sorted `--test` arguments from `LC_ALL=C sort -u`. `run_check` prints the refusal line first on stdout, then the captured output, then exits 1.
- 9: The reader list is `ls-files --cached --others --exclude-standard -- 'src/*.rs' 'tests/*.rs'`. I confirmed in a scratch repo that this matches nested `src/a/b.rs`. The script skips `^[ \t]*//` lines, applies the boundary `[A-Za-z0-9_.-]`, and checks the parent with `${1%/*}` only. A hit in `src/` goes to full and a hit in `tests/<stem>.rs` gives the stem.
- 10: `git grep -I -F` excludes `.harness/`, `.adlc/`, `specs/`, `src/**/*.rs`, `tests/**/*.rs` and the path itself. The script applies the same boundary, and a hit sends the path to full before the reader scan.
- 11: `TREE_READERS=` is empty, and its stems are added once any data path is seen.
- 12: `--plan` prints `full` lines in delta order, then sorted `test` lines, or `nothing selected`.
- 13: Every scratch commit in the 43 test files carries the identity, gpgsign and hooksPath flags. Stub `cargo` and `just` are on `PATH`, and the justfile is checked as text.

Phase shape: both phases have scenarios whose THEN names script output or exit codes, so Rule 1 reports nothing.

### Findings


### Minors

M1 | scripts/harness-quick.sh:24 | The script appends `/usr/bin:/bin` to the caller's `PATH` when `mktemp` is missing, which is a side effect no requirement names, and it can find a `cargo` or `just` that was not on the `PATH` it was given. | deferred quick-usereport-rs/review-1

### Summary

- Before refutation: 0 blockers / 0 majors / 1 minor; after refutation: 0 / 0 / 1 (no BLOCKER or MAJOR, so no refuter ran).
- verified 0 / held 0.
- Reader: 0/0/0 after refutation (lenses: engineering, security, testing).
- Spec reader: 0/0/1 after refutation; REQUIREMENTS met=13 partial=0 missed=0 contradicted=0.
- Roll call: no principles declared.
- harness verify --quick: passed.
