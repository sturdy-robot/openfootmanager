Cloud run board-9a-r2fix-14dec: DONE

Setup: worked. apt libs installed (exit 0); toolchain 1.95.0 (rustc/cargo 1.95.0) installed from rust-toolchain.toml. Rust only, so no npm ci.
Tree: origin/feat/board-mandates fetched into local branch `pre`; HEAD = 7b9a75f88ddba974fed9b84bf48071b0a701a2bd (matches expected). Upstream added and fetched. Nothing merged. (Session started on ae5e94e; this result branch is based on it.)

| gate | command (from src-tauri/) | exit | counts |
|---|---|---|---|
| fmt | cargo fmt --all -- --check | 0 | no diff |
| clippy | cargo clippy --locked -p ofm_core --all-targets -- -D warnings | 0 | no errors (only ts-rs "failed to parse serde attribute" build warnings) |
| core tests | cargo test -p ofm_core --lib board_objectives | 0 | 27 passed; 0 failed; 2588 filtered out |
| db test | cargo test -p db board_objectives_follow_a_mid_season_move_through_save_and_load | 0 | 1 passed; 0 failed; 506 filtered out (lib; other test binaries 0 matched) |

Failures: none.

board_objectives tests (all ok, module board_objectives::tests::):
a_league_nobody_leaves_is_mid_table_all_the_way_down; a_club_the_board_set_no_mandate_for_gets_no_objectives; a_manager_taking_over_is_set_the_contracts_points_on_top_of_the_clubs; a_manager_appointed_after_the_last_match_is_set_no_objectives; a_contract_is_measured_on_the_phase_that_issued_it; a_manager_who_collects_the_contracts_points_meets_it; a_season_short_of_the_place_and_the_points_misses_the_mandate; a_season_that_collects_the_points_meets_the_mandate_below_its_place; a_mandate_for_the_whole_edition_is_not_added_to_the_points_already_won; a_target_reads_as_a_fight_against_the_drop_only_within_two_places_of_it; an_old_saves_objectives_stay_with_the_phase_that_set_them (PASSES); board_objectives_are_keyed_on_the_users_league_season_not_the_mirror; evaluate_objectives_distinguishes_some_met_from_majority_met; generate_objectives_creates_targets_and_board_message; generate_objectives_does_not_duplicate_existing_board_message; objective_progress_reads_the_users_league_not_a_cup_in_the_mirror; generate_objectives_does_not_resend_the_briefing_the_player_deleted; switching_clubs_regenerates_the_new_clubs_objectives; the_place_and_the_points_count_as_one_demand; the_wins_milestone_is_not_a_demand; the_clubs_points_from_before_the_takeover_do_not_meet_the_contract; update_objective_progress_keeps_all_objectives_in_progress_until_league_completion; update_objective_progress_marks_every_objective_met_once_league_is_complete; update_objective_progress_only_marks_league_position_met_after_all_fixtures_finish; wages_exactly_on_budget_meet_the_financial_stability_objective; update_objective_progress_tracks_financial_stability_from_finance_snapshot_only_after_completion; wages_one_over_budget_miss_the_financial_stability_objective.

Revert check (clean tree before and after; `git status` clean afterwards):
| anchor count | mutation | exit | failed tests | expected failed |
|---|---|---|---|---|
| 1 (line 299 of board_objectives.rs) | `if false && !set_from_a_mandate {` | 101 | an_old_saves_objectives_stay_with_the_phase_that_set_them (only one; 26 passed, 1 failed) | yes |
Panic: `crates/ofm_core/src/board_objectives.rs:970:9: assertion failed: objective_by_id(&game, "obj_position").met`. It compiled; no compile error.
