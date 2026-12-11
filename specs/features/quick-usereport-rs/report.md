# Report: quick-usereport-rs

## Phase 1 — Recipe, delta and test-target selection

### Criteria

| id | criterion | status | test file |
|----|-----------|--------|-----------|
| C1 | Req 1: justfile recipe `harness-quick base:` with one doc comment runs `scripts/harness-quick.sh {{base}}` | green | tests/sdd_quick_usereport_rs_p1_c1_justfile_recipe.rs |
| C2 | Req 2: POSIX sh script, `[--plan] <base>`, exit 2 `could not check` on missing/extra arg, non-repo, unresolved base, missing just/cargo | green | tests/sdd_quick_usereport_rs_p1_c2_posix_sh_exit2_could_not_check.rs |
| C3 | Req 3: delta = diff --no-renames vs base ∪ untracked, NUL-safe, newline path refused, empty delta selects nothing | green | tests/sdd_quick_usereport_rs_p1_c3_nul_safe_delta.rs |
| C4 | Req 4: classes block/test/full(tests)/data(=full in P1)/full, first match wins | green | tests/sdd_quick_usereport_rs_p1_c4_path_classes.rs |
| C5 | Req 5: full selection runs only `just harness-verify`, refusal `harness-verify` | green | tests/sdd_quick_usereport_rs_p1_c5_full_contract_only_harness_verify.rs |
| C6 | Req 6: test selection runs fmt --check, clippy --test..., test --test..., stems sorted/deduped, stop at first failure | green | tests/sdd_quick_usereport_rs_p1_c6_cargo_order_and_argv.rs |
| C7 | Req 7: `nothing selected` exit 0; `passed: ...` lines exit 0 | green | tests/sdd_quick_usereport_rs_p1_c7_success_messages.rs |
| C8 | Req 8: failing check prints `refused: <check>` as first stdout line, then output, exit 1 | green | tests/sdd_quick_usereport_rs_p1_c8_refusal_first_line.rs |
| C9 | Req 12: `--plan` prints full lines in delta order, sorted test lines or `nothing selected`, runs no check | green | tests/sdd_quick_usereport_rs_p1_c9_plan_mixed_delta.rs |
| C10 | Req 13: tests need only sh, git, Rust; scratch commits set identity, no signing, no hooks | green | tests/sdd_quick_usereport_rs_p1_c10_hermetic_path_and_identity.rs |
| C11 | Scn: only tests/foo.rs changed → fmt/clippy/test with `--test foo`, no harness-verify, exit 0 | green | tests/sdd_quick_usereport_rs_p1_c11_tests_only_delta.rs |
| C12 | Scn: untracked tests/bar.rs → `--plan` prints `test bar` | green | tests/sdd_quick_usereport_rs_p1_c12_untracked_test_plan.rs |
| C13 | Scn: committed src/lib.rs change → just harness-verify, no cargo | green | tests/sdd_quick_usereport_rs_p1_c13_lib_change_runs_harness_verify.rs |
| C14 | Scn: Cargo.lock / justfile / LICENSE → `full <path>` | green | tests/sdd_quick_usereport_rs_p1_c14_plan_full_for_global_files.rs |
| C15 | Scn: deleted tests/foo.rs → `full tests/foo.rs` | green | tests/sdd_quick_usereport_rs_p1_c15_deleted_test_full.rs |
| C16 | Scn: rename tests/old.rs→tests/new.rs → `full tests/old.rs`, `test new` | green | tests/sdd_quick_usereport_rs_p1_c16_renamed_test_plans_full_and_test.rs |
| C17 | Scn: only .harness/ and specs/ changed → `nothing selected`, no calls, exit 0 | green | tests/sdd_quick_usereport_rs_p1_c17_only_measurements_and_spec_nothing_selected.rs |
| C18 | Scn: cargo test fails → first line `refused: test foo`, exit 1 | green | tests/sdd_quick_usereport_rs_p1_c18_failing_test_refused.rs |
| C19 | Scn: clippy fails → `refused: clippy`, exit 1, no cargo test | green | tests/sdd_quick_usereport_rs_p1_c19_clippy_refusal_skips_test.rs |
| C20 | Scn: just harness-verify fails with src/lib.rs → `refused: harness-verify`, exit 1 | green | tests/sdd_quick_usereport_rs_p1_c20_verify_failure_refused.rs |
| C21 | Scn: base deadbeef, no arg, `--plan` alone, two bases → exit 2 | green | tests/sdd_quick_usereport_rs_p1_c21_unusable_arguments_exit_2.rs |
| C22 | Scn: no cargo on PATH with tests/foo.rs → exit 2 `cargo not found` | green | tests/sdd_quick_usereport_rs_p1_c22_cargo_not_found_exit_2.rs |
| C23 | Scn: empty delta → `nothing selected`, exit 0 | green | tests/sdd_quick_usereport_rs_p1_c23_empty_delta_nothing_selected.rs |
| C24 | Scn: untracked `docs/my notes.md` → `full docs/my notes.md` | green | tests/sdd_quick_usereport_rs_p1_c24_untracked_path_with_space.rs |
| C25 | Scn: untracked tests/x/README.md → `full tests/x/README.md` | green | tests/sdd_quick_usereport_rs_p1_c25_tests_subdir_readme_full.rs |
| C26 | Scn: tests/foo.rs + tests/bar.rs → `--test bar --test foo`, ends `passed: fmt-check clippy test bar foo` | green | tests/sdd_quick_usereport_rs_p1_c26_two_tests_sorted_scope.rs |
| C27 | Scn: real justfile holds `harness-quick base:` running `scripts/harness-quick.sh {{base}}` (text check) | green | tests/sdd_quick_usereport_rs_p1_c27_justfile_recipe_text.rs |

### Runs

| group | coder runs | green by | tokens | seconds |
|-------|-----------|----------|--------|---------|
| G1 (C1, justfile recipe) | 1 | sonnet | 16748 | 18 |
| G2 (C2–C27, scripts/harness-quick.sh) | 2 | sonnet | 33265 | 115 |

### Reader

- specs/features/quick-usereport-rs/reader.p1.md — 0 BLOCKER, 0 AMENDMENT, 0 DEFERRED, 0 NIT

### Behavioural verification

```
$ just harness-quick HEAD
scripts/harness-quick.sh HEAD
harness-quick: nothing selected
exit 0
$ sh scripts/harness-quick.sh --plan c6bc3a7 | head -4
full justfile
full scripts/harness-quick.sh
test sdd_quick_usereport_rs_p1_c10_hermetic_path_and_identity
test sdd_quick_usereport_rs_p1_c11_tests_only_delta
scripts/harness-quick.sh: line 83: printf: write error: Broken pipe
$ cp tests/sdd_quick_usereport_rs_p1_c1_justfile_recipe.rs tests/zz_probe.rs && just harness-quick HEAD | tail -1; rm tests/zz_probe.rs
harness-quick: passed: fmt-check clippy test zz_probe
exit (tail) above
$ just harness-quick deadbeef
scripts/harness-quick.sh deadbeef
harness-quick: could not check: base deadbeef does not resolve to a commit
error: recipe `harness-quick` failed on line 32 with exit code 2
exit 2
```
