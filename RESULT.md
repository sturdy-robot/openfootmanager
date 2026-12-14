Cloud run board-9a-rank-14dec: DONE

## Setup
Worked. apt libs installed (exit 0); Rust 1.95.0 (rust-toolchain.toml, with clippy+rustfmt) already present; no Node/frontend gates (job says Rust only). The session's checkout is the fork (origin); I added `upstream` and fetched both.

## Tree
- origin/feat/board-mandates = `8053e1bfb7f00b8511238fc831012ab7297b9d7b` (as expected); local branch `pre` from it.
- `git merge --no-edit upstream/develop`: **"Already up to date." — merged nothing** (no conflict).
- HEAD = `8053e1bfb7f00b8511238fc831012ab7297b9d7b`; upstream/develop = `9999d4a5e59b3ab6605788939e93e3dba4e47b14`.
- Result branch is based on the session's starting commit `ae5e94e7c56fd180c0873c07b9d51d42fc54c577`, not on `pre`.

## Gates (from src-tauri/, on HEAD above)
| gate | command | exit | counts |
|---|---|---|---|
| fmt | `cargo fmt --all -- --check` | 0 | clean |
| clippy | `cargo clippy --locked --workspace --all-targets -- -D warnings` | 0 | no errors (only ts-rs "failed to parse serde attribute" warnings from a dependency build step; not denied) |
| clippy mcp | same `--features mcp` | 0 | no errors |
| test workspace | `cargo test --workspace --no-fail-fast` | 0 | 118 suites; passed 6082, failed 0, ignored 78 |
| test mcp | `cargo test --lib --features mcp --no-fail-fast` | 0 | passed 1116, failed 0, ignored 1 |
| wire_types | `cargo test --manifest-path Cargo.toml --test wire_types` | 0 | 9 passed, 0 failed |
| mandate filter | `-p ofm_core --lib board_expectations::mandate` | 0 | 24 passed |
| team_selection | `-p ofm_core --lib slices::team_selection` | 0 | 20 passed |
| career::tests | `-p ofm_core --lib career::tests` | 0 | 42 passed |
| board_objectives | `-p ofm_core --lib board_objectives` | 0 | 24 passed |

## Failures
None. No clippy/compile errors, no failing tests.

## Filter test lists (no filter matched zero tests)
The four required tests are in the mandate list and all `ok`.

**board_expectations::mandate** — test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 2555 filtered out; finished in 0.00s
```
board_expectations::mandate::tests::a_leader_less_than_a_place_ahead_is_not_asked_for_the_title ok
board_expectations::mandate::tests::a_leader_a_clear_place_ahead_is_asked_for_the_title ok
board_expectations::mandate::tests::a_clear_favourite_is_the_only_club_asked_for_the_title ok
board_expectations::mandate::tests::a_favourite_the_rivals_ambition_catches_is_not_asked_for_the_title ok
board_expectations::mandate::tests::a_lone_club_tops_its_table_and_an_edition_without_matches_has_no_targets ok
board_expectations::mandate::tests::a_manager_appointed_after_the_last_match_gets_no_contract ok
board_expectations::mandate::tests::a_manager_taking_over_mid_edition_gets_points_for_the_matches_left ok
board_expectations::mandate::tests::a_manager_in_charge_from_the_first_match_answers_for_the_whole_edition ok
board_expectations::mandate::tests::ambition_alone_never_makes_a_title_demand ok
board_expectations::mandate::tests::a_lone_rated_club_is_asked_for_points_not_a_place ok
board_expectations::mandate::tests::four_level_leaders_are_none_of_them_asked_for_the_title ok
board_expectations::mandate::tests::an_edition_under_way_without_mandates_gets_none ok
board_expectations::mandate::tests::an_edition_under_way_at_the_worlds_opening_gets_its_mandates ok
board_expectations::mandate::tests::every_rated_club_of_an_edition_not_yet_started_gets_its_mandate ok
board_expectations::mandate::tests::level_clubs_are_ranked_by_their_request_before_ambition_then_by_their_order ok
board_expectations::mandate::tests::the_board_never_asks_for_a_place_in_the_drop_zone ok
board_expectations::mandate::tests::targets_follow_the_clubs_ranked_by_expected_finish ok
board_expectations::mandate::tests::the_expected_finishes_share_out_the_places_of_the_table ok
board_expectations::mandate::tests::the_mandate_is_met_by_the_finish_or_by_the_points ok
board_expectations::mandate::tests::the_ninth_of_twenty_is_asked_for_the_top_half ok
board_expectations::mandate::tests::the_points_floor_sits_under_the_request_within_what_the_season_allows ok
board_expectations::mandate::tests::mandates_are_issued_once ok
board_expectations::mandate::tests::the_phase_still_being_played_binds_a_split_season ok
board_expectations::mandate::tests::the_weakest_club_is_asked_to_stay_up_not_to_finish_in_the_drop_zone ok
```

**slices::team_selection** — test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 2559 filtered out; finished in 0.09s
```
slices::team_selection::tests::a_club_is_shown_with_its_club_ovr_not_its_roster_mean ok
slices::team_selection::tests::a_club_with_no_mandate_has_no_opening_expectation ok
slices::team_selection::tests::a_cup_winner_berth_does_not_promise_a_continental_place_for_league_position ok
slices::team_selection::tests::a_continental_expectation_requires_a_berth_at_the_target_position ok
slices::team_selection::tests::a_manager_between_jobs_is_not_shown_every_rating ok
slices::team_selection::tests::a_playoff_winner_berth_does_not_promise_a_continental_place_for_league_position ok
slices::team_selection::tests::a_low_preview_in_a_league_nobody_leaves_reads_mid_table ok
slices::team_selection::tests::a_halfway_preview_reads_mid_table ok
slices::team_selection::tests::a_title_preview_matches_the_board_after_hiring ok
slices::team_selection::tests::a_title_target_keeps_its_label_when_it_also_earns_a_continental_place ok
slices::team_selection::tests::before_a_career_every_club_is_rated ok
slices::team_selection::tests::a_top_half_preview_matches_the_board_after_hiring ok
slices::team_selection::tests::club_facts_come_from_the_selected_club ok
slices::team_selection::tests::competitions_are_only_the_clubs_actual_entries ok
slices::team_selection::tests::key_players_are_the_best_five_of_the_clubs_own_squad ok
slices::team_selection::tests::once_a_career_has_a_club_nothing_is_rated_here ok
slices::team_selection::tests::short_and_empty_squads_only_return_existing_key_players ok
slices::team_selection::tests::legacy_competitions_use_standings_when_participants_are_absent ok
slices::team_selection::tests::reputation_words_follow_the_existing_boundaries ok
slices::team_selection::tests::opening_expectation_survives_the_real_career_bootstrap ok
```

**career::tests** — test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 2537 filtered out; finished in 0.37s
```
career::tests::a_brazilian_career_starts_no_board_stint_after_its_opening_day ok
career::tests::a_brazilian_career_opens_on_the_start_of_its_clubs_season ok
career::tests::a_brazilian_career_reissues_the_forecasts_of_its_rewound_season ok
career::tests::a_brazilian_club_shows_its_board_mandate_before_and_after_the_career_opens ok
career::tests::a_career_opening_sets_the_boards_mandates ok
career::tests::choosing_a_club_that_does_not_exist_is_refused_and_changes_nothing ok
career::tests::a_career_that_opens_mid_season_is_not_pulled_back_to_its_clubs_season_start ok
career::tests::an_english_career_opens_on_the_clock_it_was_given ok
career::tests::every_position_is_granular_as_soon_as_the_career_starts ok
career::tests::opening_a_brazilian_career_dates_no_contract_after_the_opening_date ok
career::tests::the_player_takes_charge_of_the_chosen_club_and_of_no_other ok
player_career::tests::a_club_he_returned_to_lists_ahead_of_one_he_visited_once_in_the_same_last_season ok
player_career::tests::a_historical_season_begins_on_the_calendar_start_because_its_reset_day_is_not_kept ok
player_career::tests::a_historical_season_begins_on_the_day_its_rows_recorded ok
player_career::tests::a_line_carries_its_fee_clubs_and_loan_end_and_only_the_loan_season_is_a_loan ok
player_career::tests::a_line_is_tagged_with_its_kind_on_the_wire ok
player_career::tests::a_loanee_the_ledger_has_no_loan_entry_for_is_seeded_from_his_active_loan ok
player_career::tests::a_loans_purchase_ends_the_loan_without_moving_him ok
player_career::tests::a_move_is_placed_by_the_calendar_of_the_world_season_not_by_july ok
player_career::tests::a_move_with_no_stored_name_is_named_from_the_game ok
player_career::tests::a_retired_player_has_no_season_in_progress ok
player_career::tests::a_row_after_two_moves_on_one_day_skips_the_empty_visit_between_them ok
player_career::tests::a_row_on_the_day_of_a_loan_out_and_back_goes_to_the_visit_that_starts_that_day ok
player_career::tests::a_row_that_began_with_the_season_stays_a_loan_across_the_loans_purchase ok
player_career::tests::a_row_with_its_start_day_sits_at_the_visit_that_began_that_day ok
player_career::tests::a_start_day_the_month_lacks_is_the_months_last ok
player_career::tests::a_stint_with_no_appearance_does_not_shift_later_rows_onto_the_wrong_visit ok
player_career::tests::an_undated_opening_contract_still_seeds_the_first_spell_at_its_club ok
player_career::tests::an_unplayed_first_spell_at_a_club_is_a_known_ambiguity ok
player_career::tests::clubs_that_share_their_seasons_list_the_latest_stint_first ok
player_career::tests::each_move_is_written_where_it_happened_with_the_seasons_newest_first ok
player_career::tests::every_way_a_save_stored_no_club_is_one_row_by_club ok
player_career::tests::renewals_loan_returns_and_undated_moves_are_not_lines ok
player_career::tests::the_row_of_a_club_before_his_first_appearance_carries_its_start_day ok
player_career::tests::the_season_in_progress_begins_on_the_day_the_stats_were_reset ok
player_career::tests::the_season_in_progress_has_a_row_for_his_club_even_before_he_plays ok
player_career::tests::the_season_in_progress_is_split_by_club ok
player_career::tests::the_statistics_season_is_the_rollover_divisions_and_began_when_the_stats_reset ok
player_career::tests::the_totals_and_the_club_rows_sum_every_season_row ok
player_career::tests::a_career_with_no_ledger_lists_its_seasons_and_an_empty_one_is_empty ok
career::tests::a_region_the_player_asked_for_is_kept_alongside_the_clubs_own ok
career::tests::the_simulation_scope_follows_the_chosen_club ok
```

**board_objectives** — test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 2555 filtered out; finished in 0.00s
```
board_objectives::tests::a_league_nobody_leaves_is_mid_table_all_the_way_down ok
board_objectives::tests::a_club_the_board_set_no_mandate_for_gets_no_objectives ok
board_objectives::tests::a_manager_taking_over_is_set_the_contracts_points_on_top_of_the_clubs ok
board_objectives::tests::a_manager_who_collects_the_contracts_points_meets_it ok
board_objectives::tests::a_manager_appointed_after_the_last_match_is_set_no_objectives ok
board_objectives::tests::a_season_that_collects_the_points_meets_the_mandate_below_its_place ok
board_objectives::tests::a_target_reads_as_a_fight_against_the_drop_only_within_two_places_of_it ok
board_objectives::tests::a_season_short_of_the_place_and_the_points_misses_the_mandate ok
board_objectives::tests::board_objectives_are_keyed_on_the_users_league_season_not_the_mirror ok
board_objectives::tests::evaluate_objectives_distinguishes_some_met_from_majority_met ok
board_objectives::tests::generate_objectives_creates_targets_and_board_message ok
board_objectives::tests::generate_objectives_does_not_resend_the_briefing_the_player_deleted ok
board_objectives::tests::generate_objectives_does_not_duplicate_existing_board_message ok
board_objectives::tests::objective_progress_reads_the_users_league_not_a_cup_in_the_mirror ok
board_objectives::tests::the_place_and_the_points_count_as_one_demand ok
board_objectives::tests::the_clubs_points_from_before_the_takeover_do_not_meet_the_contract ok
board_objectives::tests::the_wins_milestone_is_not_a_demand ok
board_objectives::tests::switching_clubs_regenerates_the_new_clubs_objectives ok
board_objectives::tests::update_objective_progress_keeps_all_objectives_in_progress_until_league_completion ok
board_objectives::tests::update_objective_progress_marks_every_objective_met_once_league_is_complete ok
board_objectives::tests::update_objective_progress_only_marks_league_position_met_after_all_fixtures_finish ok
board_objectives::tests::update_objective_progress_tracks_financial_stability_from_finance_snapshot_only_after_completion ok
board_objectives::tests::wages_one_over_budget_miss_the_financial_stability_objective ok
board_objectives::tests::wages_exactly_on_budget_meet_the_financial_stability_objective ok
```

## Revert checks (`git checkout -- src-tauri` before/after; tree restored, clean)
| id | anchor count | failed tests | expected failed |
|---|---|---|---|
| R1 | 1 | targets_follow_the_clubs_ranked_by_expected_finish; a_leader_less_than_a_place_ahead_is_not_asked_for_the_title; level_clubs_are_ranked_by_their_request_before_ambition_then_by_their_order; the_ninth_of_twenty_is_asked_for_the_top_half | yes |
| T1 | 1 | level_clubs_are_ranked_by_their_request_before_ambition_then_by_their_order | yes |
| T2 | 1 | a_leader_a_clear_place_ahead_is_asked_for_the_title; a_clear_favourite_is_the_only_club_asked_for_the_title; a_favourite_the_rivals_ambition_catches_is_not_asked_for_the_title | yes |
| T3 | 1 | a_leader_less_than_a_place_ahead_is_not_asked_for_the_title; four_level_leaders_are_none_of_them_asked_for_the_title; a_favourite_the_rivals_ambition_catches_is_not_asked_for_the_title; ambition_alone_never_makes_a_title_demand; level_clubs_are_ranked_by_their_request_before_ambition_then_by_their_order; targets_follow_the_clubs_ranked_by_expected_finish | yes |
| T4 | 1 | ambition_alone_never_makes_a_title_demand | yes |
| D1 | 1 | the_weakest_club_is_asked_to_stay_up_not_to_finish_in_the_drop_zone | yes |

All six mutants compiled (no compile errors) and exited 101 (test failures). All failed tests are in `board_expectations::mandate::tests::`.

## Measurement
`MANDATE_SEEDS=21-24 cargo test --release -p season-harness --test measure_mandates -- --ignored --nocapture`: exit 0, wall time 291 s (includes release compile). mandates.txt: 1200 MANDATE rows, 60 MANDATE_EDITION lines (5 leagues x 4 seeds x 3 run seasons).

MANDATE_SUMMARY / MANDATE_MISSING lines verbatim (no MANDATE_MISSING lines):
```
MANDATE_SUMMARY editions_without_mandates 0
MANDATE_SUMMARY editions_with_title_demands 0 count 49
MANDATE_SUMMARY editions_with_title_demands 1 count 11
MANDATE_SUMMARY run_season 1 mandates 400 met 0.772 mean_target_minus_rank 0.80
MANDATE_SUMMARY run_season 2 mandates 400 met 0.725 mean_target_minus_rank 0.81
MANDATE_SUMMARY run_season 3 mandates 400 met 0.723 mean_target_minus_rank 0.80
MANDATE_SUMMARY ovr_rank_fifth 1 mandates 240 met 0.696 mean_target_minus_rank 2.79
MANDATE_SUMMARY ovr_rank_fifth 2 mandates 240 met 0.721 mean_target_minus_rank 2.37
MANDATE_SUMMARY ovr_rank_fifth 3 mandates 240 met 0.721 mean_target_minus_rank 0.60
MANDATE_SUMMARY ovr_rank_fifth 4 mandates 240 met 0.725 mean_target_minus_rank -0.13
MANDATE_SUMMARY ovr_rank_fifth 5 mandates 240 met 0.838 mean_target_minus_rank -1.63
```
MANDATE_EDITION lines of seed 21, verbatim (run seasons 1-3):
```
MANDATE_EDITION seed 21 run_season 1 league ar-d1-apertura season 2033 clubs 20 titles 1 lead_points 3.8 targets_by_rank 1,3,4,5,6,7,9,10,8,14,13,11,12,15,16,18,17,19,20,20
MANDATE_EDITION seed 21 run_season 1 league ar-d1-clausura season 2033 clubs 20 titles 1 lead_points 3.8 targets_by_rank 1,3,4,5,6,7,9,10,8,14,13,11,12,15,16,18,17,19,20,20
MANDATE_EDITION seed 21 run_season 1 league eng-d1 season 2033 clubs 20 titles 0 lead_points 1.6 targets_by_rank 2,3,4,5,6,8,9,7,11,12,13,14,10,15,16,16,16,16,16,16
MANDATE_EDITION seed 21 run_season 1 league eng-d2 season 2033 clubs 20 titles 0 lead_points 0.8 targets_by_rank 3,2,5,4,11,6,13,10,7,12,9,8,15,17,16,14,18,19,20,20
MANDATE_EDITION seed 21 run_season 1 league pt-d1 season 2033 clubs 20 titles 0 lead_points 1.2 targets_by_rank 2,3,4,5,6,8,7,10,9,11,13,12,16,14,18,15,19,17,20,20
MANDATE_EDITION seed 21 run_season 2 league ar-d1-apertura season 2034 clubs 20 titles 0 lead_points 1.2 targets_by_rank 2,6,8,4,5,12,13,7,9,3,11,10,15,16,14,18,19,17,20,20
MANDATE_EDITION seed 21 run_season 2 league ar-d1-clausura season 2034 clubs 20 titles 0 lead_points 1.2 targets_by_rank 3,10,12,8,7,20,16,6,11,2,17,9,14,15,5,20,18,4,19,13
MANDATE_EDITION seed 21 run_season 2 league eng-d1 season 2034 clubs 20 titles 1 lead_points 7.5 targets_by_rank 1,8,3,5,4,6,12,10,13,14,16,11,9,16,15,16,7,16,16,16
MANDATE_EDITION seed 21 run_season 2 league eng-d2 season 2034 clubs 20 titles 0 lead_points 1.4 targets_by_rank 3,6,4,7,17,13,12,2,8,18,10,9,5,19,11,16,20,14,20,15
MANDATE_EDITION seed 21 run_season 2 league pt-d1 season 2034 clubs 20 titles 0 lead_points 4.3 targets_by_rank 8,13,18,4,2,12,10,14,3,6,5,20,17,19,9,20,7,15,11,16
MANDATE_EDITION seed 21 run_season 3 league ar-d1-apertura season 2035 clubs 20 titles 0 lead_points 0.3 targets_by_rank 4,14,9,2,13,3,6,17,11,12,5,7,16,10,8,15,19,18,20,20
MANDATE_EDITION seed 21 run_season 3 league ar-d1-clausura season 2035 clubs 20 titles 1 lead_points 5.4 targets_by_rank 7,3,8,1,13,4,14,18,17,11,10,20,6,16,5,12,9,19,15,20
MANDATE_EDITION seed 21 run_season 3 league eng-d1 season 2035 clubs 20 titles 0 lead_points 0.4 targets_by_rank 2,4,6,7,5,11,8,13,3,12,16,15,16,14,16,10,9,16,16,16
MANDATE_EDITION seed 21 run_season 3 league eng-d2 season 2035 clubs 20 titles 0 lead_points 0.4 targets_by_rank 5,2,3,14,8,4,13,18,7,10,15,9,17,12,11,20,20,19,16,6
MANDATE_EDITION seed 21 run_season 3 league pt-d1 season 2035 clubs 20 titles 1 lead_points 7.4 targets_by_rank 1,4,11,3,19,5,14,12,10,17,6,20,7,9,13,20,16,8,18,15
```
Statistics computed from mandates.txt (rank = the row's OVR `rank`; 12 rows per rank per league):

(a) per league id — rows, share met, mean(target − OVR rank), mean target at OVR rank 1..20
```
ar-d1-apertura rows 240 met 0.754 mean(target-rank) 0.946 clubs {'20'}
  mean target by rank: [3.25, 4.42, 6.58, 4.67, 7, 9.5, 7.92, 9.5, 10.25, 10.17, 11.08, 11.5, 13.25, 14.75, 15, 17.17, 17.33, 17.58, 18.5, 19.5]
ar-d1-clausura rows 240 met 0.758 mean(target-rank) 0.938 clubs {'20'}
  mean target by rank: [4.08, 4.83, 6.92, 4.67, 8.83, 9.17, 10, 10.67, 11.75, 11, 11.92, 12.42, 13.67, 13.92, 13.58, 16.83, 14.33, 15.17, 17.58, 17.42]
eng-d1 rows 240 met 0.662 mean(target-rank) 0.233 clubs {'20'}
  mean target by rank: [2.33, 5.75, 5.75, 5.92, 6.08, 8.67, 8.67, 8.08, 9.75, 12, 11.33, 12.67, 13, 13.83, 14.42, 14.58, 13.92, 15.92, 16, 16]
eng-d2 rows 240 met 0.808 mean(target-rank) 0.946 clubs {'20'}
  mean target by rank: [2.67, 4.25, 5.42, 8.25, 8.67, 9.83, 10.17, 10.17, 10.92, 11.25, 10.92, 9.42, 12.67, 14.42, 14.33, 15.75, 17.08, 17.17, 18.17, 17.42]
pt-d1 rows 240 met 0.717 mean(target-rank) 0.942 clubs {'20'}
  mean target by rank: [5, 5.58, 7.67, 7.83, 7.42, 6.25, 10, 10.83, 9.08, 10, 11, 13.58, 11.33, 14.25, 13.83, 16.83, 16.83, 16.33, 17.08, 18.08]
```
(b) title demands: editions with 0 / 1 title demand per league (none had more); target-1 mandates
```
ar-d1-apertura {0: 11, 1: 1}
ar-d1-clausura {0: 9, 1: 3}
eng-d1 {0: 8, 1: 4}
eng-d2 {0: 11, 1: 1}
pt-d1 {0: 10, 1: 2}
all {1: 11, 0: 49}
target1 rows 11 met 0.545
```
(c) `lead_points` (min, q1, median, q3, max; quartiles are inclusive-method)
```
all min,q1,med,q3,max [0.0, 0.7, 1.4, 2.9, 8.9] n 60
title 11 [2.9, 4.15, 6.6, 7.45, 8.9]
no title 49 [0.0, 0.6, 1.2, 1.8, 4.3]
```
(d) share met by OVR-rank fifth (1 = strongest) per league
```
ar-d1-apertura ['1:0.708(n=48)', '2:0.646(n=48)', '3:0.688(n=48)', '4:0.771(n=48)', '5:0.958(n=48)']
ar-d1-clausura ['1:0.729(n=48)', '2:0.604(n=48)', '3:0.771(n=48)', '4:0.750(n=48)', '5:0.938(n=48)']
eng-d1 ['1:0.604(n=48)', '2:0.750(n=48)', '3:0.646(n=48)', '4:0.708(n=48)', '5:0.604(n=48)']
eng-d2 ['1:0.750(n=48)', '2:0.875(n=48)', '3:0.833(n=48)', '4:0.729(n=48)', '5:0.854(n=48)']
pt-d1 ['1:0.688(n=48)', '2:0.729(n=48)', '3:0.667(n=48)', '4:0.667(n=48)', '5:0.833(n=48)']
```
(e) per edition: seed run league clubs maxtarget
```
21 1 ar-d1-apertura 20 20
21 1 ar-d1-clausura 20 20
21 1 eng-d1 20 16
21 1 eng-d2 20 20
21 1 pt-d1 20 20
21 2 ar-d1-apertura 20 20
21 2 ar-d1-clausura 20 20
21 2 eng-d1 20 16
21 2 eng-d2 20 20
21 2 pt-d1 20 20
21 3 ar-d1-apertura 20 20
21 3 ar-d1-clausura 20 20
21 3 eng-d1 20 16
21 3 eng-d2 20 20
21 3 pt-d1 20 20
22 1 ar-d1-apertura 20 20
22 1 ar-d1-clausura 20 20
22 1 eng-d1 20 16
22 1 eng-d2 20 20
22 1 pt-d1 20 20
22 2 ar-d1-apertura 20 20
22 2 ar-d1-clausura 20 20
22 2 eng-d1 20 16
22 2 eng-d2 20 20
22 2 pt-d1 20 20
22 3 ar-d1-apertura 20 20
22 3 ar-d1-clausura 20 20
22 3 eng-d1 20 16
22 3 eng-d2 20 20
22 3 pt-d1 20 20
23 1 ar-d1-apertura 20 20
23 1 ar-d1-clausura 20 20
23 1 eng-d1 20 16
23 1 eng-d2 20 20
23 1 pt-d1 20 20
23 2 ar-d1-apertura 20 20
23 2 ar-d1-clausura 20 20
23 2 eng-d1 20 16
23 2 eng-d2 20 20
23 2 pt-d1 20 20
23 3 ar-d1-apertura 20 20
23 3 ar-d1-clausura 20 20
23 3 eng-d1 20 16
23 3 eng-d2 20 20
23 3 pt-d1 20 20
24 1 ar-d1-apertura 20 20
24 1 ar-d1-clausura 20 20
24 1 eng-d1 20 16
24 1 eng-d2 20 20
24 1 pt-d1 20 20
24 2 ar-d1-apertura 20 20
24 2 ar-d1-clausura 20 20
24 2 eng-d1 20 16
24 2 eng-d2 20 20
24 2 pt-d1 20 20
24 3 ar-d1-apertura 20 20
24 3 ar-d1-clausura 20 20
24 3 eng-d1 20 16
24 3 eng-d2 20 20
24 3 pt-d1 20 20
```
Files committed at the repo root: mandates.txt, test-workspace.txt, test-mcp.txt, RESULT.md.
