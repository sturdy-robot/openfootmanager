Cloud run board-pr7-r2: DONE

Setup: apt libs installed; Rust 1.95.0 (rust-toolchain.toml) installed; npm ci OK. Node: container default v22.23.5, so installed lts/* = v26.14.0 (npm 11.21.3) for all frontend gates. Biome 2.5.5 (not 0.3.3).

## Merge
Checked out origin/feat/board-settlement = 6a38cbebdb07f37daa37ad9100d80a2cf451cbc3 as `pre`. `git merge --no-edit upstream/develop` -> "Already up to date." HEAD = 6a38cbebdb07f37daa37ad9100d80a2cf451cbc3; upstream/develop = 813cb40f39931a49501efbf702f3279fa70aa47f. No commits brought in.

## Gates
| gate | command | exit | counts |
|---|---|---|---|
| fmt | cargo fmt --all -- --check | 0 | |
| clippy | cargo clippy --locked --workspace --all-targets -- -D warnings | 0 | |
| clippy mcp | ... --features mcp -- -D warnings | 0 | |
| test workspace | cargo test --workspace --no-fail-fast | 0 | 5985 passed, 0 failed, 77 ignored (116 suites) |
| test mcp | cargo test --lib --features mcp --no-fail-fast | 0 | 1098 passed, 0 failed, 1 ignored |
| wire_types | cargo test --manifest-path src-tauri/Cargo.toml --test wire_types | 0 | 9 passed, 0 failed, 0 ignored |
| judged_repair_tests | cargo test -p ofm_core --lib judged_repair_tests | 0 | 2 passed: a_repaired_fixture_from_before_a_stint_began_is_not_judged_for_it, a_league_fixture_repaired_on_load_is_judged_against_its_scoreline_expectation |
| board_judgement | cargo test -p ofm_core --lib board_judgement | 0 | 12 passed (incl. a_settled_fixture_is_settled_once, a_manager_appointed_on_match_day_answers_for_that_match, a_fixture_from_before_a_stint_began_is_not_judged_for_it) |
| turn_tests | cargo test -p ofm_core --test turn_tests a_match_report_applied_twice_counts_once | 0 | 1 passed: a_match_report_applied_twice_counts_once |
| format:check | npm run format:check | 0 | 1187 files checked |
| lint | npm run lint | 0 | 156 infos, no errors/warnings |
| knip | npm run knip | 0 | 2 config hints only |
| build | npm run build | 0 | built |
| npm test | npm test | 0 | 502 files passed, 5457 tests passed, 0 failed (440.60s) |
| i18n | npm exec --no -- vitest run src/i18n | 0 | 14 files, 101 tests passed |

## Failures
None in any gate.

## Revert checks
| id | anchor count | failed tests | expected failed |
|---|---|---|---|
| B1 | 1 | a_match_report_applied_twice_counts_once | yes |
| B2 | 1 | board_judgement::matches::tests::a_manager_appointed_on_match_day_answers_for_that_match | yes |
| T1 | 1 | a_fixture_from_before_a_stint_began_is_not_judged_for_it; catchup::judged_repair_tests::a_repaired_fixture_from_before_a_stint_began_is_not_judged_for_it | yes (both) |
| G1 | 1 | a_settled_fixture_is_settled_once; a_match_report_applied_twice_counts_once | yes (both) |
| D1 | 1 | turn::dormant::judged_tests::a_dormant_league_match_is_judged_against_the_scoreline_expectation_it_kicked_off_with | yes |
| D2 | 1 | same as D1 | yes |
| R1 | 1 | a_league_fixture_repaired_on_load_is_judged_against_its_scoreline_expectation; also a_repaired_fixture_from_before_a_stint_began_is_not_judged_for_it | yes (expected one failed; one extra also failed) |
| R2 | 1 | a_league_fixture_repaired_on_load_is_judged_against_its_scoreline_expectation | yes |

No compile errors in any revert check. Tree restored with `git checkout -- src-tauri` after each (no tracked changes).

## git status --short after frontend gates
Only `?? test-mcp.txt` and `?? test-workspace.txt` (the committed logs); no tracked-file changes.
