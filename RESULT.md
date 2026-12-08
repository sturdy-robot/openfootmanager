Cloud run board-pr6-pre: DONE

Setup worked: apt libs installed, Rust 1.95.0 (rust-toolchain.toml), Node v26.14.0 (current lts/*), `npm ci` exit 0.

## 1. Merge
`pre` = origin/feat/board-match-judgement = 64e555f1fe06fb3754949208b28e2a6fa09213c5. `git merge --no-edit upstream/develop` said "Already up to date." HEAD stayed 64e555f1fe06fb3754949208b28e2a6fa09213c5. upstream/develop = 7726d95fa35a71d2425ad6c9f62ea56ef613cdd6.

## Gates
| gate | command | exit | counts |
|---|---|---|---|
| fmt | cargo fmt --all -- --check | 0 | clean |
| clippy | clippy --locked --workspace --all-targets -D warnings | 0 | only ts-rs "failed to parse serde attribute" notes (alias) |
| clippy mcp | same, --features mcp | 0 | |
| test workspace | cargo test --workspace --no-fail-fast | 0 | 5902 passed, 0 failed, 76 ignored (115 result lines) |
| test mcp | cargo test --lib --features mcp --no-fail-fast | 0 | 1046 passed, 0 failed, 1 ignored |
| wire_types | cargo test --test wire_types | 0 | 9 passed, 0 failed |
| biome | node_modules/.bin/biome --version | 0 | Version: 2.5.5 |
| format:check | npm run format:check | 0 | |
| lint | npm run lint | 0 | |
| knip | npm run knip | 0 | |
| build | npm run build | 0 | |
| npm test | npm test | **1** | 497 files passed, 1 failed; 5432 tests passed, 1 failed (5433) |
| i18n | vitest run src/i18n | 0 | 13 files, 99 tests passed |

## Failure in full
`npm test`: FAIL src/dev/pageHarness/squadFilterNavigation.test.tsx > Squad filter navigation > retains the squad filters when returning from a player profile (1676ms): `TestingLibraryElementError: Unable to find role="combobox" and name "Pos"`.
That run overlapped a cargo build on 4 cores (the suite took 615s). Rerun of that file alone, with nothing else running: exit 0, 4/4 passed. Probably load-related flake. Not re-run as a full suite.

## git status after the frontend
No tracked-file changes. Only untracked test-workspace.txt and test-mcp.txt.

## Revert checks
Each anchor matched 1 time. src-tauri was restored with `git checkout -- src-tauri` before and after each check.
| id | anchor count | failed tests | expected failed |
|---|---|---|---|
| J1 | 1 | apply_match_report_board_satisfaction_decreases_on_loss, apply_match_report_board_satisfaction_increases_on_win, apply_match_report_satisfaction_clamps, post_match_reactions::a_played_match_is_judged_against_the_expectation_it_kicked_off_with, post_match_reactions::an_ai_managers_board_weighs_the_same_match_by_the_same_rule, post_match_reactions::the_board_weighs_the_result_against_expectation_and_the_fans_by_a_fixed_amount | yes (plus 4 others) |
| J2 | 1 | the three apply_match_report_* tests above, post_match_reactions::a_league_result_keeps_the_expectation_it_was_judged_against, ::a_played_match_is_judged_against_the_expectation_it_kicked_off_with, ::an_ai_managers_board_weighs_the_same_match_by_the_same_rule, ::the_board_weighs_the_result_against_expectation_and_the_fans_by_a_fixed_amount | yes (plus 6 others) |
| J3 | 1 | kick_off::a_league_match_kicks_off_with_what_each_side_is_expected_to_take | yes |
| J4 | 1 | board_judgement::matches::tests::the_steps_of_a_season_add_up_to_its_rounded_total | yes |
| J5 | 1 | board_judgement::matches::tests::a_result_from_before_the_manager_took_charge_is_judged_for_nobody | yes |
| J6 | 1 | the_rollover_moves_every_board_part_of_the_way_back_toward_the_middle | yes |
| J7 | 1 | an_ai_managers_club_in_the_same_state_feels_the_same_pressure | yes |
| J8 | 1 | league::match_result_tests::a_result_with_expected_points_reads_back_whole, repositories::competition_repo::tests::a_competition_results_expected_points_survive_a_save, repositories::league_repo::tests::a_results_expected_points_survive_a_save | yes (all 3) |
| J9 | 1 | a_career_after_the_rollover_loads_back_unchanged, a_career_after_two_seasons_has_no_calendar_repairs, a_reversed_archived_table_is_a_difference, the_live_game_leaves_no_fixtures_scheduled_in_the_past | yes (rolled-over career tests) |
| D1 | 1 | turn::dormant::judged_tests::a_dormant_league_match_is_judged_against_the_scoreline_expectation_it_kicked_off_with | yes |
| D2 | 1 | same test as D1 | yes |

Delivery: test-workspace.txt and test-mcp.txt are in a separate commit before this RESULT.md commit, on cloud-run/board-pr6-pre (based on ae5e94e).
