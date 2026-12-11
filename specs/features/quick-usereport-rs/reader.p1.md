### Reader

COUNTS blockers=0 amendments=0 deferred=0 nits=0
LENSES Engineering, Security

I traced the uncommitted `justfile` recipe and the untracked `scripts/harness-quick.sh` against Requirements 1–8 and 12 and found no wrong result. The committed range c6bc3a7..HEAD, without the excluded phase tests, is empty. The checks behind that verdict:
- `just -n harness-quick x` exits 0, and `just harness-quick deadbeef` passes the script's exit code 2 through.
- I ran the script under /bin/sh, /bin/dash and /bin/bash in a scratch repository with a stub `cargo`. Paths with leading spaces and glob characters were classified as written, and the stems came out sorted and de-duplicated in the `--test` argv.
- The case order follows Requirement 4. `case` `*` matches `/`, so `tests/*/*` takes precedence over `tests/*.rs`.
- The NUL-safe delta refuses a path that contains a newline, and a git failure in the brace group reaches `cnc`.
- In a full selection, `run_check` runs only `just harness-verify`. The test-target path stops at the first failing check, and the refusal line comes first on stdout.
- No test or source file reads a path under the block prefixes `.harness/`, `.adlc/` or `specs/`; the only mentions are `//!` doc comments.
