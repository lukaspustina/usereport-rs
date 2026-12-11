#!/bin/sh
# harness-quick.sh [--plan] <base>
#
# Runs the narrowest checks that cover the delta from <base> (tracked changes against <base> plus
# untracked, non-ignored files). A delta that touches anything outside tests/<name>.rs selects the
# whole contract (`just harness-verify`); a delta of changed test files only selects `cargo fmt`,
# `cargo clippy` and `cargo test` for those test targets. Paths under .harness/, .adlc/ and specs/
# select nothing. With --plan the selection is printed and no tool runs.
#
# Exit codes: 0 green (or nothing selected), 1 refused (a check failed), 2 could not check.
#
# It calls `cargo` directly for single test targets because no just recipe takes a test target:
# the documented exception to the "always through just" rule in CLAUDE.md.

export LC_ALL=C

# The coreutils may live outside a minimal PATH (macOS keeps them in /usr/bin).
command -v mktemp >/dev/null 2>&1 || PATH=$PATH:/usr/bin:/bin

cnc() {
    printf 'harness-quick: could not check: %s\n' "$1" >&2
    exit 2
}

plan=0
base=
if [ "$1" = "--plan" ]; then
    plan=1
    shift
fi
[ $# -eq 1 ] || cnc "usage: harness-quick.sh [--plan] <base>"
base=$1

top=$(git rev-parse --show-toplevel 2>/dev/null) || cnc "not a git work tree"
cd "$top" || cnc "cannot enter $top"
git rev-parse --verify -q "$base^{commit}" >/dev/null || cnc "base $base does not resolve to a commit"

tmp=$(mktemp -d) || cnc "cannot create a temporary directory"
trap 'rm -rf "$tmp"' EXIT
trap 'exit 2' INT TERM

{
    git diff --no-renames --name-only -z "$base" -- &&
        git ls-files --others --exclude-standard -z
} > "$tmp/raw" 2>/dev/null || cnc "cannot compute the delta from $base"

if [ "$(tr -dc '\n' < "$tmp/raw" | wc -c)" -gt 0 ]; then
    cnc "path contains a newline"
fi
tr '\0' '\n' < "$tmp/raw" | awk '!seen[$0]++' > "$tmp/delta"

: > "$tmp/full"
: > "$tmp/stems"
while IFS= read -r p; do
    case $p in
        .harness/* | .adlc/* | specs/*) ;;
        tests/*/*) printf '%s\n' "$p" >> "$tmp/full" ;;
        tests/*.rs)
            if [ -f "$p" ]; then
                s=${p#tests/}
                printf '%s\n' "${s%.rs}" >> "$tmp/stems"
            else
                printf '%s\n' "$p" >> "$tmp/full"
            fi
            ;;
        tests/*) printf '%s\n' "$p" >> "$tmp/full" ;;
        *.md | docs/* | skills/*) printf '%s\n' "$p" >> "$tmp/full" ;;
        *) printf '%s\n' "$p" >> "$tmp/full" ;;
    esac
done < "$tmp/delta"

sort -u "$tmp/stems" > "$tmp/targets"

if [ "$plan" -eq 1 ]; then
    if [ ! -s "$tmp/full" ] && [ ! -s "$tmp/targets" ]; then
        echo "nothing selected"
        exit 0
    fi
    while IFS= read -r p; do
        printf 'full %s\n' "$p"
    done < "$tmp/full"
    while IFS= read -r s; do
        printf 'test %s\n' "$s"
    done < "$tmp/targets"
    exit 0
fi

if [ ! -s "$tmp/full" ] && [ ! -s "$tmp/targets" ]; then
    echo "harness-quick: nothing selected"
    exit 0
fi

if [ -s "$tmp/full" ]; then
    command -v just >/dev/null 2>&1 || cnc "just not found"
fi
command -v cargo >/dev/null 2>&1 || cnc "cargo not found"

run_check() {
    name=$1
    shift
    if "$@" > "$tmp/out" 2>&1; then
        return 0
    fi
    printf 'harness-quick: refused: %s\n' "$name"
    cat "$tmp/out"
    exit 1
}

if [ -s "$tmp/full" ]; then
    run_check harness-verify just harness-verify
    echo "harness-quick: passed: harness-verify"
    exit 0
fi

names=$(tr '\n' ' ' < "$tmp/targets" | sed 's/ $//')
set --
while IFS= read -r s; do
    set -- "$@" --test "$s"
done < "$tmp/targets"

run_check fmt-check cargo fmt --check
run_check clippy cargo clippy --all-features "$@" -- -D warnings
run_check "test $names" cargo test --all-features --no-fail-fast "$@"
echo "harness-quick: passed: fmt-check clippy test $names"
