Cloud run w1883-2-q2-30dec: DONE

Branch wip/1883-r1 at a7be7444fc07a1c2a917269066d5b068fa157e51. Setup worked (apt exit 0, Rust 1.95.0, empty dist/). Compile fixes: none.

**MISSED:** fault 13 under the crate rule (planning_books.rs is ofm_core; its expected test is in db). db --lib catches it.

**Failing commits:** none. All seven: `cargo check --locked -p ofm_core -p db --all-targets` exit 0, and added tests pass (exit 0):

| Commit | Added tests passed |
|---|---|
| 07925f748 | 2 |
| d2b3e3732 | 2 |
| 91a65ff8c | 2 |
| 4d835cae6 | 4 (two replace removed older tests) |
| fd9ff7076 | 3 |
| 137aa0dd4 | 1 |
| a7be7444f | 1 |

Unchanged tip (all exit 0):
- ofm_core --lib: 3803 passed; 0 failed; 1 ignored (real 3m5.502s)
- db --lib: 784 passed; 0 failed; 1 ignored (real 3m0.881s)
- squad_floor_seasons: 9 passed; 0 failed; 0 ignored (real 1m53.106s)

Faults (each restored with git checkout). Every expected test failed in 1-12.

| # | File:line (under crates/, src omitted) | exit | pass/fail | Failing tests |
|---|---|---|---|---|
| 1 | ofm_core/training.rs:197 | 101 | 3795/8 | the_chosen_clubs_own_manager_picks_the_side_for_its_missed_matches<br>load_repair_warns_the_player_unless_the_club_plays_today<br>a_club_that_already_played_today_keeps_its_academy_keeper<br>a_live_opponent_keeps_its_academy_keeper<br>a_busy_week_gives_the_reserve_recovery_work<br>a_reserve_does_not_train_on_a_match_day<br>a_single_match_spares_the_starters_but_not_the_reserves<br>the_clubs_under_way_live_the_days_between_their_matches |
| 2 | ofm_core/training.rs:195 | 101 | 3802/1 | a_club_that_already_played_today_keeps_its_academy_keeper |
| 3 | ofm_core/end_of_season/world_year.rs:262 | 101 | 3801/2 | simulating_the_league_does_not_make_a_keeper_available_early<br>simulation_does_not_hand_the_academy_deadline_to_another_country |
| 4 | ofm_core/contracts/free_agent.rs:206 | 101 | 3802/1 | a_keeper_signed_to_meet_the_minimum_uses_up_the_waiver |
| 5 | ofm_core/contracts/free_agent.rs:208 | 101 | 3802/1 | a_keeper_who_has_outgrown_the_academy_joins_as_a_senior |
| 6 | ofm_core/ai_contracts.rs:94 | 101 | 3802/1 | the_squad_minimum_comes_before_cover |
| 7 | ofm_core/ai_contracts.rs:95 | 101 | 3802/1 | the_keeper_needed_for_depth_gets_the_rise_in_either_order |
| 8 | ofm_core/ai_contracts.rs:96 | 101 | 3802/1 | the_best_keeper_is_renewed_even_when_listed_last |
| 9 | ofm_core/ai_contracts.rs:97 | 101 | 3801/2 | equal_keepers_are_renewed_by_id<br>the_best_keeper_is_renewed_even_when_listed_last |
| 10 | db/repositories/retired_player_repo.rs:18 | 101 | 781/3 | a_second_save_needs_no_writes_to_an_unchanged_archive<br>a_stale_roster_copy_is_removed_without_archiving_him_again<br>only_the_new_retiree_is_sent_to_the_archive |
| 11 | db/repositories/retired_player_repo.rs:19 | 101 | 780/4 | a_stale_roster_copy_is_removed_without_archiving_him_again<br>loading_a_save_with_a_retiree_on_its_roster_writes_the_move_back<br>only_the_new_retiree_is_sent_to_the_archive<br>the_next_save_moves_the_legacy_retiree_in_the_database |
| 12 | ofm_core/tests/squad_floor_seasons.rs:74 | 101 | 8/1 | opening_free_agents_wait_from_the_first_day |
| 13 | ofm_core/squad_planning/planning_books.rs:42 | 0 | 3803/0 | **MISSED** in ofm_core --lib (exit 0, 3803/0). Extra db --lib run, exit 101, 783/1: loading_on_intake_day_leaves_the_new_keeper_in_the_academy |
