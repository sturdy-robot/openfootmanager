Cloud run board-9c-final2-14dec: DONE

**Setup:** worked. apt libs installed (exit 0); Rust 1.95.0 from rust-toolchain.toml (clippy, rustfmt). No Node needed.

**Tree:** origin/feat/board-season-review = `0bca691026601019282fe27f70fec5369c09ef3f` (matches expected). develop not merged. Session started on ae5e94e7c56fd180c0873c07b9d51d42fc54c577 (result branch is based on it).
`git diff --stat 800340848d2f2c2486e8e7680490b06aac069958 HEAD`:
    src-tauri/crates/ofm_core/src/firing.rs            |  9 ++++++-
    .../season-harness/tests/measure_season_review.rs  | 31 +++++++++++++++-------
    2 files changed, 29 insertions(+), 11 deletions(-)

## Gates (from src-tauri/)
| gate | command | exit | counts |
|---|---|---|---|
| fmt | cargo fmt --all -- --check | 0 | clean |
| clippy | cargo clippy --locked --workspace --all-targets -- -D warnings | 0 | no errors (only ts-rs "failed to parse serde attribute" build warnings) |
| clippy mcp | same + --features mcp | 0 | no errors |
| test workspace | cargo test --workspace --no-fail-fast | 0 | 119 test runs: 6165 passed, 0 failed, 79 ignored |
| test mcp | cargo test --lib --features mcp --no-fail-fast | 0 | 1124 passed, 0 failed, 1 ignored |
| firing | cargo test -p ofm_core --lib firing | 0 | 23 passed, 0 failed |
| board_judgement | cargo test -p ofm_core --lib board_judgement | 0 | 33 passed, 0 failed |

**Failures:** none. Clippy/compile errors: none.

**firing (23, all ok):** a_pre_history_save_sacked_in_its_first_season_is_unemployed, a_manager_off_course_for_the_mandate_is_sacked, a_manager_who_recovers_is_warned_afresh_when_he_slips_again, a_manager_on_course_for_the_mandate_is_not_sacked, a_spell_under_way_before_the_count_is_past_its_grace, a_warning_stands_until_the_board_is_satisfied_again, ai_manager_firing_generates_news_without_firing_user_manager, an_ai_manager_has_the_same_grace_as_the_user, an_ai_managers_warning_lapses_when_his_board_recovers, final_warning_sent_at_final_warning_threshold, fired_at_fire_threshold_with_prior_warning, no_action_when_manager_has_no_team, no_action_when_satisfaction_above_warning_threshold, career_history_closed_on_firing, not_fired_at_fire_threshold_without_prior_warning, team_manager_id_cleared_on_firing, the_user_is_not_sacked_in_a_stints_first_ten_league_matches, the_user_is_sacked_once_ten_league_matches_are_judged, the_users_sacking_closes_his_board_stint, warning_deduplication, warning_message_ids_are_unique_per_club_and_date, warning_sent_at_warning_threshold, warning_stage_does_not_carry_across_clubs (all prefixed `firing::tests::`).

**board_judgement (33, all ok):**
- course::tests: a_stint_is_on_course_down_to_its_expected_points_less_the_tolerance_pro_rata, a_hard_opening_run_is_measured_on_its_expected_points, a_stint_with_no_match_judged_is_on_course
- drift::tests: boards_the_same_distance_either_side_of_the_middle_end_the_same_distance_from_it, every_board_moves_the_same_share_of_the_way_back_to_the_middle, a_manager_out_of_work_has_no_board_to_drift
- matches::tests: a_club_that_cannot_field_eleven_leaves_its_match_unjudged, a_club_with_no_manager_in_post_is_judged_for_nobody, a_fixture_from_before_a_stint_began_is_not_judged_for_it, a_judged_league_match_counts_for_both_stints_even_when_it_moves_no_board, a_manager_appointed_on_match_day_answers_for_that_match, a_result_from_before_the_manager_took_charge_is_judged_for_nobody, a_result_with_no_expectation_counts_for_no_stint, a_result_with_no_expectation_moves_no_board, a_settled_fixture_is_settled_once, both_boards_weigh_the_same_match_by_the_same_rule, satisfaction_stops_at_zero_and_one_hundred, the_steps_of_a_season_add_up_to_its_rounded_total, the_stronger_side_is_expected_more_and_each_side_names_its_managers_stint
- review::tests: a_mandate_carries_its_matches_over_a_double_round_robin, a_manager_appointed_after_the_last_match_is_not_reviewed, a_met_mandate_lifts_the_user_and_the_ai_board_to_satisfied, a_miss_costs_in_proportion_to_the_points_short, a_met_mandate_adds_fifteen_to_a_satisfied_board, a_contract_is_reviewed_on_the_stints_own_matches, a_miss_costs_no_more_than_fifteen, a_phase_moves_the_board_by_its_share_of_the_season, a_points_only_contract_has_no_near_miss, a_relegated_club_did_not_nearly_meet_its_mandate, an_edition_is_reviewed_once, an_edition_still_being_played_is_not_reviewed, the_place_or_the_points_meets_the_mandate, second_against_a_title_target_is_a_near_miss

## Revert check G1
Anchor count in firing.rs: 1 (clean tree before and after). `cargo test -p ofm_core --lib firing`: exit 101, 22 passed, 1 failed.
Failed: `firing::tests::a_manager_on_course_for_the_mandate_is_not_sacked` — panicked at crates/ofm_core/src/firing.rs:589:9: `assertion failed: !check_manager_firing(&mut game)`. Caught as expected; only that test failed. Tree restored.

## Measurement (release, REVIEW_SEEDS=21-24, each on clean tree)
Anchor counts for BEFORE: turn/mod.rs 1, board_objectives.rs 1, firing.rs 1. Tree restored afterwards.
Wall times include the release compile of the cold/changed build (not run-only).
| run | exit | wall | REVIEW lines | SACKING lines | met true | on_pace true | on_course true |
|---|---|---|---|---|---|---|---|
| AFTER | 0 | 247s | 1200 | 35 | 0 | 9 | 3 |
| BEFORE | 0 | 227s | 0 | 28 | 0 | 6 | 5 |

(Counts are of lines containing "REVIEW " / "SACKING"; REVIEW_SUMMARY lines excluded.)

AFTER REVIEW_SUMMARY lines:
    REVIEW_SUMMARY decile - reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 4 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
    REVIEW_SUMMARY decile 1 reviews 120 met 80 near_miss 0 missed 40 mean_change 6.95 sackings 2 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
    REVIEW_SUMMARY decile 2 reviews 120 met 92 near_miss 2 missed 26 mean_change 8.68 sackings 3 sacked_after_meeting 0 sacked_on_pace 1 sacked_on_course 0
    REVIEW_SUMMARY decile 3 reviews 120 met 89 near_miss 1 missed 30 mean_change 8.77 sackings 2 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
    REVIEW_SUMMARY decile 4 reviews 120 met 86 near_miss 2 missed 32 mean_change 7.90 sackings 3 sacked_after_meeting 0 sacked_on_pace 1 sacked_on_course 0
    REVIEW_SUMMARY decile 5 reviews 120 met 88 near_miss 5 missed 27 mean_change 8.51 sackings 4 sacked_after_meeting 0 sacked_on_pace 1 sacked_on_course 1
    REVIEW_SUMMARY decile 6 reviews 120 met 83 near_miss 7 missed 30 mean_change 7.61 sackings 4 sacked_after_meeting 0 sacked_on_pace 1 sacked_on_course 1
    REVIEW_SUMMARY decile 7 reviews 120 met 89 near_miss 2 missed 29 mean_change 8.53 sackings 3 sacked_after_meeting 0 sacked_on_pace 1 sacked_on_course 0
    REVIEW_SUMMARY decile 8 reviews 120 met 91 near_miss 5 missed 24 mean_change 8.49 sackings 3 sacked_after_meeting 0 sacked_on_pace 1 sacked_on_course 0
    REVIEW_SUMMARY decile 9 reviews 120 met 96 near_miss 5 missed 19 mean_change 9.77 sackings 4 sacked_after_meeting 0 sacked_on_pace 1 sacked_on_course 1
    REVIEW_SUMMARY decile 10 reviews 120 met 100 near_miss 2 missed 18 mean_change 10.46 sackings 3 sacked_after_meeting 0 sacked_on_pace 2 sacked_on_course 0

BEFORE REVIEW_SUMMARY lines:
    REVIEW_SUMMARY decile - reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 6 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 2
    REVIEW_SUMMARY decile 2 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 3 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
    REVIEW_SUMMARY decile 3 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 1 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 1
    REVIEW_SUMMARY decile 4 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 3 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
    REVIEW_SUMMARY decile 5 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 2 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
    REVIEW_SUMMARY decile 6 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 3 sacked_after_meeting 0 sacked_on_pace 1 sacked_on_course 0
    REVIEW_SUMMARY decile 7 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 1 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
    REVIEW_SUMMARY decile 8 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 5 sacked_after_meeting 0 sacked_on_pace 2 sacked_on_course 1
    REVIEW_SUMMARY decile 9 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 4 sacked_after_meeting 0 sacked_on_pace 3 sacked_on_course 1

AFTER SACKING lines with on_course true:
    SACKING seed 22 run_season 2 club 39ade40c-db1c-4460-be69-287e92898cd8 on 2035-04-10 decile 5 met - on_pace true on_course true
    SACKING seed 23 run_season 2 club f4954aaa-8992-46b4-9b5d-94167e85fa3e on 2034-10-29 decile 9 met - on_pace true on_course true
    SACKING seed 24 run_season 2 club 88c8834b-3c44-4ed2-828c-6cab51aec1b6 on 2035-01-09 decile 6 met - on_pace true on_course true

Raw output committed: review-after.txt, review-before.txt, test-workspace.txt, test-mcp.txt.
