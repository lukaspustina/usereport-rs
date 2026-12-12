## Phase 2 — Reader scan for Markdown and data files

## Groups
G1: C1, C2, C3, C4, C5, C6, C7, C8, C9, C10, C11, C12, C13, C14, C15, C16

## Plan
### G1
Every criterion hangs on the one production file, `scripts/harness-quick.sh`, so there is no real split. C9, C10 and C14 are already_implemented: Phase 1 sends every data path to full. They must stay green after the change. No other file changes. There is no justfile, CLAUDE.md or docs change.

The constraints below hold for every step:
- **POSIX sh.** `#!/bin/sh`, no arrays and no bash-only syntax. Keep `export LC_ALL=C` (harness-quick.sh:15), so the awk character classes and `sort` work byte-wise.
- **Tools.** Only the tools Phase 1 allows. That means awk and no `grep -F`/`-P` tricks; `git grep` is fine.
- **NUL-safe paths, as in Phase 1.** Read every git path list with `-z`, convert it with `tr '\0' '\n'` into a file under `$tmp`, and refuse a newline with `cnc`. Never let a path pass through word splitting.
- **Fixed strings only.** A path may contain regex or glob metacharacters (`.`, `[`, `*`, `\`).
  - Match in awk with `index()`, never `~` or `match()`.
  - Pass the path to awk through the environment (`needle=$p awk '... ENVIRON["needle"] ...'`), never `-v`, because `-v` expands backslash escapes.
  - Give git the path only through `-F -e "$p"` and `:(exclude,literal)` pathspecs.
- **No reads from the loop's stdin.** Every command inside the `while ... done < "$tmp/delta"` loop must take a file operand or `</dev/null`. Otherwise awk or git swallows the rest of the delta.
- **The scratch repos track `scripts/harness-quick.sh` itself.** The Req 10 scan therefore reads the script. It must never spell out a concrete data path followed by a boundary character: no `README.md`, `docs/notes.md`, `docs/a.md` and so on in comments or code. C6 also asserts that the script does not contain `docs/notes.md`. Write `*.md`, `docs/`, `skills/` generically. The existing `CLAUDE.md.` at harness-quick.sh:13 is followed by `.`, so it is not a match; keep it that way.

1. scripts/harness-quick.sh — change — **header comment.** Rewrite the delta description so it says that a Markdown or `docs/`/`skills/` path runs the test targets whose source names it or its parent directory. It runs the full contract when `src/` or another tracked file names it, and nothing when no file names it. Mention `TREE_READERS`. Keep the exit-code and cargo-exception lines. Follow the literal-path caution above — hangs on the header block, harness-quick.sh:2-13.

2. scripts/harness-quick.sh — change — **`TREE_READERS` (Req 11, C3, C13).** Add the line `TREE_READERS=`, with an empty value. Put it at column 0, alone on its line, with no quotes, no trailing comment and no trailing space. C3 compares the whole line to `TREE_READERS=`, and C3 and C13 rewrite the line that starts with `TREE_READERS=`. Put one `#` comment line above it: "space-separated test stems that read the whole tree; every data path also selects them". Place it after the `export LC_ALL=C` line — hangs on harness-quick.sh:15.

3. scripts/harness-quick.sh — change — **reader file list (Req 9).** After the delta is built, list the `.rs` files the reader scan reads:
   - Run `git ls-files --cached --others --exclude-standard -z -- 'src/*.rs' 'tests/*.rs'` into `$tmp/rraw`. Plain pathspec `*` crosses `/`, so nested files are included. A git failure goes to `cnc`.
   - Use the same newline refusal as the delta, then `tr '\0' '\n'` into `$tmp/readers`.
   - A tracked file that is deleted in the work tree may stay in the list. awk's `getline` on a missing file returns -1, and the loop just ends.
   - Build the list once, outside the classification loop — hangs on the delta block, harness-quick.sh:42-50.

4. scripts/harness-quick.sh — change — **`data()` function, defined before the classification loop.** It takes one data path `$1` and decides between full and test stems. Full wins.
   - **Req 10, named-by scan.**
     - Run `git grep -I -F -h --no-color -e "$1" -- . ':(exclude).harness/' ':(exclude).adlc/' ':(exclude)specs/' ':(exclude,glob)src/**/*.rs' ':(exclude,glob)tests/**/*.rs' ":(exclude,literal)$1" > "$tmp/named" </dev/null`.
     - Exit 0 means lines were found and 1 means none. Anything else goes to `cnc "git grep failed"`.
     - The block-file exclusions are needed for C11. The exclusion of the path itself is needed for C2's "names itself" case.
     - Then filter `$tmp/named` through the awk boundary function below, applied to the **path only** (no parent rule in Req 10).
     - If any line passes, run `printf '%s\n' "$1" >> "$tmp/full"` and return. That is full in delta order (C2, C10, C14). In this case no reader stems are added, which gives C14 `full docs/a.md` only.
   - **Req 9, reader scan.**
     - Set the parent to `${1%/*}` only when `$1` contains `/`. A root-level path gets no parent rule (C8).
     - Run one awk over `$tmp/readers`. For each record `f`, it loops `while ((getline line < f) > 0)`, calls `close(f)` afterwards, and prints `f` once on the first hit.
     - It skips lines matching `/^[ \t]*\/\//`, which covers `//`, `///` and `//!` (C1 doc comment, C7). Block comments are still scanned (C1 `tests/block.rs`).
     - A line hits when the **boundary rule** finds the path, or when `index(line, parent "/") > 0`. The parent rule applies to the parent only, never a grandparent, and takes no boundary after the `/` (C5 hits; C1's `skills/g/` against `skills/g/h/i.md` does not).
     - The boundary function loops over every occurrence: `while ((i = index(rest, n)) > 0) { c = substr(rest, i + length(n), 1); if (c == "" || c !~ /[A-Za-z0-9_.-]/) return 1; rest = substr(rest, i + 1) }`. A line such as `x.md.bak x.md` still hits, while `docs/a.md.bak` and `docs/a.md-old` do not (C2, C8).
   - **Classify the hit files** in a redirect loop over the awk output:
     - `src/*` goes to full.
     - `tests/*/*` goes to full. It is not a `tests/<stem>.rs` target, and it is the safe default that matches Phase 1's non-flat rule. The spec only names `tests/<stem>.rs` and `src/`, so mark this in the code with a short comment.
     - `tests/*.rs` gives the stem `${f#tests/}` with `.rs` removed.
     - Any full hit appends `$1` to `$tmp/full` once and drops the stems (C9).
     - Otherwise append the stems to `$tmp/stems` (C4, C5, C12, C15, C16). No hit at all selects nothing (C6, C7, C8).
   - Hangs on nothing existing. It is a new function next to `run_check`/`cnc` (harness-quick.sh:20, 98).

5. scripts/harness-quick.sh — change — **data branch.** Replace the Phase 1 data branch `*.md | docs/* | skills/*) printf ... >> "$tmp/full"` with `*.md | docs/* | skills/*) data "$p"; seen_data=1 ;;`. Leave the order of the earlier branches unchanged:
   - Block paths (`.harness/`, `.adlc/`, `specs/`) still select nothing.
   - `tests/*/*` and other `tests/` paths still go to full before data.

   Initialise `seen_data=0` before the loop. A deleted data path goes through the same branch, because the scan never needs the file to exist (C15) — hangs on the classification loop, harness-quick.sh:54-70, branch at :67.

6. scripts/harness-quick.sh — change — **tree readers into the stems.** After the loop and before `sort -u`: if `seen_data` is 1, run `for s in $TREE_READERS; do printf '%s\n' "$s" >> "$tmp/stems"; done`. This uses intentional word splitting on the space-separated list. It runs for every data path, even one that went full (Req 11 literal). That is harmless for a real run, which then runs only `just harness-verify`. The existing `sort -u` gives `test other`, `test walk` (C3) — hangs on `sort -u "$tmp/stems"`, harness-quick.sh:72.

7. No change to `--plan` output, the empty-selection path, the tool checks or `run_check`. A data path that only selects stems needs only `cargo`, and a full one goes through `just harness-verify` alone (C12, C14) — hangs on harness-quick.sh:74-124, unchanged.
