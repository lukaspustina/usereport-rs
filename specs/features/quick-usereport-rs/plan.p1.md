## Phase 1 — Recipe, delta and test-target selection

## Groups
G1: C1 · G2: C2, C3, C4, C5, C6, C7, C8, C9, C10, C11, C12, C13, C14, C15, C16, C17, C18, C19, C20, C21, C22, C23, C24, C25, C26, C27

## Plan
### G1
1. justfile — change — add a recipe `harness-quick base:` in the "the contract" section, right after `harness-verify: lint test`, with a blank line above it. Directly above the recipe goes exactly one `# ...` doc comment line, for example `# Narrowest checks covering the delta from <base>; exit 0 green, 1 refused, 2 could not check.`. The line above that comment must not be a comment (C1). The body is the single line `    scripts/harness-quick.sh {{base}}`. Once trimmed it must equal that text exactly (C1 compares whole trimmed lines), so it takes no `@` prefix, no `sh ` and no quoting. The recipe runs the script directly, which is why G2 must commit the script as executable — hangs on `harness-verify`, justfile:28 (it sits next to that recipe; no existing recipe changes)

### G2
1. scripts/harness-quick.sh — create — a new POSIX sh script, git mode 100755 (`chmod +x` before `git add`). Hangs on nothing existing; the commands it calls mirror the recipe `harness-verify` (justfile:28), `fmt-check` (justfile:52), `clippy` (justfile:55) and `test` (justfile:44). The steps, in order:
   - **Line 1 and header.** Line 1 is exactly `#!/bin/sh` (C2). The header comment says what the script does, gives the exit codes 0/1/2 and states that it calls `cargo` directly for single test targets because no just recipe takes a test target. That is the documented exception to the "through just" rule at CLAUDE.md:5 (Req 6). No arrays and no bash-only syntax: use `set -- "$@" --test "$s"` to build argv. `export LC_ALL=C`, so `tr`/`sort` work byte-wise on non-ASCII paths (C3) and stems sort as `aaa bar foo` (C6).
   - **External tools.** Use only what C22's fallback PATH lists: sh, git, tr, sort, cat, mktemp, rm, grep, sed, uniq, head, dirname, printf, echo, wc, cut, awk, basename, test, env, xargs, tail, ls, mkdir, cp, mv, find. C10 runs the script with `env_clear` and only the stub dir plus the dirs of sh and git on PATH, with no TMPDIR, so plain `mktemp` and `mktemp -d` must work, using the /tmp default.
   - **`cnc()` helper.** Prints `harness-quick: could not check: <why>` to **stderr** and exits 2. Stderr is required: C22 asserts stderr, and C3 asserts empty stdout for the newline case. C2 and C21 accept either stream.
   - **Argument parsing.** An optional leading `--plan`, then exactly one base. A missing base, `--plan` alone or a second argument each go to `cnc` (C2, C21).
   - **Repository and base.** Run `top=$(git rev-parse --show-toplevel 2>/dev/null) || cnc "not a git work tree"`, then `cd "$top"`. Then `git rev-parse --verify -q "$base^{commit}" >/dev/null || cnc "base <base> does not resolve to a commit"` (C2 `no-such-ref`, C21 `deadbeef`).
   - **Temp files.** Create a temp dir with `mktemp -d` and `trap 'rm -rf "$tmp"' EXIT`, plus INT and TERM handlers. No file may be written inside the work tree: it would show up as an untracked delta path, and C25 and C9 compare stdout exactly.
   - **Delta (Req 3).** Write `git diff --no-renames --name-only -z "$base" --` and then `git ls-files --others --exclude-standard -z` into `$tmp/raw`; a git failure goes to `cnc`. If `tr -dc '\n' < "$tmp/raw" | wc -c` is greater than 0, call `cnc "path contains a newline"`: C3 expects exit 2 and empty stdout. Then `tr '\0' '\n' < "$tmp/raw" | awk '!seen[$0]++' > "$tmp/delta"`, which removes duplicates and keeps the delta order.
   - **Classification (Req 4, first match wins).** Use `while IFS= read -r p; do case $p in ... esac; done < "$tmp/delta"`. It must be a redirect, not a pipe, so the loop's variables stay in the current shell.
     - `.harness/*|.adlc/*|specs/*` is block and selects nothing (C4, C17).
     - `tests/*/*` is full (C4, C25).
     - `tests/*.rs` is a test only when `[ -f "$p" ]`. The stem is `${p#tests/}` with `.rs` removed, appended to `$tmp/stems`. A file that no longer exists (deleted or renamed away) is full (C15, C16).
     - Any other `tests/*` is full (C4 `tests/data.json`).
     - `*.md|docs/*|skills/*` is data. Write it as its own branch that, in Phase 1, appends to the full list; Phase 2 replaces that branch (C4, C24).
     - `*` is full (C13, C14).
     - A full path appends the path to `$tmp/full`, in delta order.
   - **Sorted stems.** `sort -u "$tmp/stems" > "$tmp/targets"` (C6, C26).
   - **`--plan` (Req 12).** Print `full <path>` for each line of `$tmp/full`, then `test <stem>` for each target. If both are empty, print `nothing selected`. These lines have no `harness-quick:` prefix and go to stdout. Exit 0 and call no tool (C9, C12, C14, C15, C16, C24, C25, C4, C3). C16 must give `full tests/old.rs` then `test new`, and C9 `full Cargo.toml`, `test a`, `test b`.
   - **Empty selection.** Print `harness-quick: nothing selected` to stdout, exit 0 and call no stub (C7, C17, C23). Do this before the tool checks.
   - **Tool checks (Req 2).** These follow selection, so `--plan` and empty selections never need tools:
     - Full selected: `command -v just` or `cnc "just not found"`, and also `command -v cargo` or `cnc "cargo not found"`. C2's "cargo missing" case runs a full (`src/lib.rs`) delta with only stub `just` and still expects `cargo not found`. harness-verify needs cargo.
     - Targets only: `command -v cargo` or `cnc "cargo not found"` (C22).
   - **`run_check <name> <cmd...>` helper (Req 8).** Run `"$@" > "$tmp/out" 2>&1`. On failure, print `harness-quick: refused: <name>` as the first stdout line, then `cat "$tmp/out"` to stdout, and exit 1 (C8 needs a marker after the refusal line). On success, discard the captured output: C7 asserts that stdout is exactly the `passed:` line.
   - **Full contract (Req 5).** Run only `run_check harness-verify just harness-verify`, then print `harness-quick: passed: harness-verify`. Even when targets are also selected, cargo is never called (C5, C13, C20).
   - **Targets only (Req 6).** Run three checks in order:
     - `run_check fmt-check cargo fmt --check`
     - `run_check clippy cargo clippy --all-features <--test s ...> -- -D warnings`
     - `run_check "test <s1 s2 ...>" cargo test --all-features --no-fail-fast <--test s ...>`

     Build `--test` argv with `set --` from `$tmp/targets`, using a redirect loop. Then print `harness-quick: passed: fmt-check clippy test <s1 s2 ...>` and exit 0 (C6, C11, C18, C19, C26, C10, C7).
