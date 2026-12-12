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

## Phase 2 — Reader scan for Markdown and data files

### Criteria

| id | criterion | status | test file |
|----|-----------|--------|-----------|
| C1 | Req 9: data path selected by reader scan over tracked+untracked `*.rs` in `src/`,`tests/`; fixed strings; `//` lines ignored; path boundary; parent dir + `/` (not root, not grandparent); `tests/<stem>.rs` → test `<stem>`, `src/` → full; no match → nothing | green | tests/sdd_quick_usereport_rs_p2_c1_reader_scan_comments_and_grandparent.rs |
| C2 | Req 10: data path named by another tracked file (git grep -I -F, minus block files, src/tests `*.rs`, the path itself; boundary rule) → full; changed and deleted; full wins over 9 | green | tests/sdd_quick_usereport_rs_p2_c2_data_path_named_by_tracked_file.rs |
| C3 | Req 11: `TREE_READERS` space-separated stem list in the script, empty today; every data path also selects each listed target | green | tests/sdd_quick_usereport_rs_p2_c3_tree_readers.rs |
| C4 | `tests/reads.rs` has `include_str!("../skills/a/SKILL.md")`, `skills/a/SKILL.md` changes → `--plan` prints `test reads`, no `full` line | green | tests/sdd_quick_usereport_rs_p2_c4_include_str_reader_selects_test.rs |
| C5 | `tests/reads.rs` names `docs/schemas/`, `docs/schemas/x.json` changes → `--plan` prints `test reads` | green | tests/sdd_quick_usereport_rs_p2_c5_directory_named_by_test_selects_reader.rs |
| C6 | nobody names `docs/notes.md` or `docs/`, it changes → `--plan` prints `nothing selected` | green | tests/sdd_quick_usereport_rs_p2_c6_unnamed_data_path_nothing_selected.rs |
| C7 | only mention of `docs/notes.md` is a `// docs/notes.md` comment line in a test → `nothing selected` | green | tests/sdd_quick_usereport_rs_p2_c7_comment_only_mention_nothing_selected.rs |
| C8 | a test names `NOTES.md.bak`, nobody names `NOTES.md`, root `NOTES.md` changes → `nothing selected` | green | tests/sdd_quick_usereport_rs_p2_c8_root_level_data_path_no_parent_rule.rs |
| C9 | `src/x.rs` has `include_str!("../docs/t.md")`, `docs/t.md` changes → `--plan` prints `full docs/t.md` | already_implemented | tests/sdd_quick_usereport_rs_p2_c9_src_reader_full.rs |
| C10 | tracked `CLAUDE.md` names `docs/architecture.md`, it is changed or deleted → `--plan` prints `full docs/architecture.md` | already_implemented | tests/sdd_quick_usereport_rs_p2_c10_named_by_claude_md_full.rs |
| C11 | `README.md` changes, only `.harness/` or `specs/handoff/` files name it → no full contract | green | tests/sdd_quick_usereport_rs_p2_c11_block_files_naming_data_path_select_nothing.rs |
| C12 | a test reads `README.md`, `README.md` changes, real run → stub cargo runs `test ... --test <stem>`, exit 0 | green | tests/sdd_quick_usereport_rs_p2_c12_readme_reader.rs |
| C13 | tree-reader list holds `walk`, any data path changes → `--plan` prints `test walk` | green | tests/sdd_quick_usereport_rs_p2_c13_tree_readers_walk.rs |
| C14 | `tests/reads.rs` and tracked `CLAUDE.md` both name `docs/a.md`, it changes → `--plan` prints `full docs/a.md`, real run calls only `just harness-verify` | already_implemented | tests/sdd_quick_usereport_rs_p2_c14_data_path_named_by_tracked_file_full.rs |
| C15 | deleted `docs/gone.md` named only by `tests/reads.rs` → `--plan` prints `test reads` | green | tests/sdd_quick_usereport_rs_p2_c15_deleted_data_path_reader.rs |
| C16 | changed `tests/foo.rs` and changed `skills/a/SKILL.md` read by `tests/reads.rs` → `--plan` prints `test foo` and `test reads`, no `full` line | green | tests/sdd_quick_usereport_rs_p2_c16_changed_test_and_read_data.rs |

### Runs

| group | coder runs | green by | tokens | seconds |
|-------|-----------|----------|--------|---------|
| G1 | 3 | sonnet | 37514 | 82 |

The coder reached green on run 3 by giving `//` comment lines a parent-rule exception, against Req 9, because the C5 test placed its only mention of `docs/schemas/` in a `//` line. Agent decision (`quick-usereport-rs/triage-1`): the exception was removed and the C5 test now names `docs/schemas/` in a code line. Three Phase 1 tests pinned the Phase 1 interim rule (a data path selects full, Req 4) and were updated: c3 and c24 use non-data paths under `assets/` for their NUL-safety cases, and c4 expects `nothing selected` for unread data paths.

### Reader

none: review reads this range

### Behavioural verification

```
$ sh scripts/harness-quick.sh --plan HEAD        # delta: script, p1/p2 tests, report
full scripts/harness-quick.sh
test sdd_quick_usereport_rs_p1_c24_untracked_path_with_space
test sdd_quick_usereport_rs_p1_c3_nul_safe_delta
test sdd_quick_usereport_rs_p1_c4_path_classes
test sdd_quick_usereport_rs_p2_c5_directory_named_by_test_selects_reader
exit 0
$ printf 'probe\n' > docs/zz-probe-p2.md; sh scripts/harness-quick.sh --plan HEAD | grep -v '^test sdd_quick'
full scripts/harness-quick.sh
test sdd_version_2_phase6        # reads docs/schemas/..., the parent rule hits docs/
exit 0
```

`TREE_READERS=` is empty (`scripts/harness-quick.sh:21`).

### Checks to build

- A `tests/*.rs` that calls `read_dir`, `WalkDir` or `walkdir` while its stem is missing from `TREE_READERS` in `scripts/harness-quick.sh`; check in a test file `tests/harness_quick_tree_readers.rs`.
