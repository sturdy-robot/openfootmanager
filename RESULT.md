Cloud run board-pr6-pre2: DONE

Setup worked: apt libs installed, Rust 1.95.0 (pinned) via rustup, Node v22.23.5, `npm ci` ok (biome 2.5.5, not 0.3.3).

## 1. Merge
`pre` = origin/feat/board-match-judgement = 71a7a9fbdca9a85ee852d3a297da399d5cec5dea. `git merge --no-edit upstream/develop` → "Already up to date." HEAD = 71a7a9fbdca9a85ee852d3a297da399d5cec5dea. upstream/develop = 7726d95fa35a71d2425ad6c9f62ea56ef613cdd6 (contains 7726d95fa). No commits brought in.

## Gates
| gate | command | exit | counts |
|---|---|---|---|
| fmt | cargo fmt --all -- --check | 0 | clean |
| clippy | cargo clippy --locked --workspace --all-targets -- -D warnings | 0 | |
| clippy mcp | ... --features mcp -- -D warnings | 0 | |
| test workspace | cargo test --workspace --no-fail-fast | 0 | 5907 passed, 0 failed, 76 ignored (115 suites) |
| test mcp | cargo test --lib --features mcp --no-fail-fast | 0 | 1047 passed, 0 failed, 1 ignored |
| wire_types | cargo test --manifest-path src-tauri/Cargo.toml --test wire_types | 0 | 9 passed, 0 failed |
| biome | node_modules/.bin/biome --version | 0 | 2.5.5 |
| format:check | npm run format:check | 0 | |
| lint | npm run lint | 0 | |
| knip | npm run knip | 0 | |
| build | npm run build | 0 | |
| npm test | npm test | exit not captured (shell timed out, ran in background; vitest reported success) | 498 files passed, 5433 tests passed, 0 failed |
| i18n | npm exec --no -- vitest run src/i18n | 0 | 13 files, 99 tests passed |

Failures: none.

## Revert table (each anchor matched exactly once)
| id | count | failed tests | expected failed |
|---|---|---|---|
| J1 | 1 | apply_match_report_board_satisfaction_decreases_on_loss, ..._increases_on_win, apply_match_report_satisfaction_clamps, kick_off_expectation::an_ai_match_the_turn_plays_keeps_its_kick_off_expectation_and_moves_both_boards, kick_off_expectation::the_users_unwatched_match_keeps_its_kick_off_expectation_and_moves_both_boards, post_match_reactions::a_played_match_is_judged_against_the_expectation_it_kicked_off_with, ::an_ai_managers_board_weighs_the_same_match_by_the_same_rule, ::the_board_weighs_the_result_against_expectation_and_the_fans_by_a_fixed_amount | yes |
| J2 | 1 | the same 8 as J1 plus post_match_reactions::a_league_result_keeps_the_expectation_it_was_judged_against (9) | yes |
| J3 | 1 | kick_off::a_league_match_kicks_off_with_what_each_side_is_expected_to_take | yes |
| J4 | 1 | board_judgement::matches::tests::the_steps_of_a_season_add_up_to_its_rounded_total | yes |
| J5 | 1 | board_judgement::matches::tests::a_result_from_before_the_manager_took_charge_is_judged_for_nobody | yes |
| J6 | 1 | the_rollover_moves_every_board_part_of_the_way_back_toward_the_middle | yes |
| J7 | 1 | an_ai_managers_club_in_the_same_state_feels_the_same_pressure | yes |
| J8 | 1 | league::match_result_tests::a_result_with_expected_points_reads_back_whole, competition_repo::tests::a_competition_results_expected_points_survive_a_save, league_repo::tests::a_results_expected_points_survive_a_save | yes |
| J9 | 1 | a_career_after_the_rollover_loads_back_unchanged, a_career_after_two_seasons_has_no_calendar_repairs, a_reversed_archived_table_is_a_difference, the_live_game_leaves_no_fixtures_scheduled_in_the_past | n/a (4 fail, all rollover-career tests) |
| D1 | 1 | turn::dormant::judged_tests::a_dormant_league_match_is_judged_against_the_scoreline_expectation_it_kicked_off_with | yes |
| D2 | 1 | same single test | yes |
| H1 | 1 | kick_off_expectation::an_ai_match_the_turn_plays_keeps_its_kick_off_expectation_and_moves_both_boards | yes |
| H2 | 1 | kick_off_expectation::the_users_unwatched_match_keeps_its_kick_off_expectation_and_moves_both_boards | yes |
| H3 | 1 | commands::live_match::tests::finishing_a_live_match_keeps_the_expectation_its_session_kicked_off_with | yes |
| R1 | 1 | board_judgement::drift::tests::boards_the_same_distance_either_side_of_the_middle_end_the_same_distance_from_it | yes |
| P1 | 1 | league::tests::a_win_is_worth_three_points_a_draw_one_and_a_defeat_none (only) | yes |

All mutants caught; src-tauri restored after each.

## git status --short after frontend
No changes to tracked files (only untracked test-workspace.txt / test-mcp.txt).
