Cloud run board-pr7-pre: DONE

Setup worked: apt libs installed, Rust 1.95.0 (rust-toolchain.toml), Node v26.14.0 (lts/* at run time; container default was v22.23.5), npm 11.21.3, Biome 2.5.5 (not 0.3.3).
Tree: `pre` = origin/feat/board-settlement 975185b1a3e6f1d0ccbde5daa1301a60688a3ee1. `git merge --no-edit upstream/develop` said "Already up to date." HEAD = 975185b1…; upstream/develop = 73e0a0a883ff2fdf0ab1d9f0628c7836d81eea04; origin/measure/club-ovr = 7cbf785eda2adc3bb2848d6ac930f986d2af8e3a. Harness patch: 1353 lines.

## Gates
| gate | command | exit | counts |
|---|---|---|---|
| fmt | cargo fmt --all -- --check | 0 | |
| clippy | cargo clippy --locked --workspace --all-targets -- -D warnings | **101** | 1 error (below) |
| clippy mcp | same + --features mcp | **101** | same 1 error |
| tests | cargo test --workspace --no-fail-fast | 0 | 6129 passed, 0 failed, 116 ignored (157 suites) |
| tests mcp | cargo test --lib --features mcp --no-fail-fast | 0 | 1047 passed, 0 failed, 1 ignored |
| wire_types | cargo test --manifest-path src-tauri/Cargo.toml --test wire_types | 0 | 9 passed, 0 failed |
| judged_repair_tests | cargo test -p ofm_core --lib judged_repair_tests | 0 | 2 passed: a_repaired_fixture_from_before_a_stint_began_is_not_judged_for_it, a_league_fixture_repaired_on_load_is_judged_against_its_scoreline_expectation |
| board_judgement | cargo test -p ofm_core --lib board_judgement | 0 | 11 passed: drift::{every_board_moves_the_same_share_of_the_way_back_to_the_middle, a_manager_out_of_work_has_no_board_to_drift, boards_the_same_distance_either_side_of_the_middle_end_the_same_distance_from_it}; matches::{a_club_that_cannot_field_eleven_leaves_its_match_unjudged, a_result_with_no_expectation_moves_no_board, a_fixture_from_before_a_stint_began_is_not_judged_for_it, a_result_from_before_the_manager_took_charge_is_judged_for_nobody, a_settled_fixture_is_settled_once, both_boards_weigh_the_same_match_by_the_same_rule, the_steps_of_a_season_add_up_to_its_rounded_total, the_stronger_side_is_expected_more_and_each_side_names_its_managers_stint} |
| npm ci | npm ci | 0 | |
| format | npm run format:check | 0 | |
| lint | npm run lint | 0 | |
| knip | npm run knip | 0 | |
| build | npm run build | 0 | |
| npm test | npm test | **1** | 1 failed, 5432 passed (5433); 1 failed file, 497 passed (498) |
| i18n | npm exec --no -- vitest run src/i18n | 0 | 99 passed (99), 13 files |

## Failures in full
1. **clippy (both runs)**, `crates/ofm_core/src/board_judgement/matches.rs:42:5`:
```
error: unused variable: `league`
  --> crates/ofm_core/src/board_judgement/matches.rs:42:5
42 |     league: &League,
   = note: `-D unused-variables` implied by `-D warnings`
error: could not compile `ofm_core` (lib) due to 1 previous error
```
The parameter `league` of `pub(crate) fn expected_for_fixture_settled_by` is never used in the PR tree. Clippy stops at this error, so no later lint was reached.
2. **npm test**: `src/components/tactics/TacticsTab.slotPosition.test.tsx > TacticsTab slot positions > keeps the focus on the slot's select across the refresh a move causes`:
`expect(element).toHaveFocus()`. Expected the combobox button aria-label "tactics.slotPositionLabel: M2"; received `<body>`. Re-run alone on the same tree: 2 passed, 0 failed. So it fails in the full suite and passes in isolation (looks flaky under load; not proven).

`git status --short` after the frontend gates: only `?? test-mcp.txt` and `?? test-workspace.txt`. No tracked file changed.

## Revert checks (each from a clean tree, restored after; tree clean)
| id | anchor count | failed tests | expected failed |
|---|---|---|---|
| G1 | 1 | board_judgement::matches::tests::a_settled_fixture_is_settled_once | yes |
| J1 | 1 | post_match_reactions::an_ai_managers_board_weighs_the_same_match_by_the_same_rule, kick_off_expectation::an_ai_match_the_turn_plays_keeps_its_kick_off_expectation_and_moves_both_boards; also apply_match_report_board_satisfaction_decreases_on_loss, apply_match_report_board_satisfaction_increases_on_win, apply_match_report_satisfaction_clamps, kick_off_expectation::the_users_unwatched_match_keeps_its_kick_off_expectation_and_moves_both_boards, post_match_reactions::a_played_match_is_judged_against_the_expectation_it_kicked_off_with, post_match_reactions::the_board_weighs_the_result_against_expectation_and_the_fans_by_a_fixed_amount (8 failed, 131 passed) | yes |
| J2 | 1 | post_match_reactions::a_league_result_keeps_the_expectation_it_was_judged_against; also the same 8 as J1 incl. an_ai_managers_board… (9 failed, 130 passed) | yes |
| D1 | 1 | turn::dormant::judged_tests::a_dormant_league_match_is_judged_against_the_scoreline_expectation_it_kicked_off_with (1 failed, 4 passed) | yes |
| D2 | 1 | same single test | yes |
| T1 | 1 | a_fixture_from_before_a_stint_began_is_not_judged_for_it (board_judgement); a_repaired_fixture_from_before_a_stint_began_is_not_judged_for_it (judged_repair_tests) | yes |
| R1 | 1 | a_league_fixture_repaired_on_load_is_judged_against_its_scoreline_expectation and a_repaired_fixture_from_before_a_stint_began_is_not_judged_for_it (2 failed, 0 passed) | yes |
| R2 | 1 | a_league_fixture_repaired_on_load_is_judged_against_its_scoreline_expectation (1 failed, 1 passed) | yes |

No compile errors in any mutant.

## Identity of the simulation (a = 73e0a0a8, b = 975185b1; harness applied cleanly with --3way)
Runs: BOARD_SEED_FIRST=21 BOARD_SEEDS=12 BOARD_SKIP_USER=1, release. All four exit 0. Wall times: a-world 372s, a-followed 171s, b-world 360s, b-followed 167s.
| scope | BOARD_ lines a / b | BOARD_AI_SUMMARY (12 lines each) | sorted BOARD_ diff |
|---|---|---|---|
| world | 122052 / 122052 | identical | empty, 0 differing lines |
| followed (BOARD_AI_SCOPE=followed) | 121920 / 121920 | identical | empty, 0 differing lines |

Verdict: the simulation output is identical between develop and this PR in both scopes.

Files at the repo root: test-workspace.txt, test-mcp.txt, identity-{a,b}-{world,followed}.txt.
