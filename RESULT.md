Cloud run w1652-mutants-r1-30dec: DONE

Tested `wip/1652-r1` at 92813ddc9ad15a9cef6371e43685c55c5c95859d. Result: 7 CAUGHT, 5 MISSED, 0 BAD EDIT, 0 DOES NOT COMPILE.

**The unmodified branch is red: 7 tests fail** (it compiles; nothing edited to fix it).

## Setup: worked
apt-get update/install: exit 0. rustc 1.95.0. No npm commands needed.

## Baseline
`cargo test -p ofm_core -p db -p season-harness --no-fail-fast`
- First run, repo profile: stopped by my 30-minute background limit inside season-harness `gate.rs` (incomplete).
- All runs counted here add `CARGO_PROFILE_TEST_OPT_LEVEL=2`, `DEBUG=0`, debug assertions and overflow checks on.
- exit=101, secs=715; 87 `test result` lines, passed=4956, failed=7, ignored=56.

Failing, all in ofm_core `end_of_season_tests`, all at `retirement.rs:25` (`is_regenerated_at_rollover(league)`):
- `league_awards::a_retired_loanees_award_names_the_club_he_played_for`
- `league_awards::retirement::` + `a_contract_can_expire_between_the_two_season_ends`, `a_new_arrival_does_not_retire_for_a_season_that_ended_before_he_joined`, `a_transfer_out_of_an_unfinished_league_follows_the_new_club`, `a_veteran_finishes_his_own_league_before_retiring`, `a_youngster_develops_once_across_two_rollovers`, `the_first_half_of_a_split_season_does_not_retire_anyone`

A temporary print (since removed) in `a_veteran_finishes...` showed why: fixture `to-come` is `2026-09-21`, Scheduled, not played on 2026-08-15. These 7 cannot detect any fault, so MISSED may be due to them.

## Faults (each alone, same command; CAUGHT = failures beyond the 7)
`eos` = end_of_season_tests, names under `league_awards::`; `r::` = `retirement::`. All exit 101.

| # | File: fault | Verdict | New failing tests | passed/failed | secs |
|---|---|---|---|---|---|
|1|turn/mod.rs: `today` → `""`|CAUGHT|eos r::an_earlier_league_finishes_on_the_live_day_path, r::an_off_calendar_retirement_replenishes_the_squad_before_tomorrow|4954/9|311.1|
|2|calendar.rs: `finished: !`|CAUGHT|eos a_retiree_is_kept_only_until_his_league_is_recorded, r::a_transfer_into_an_overlapping_season_cannot_double_development, r::an_earlier_league_finishes_on_the_live_day_path, r::an_off_calendar_retirement_replenishes_the_squad_before_tomorrow; db a_saved_season_distinguishes_a_transfer_from_a_player_still_due_to_age|4951/12|325.6|
|3|aging.rs: `contract_club_id()`|MISSED||4956/7|331.7|
|4|calendar.rs: `day < start`|CAUGHT|eos r::a_transfer_between_halves_does_not_age_again_at_the_closing_table, r::a_transfer_into_an_overlapping_season_cannot_double_development, r::an_old_save_does_not_age_an_unfinished_season_twice, r::an_unemployed_managers_old_save_remembers_the_last_league_end; ofm_core the_worlds_population_stays_stable_over_twelve_seasons; db a_saved_season_distinguishes_a_transfer_from_a_player_still_due_to_age|4950/13|332.2|
|5|calendar.rs: `arrival < end`|MISSED||4956/7|323.6|
|6|calendar.rs: `number + 1`|CAUGHT|eos r::a_transfer_between_halves_does_not_age_again_at_the_closing_table|4955/8|316.8|
|7|aging.rs: `Closing::Rollover`|MISSED||4956/7|367.6|
|8|aging.rs: `len() < first_retiree`|MISSED||4956/7|332.2|
|9|aging.rs: `division_stats("")`|CAUGHT|ofm_core aging::tests::the_retirement_chance_counts_the_whole_retained_league|4955/8|309.0|
|10|scouted_report.rs: `get("missing")`|MISSED||4956/7|354.2|
|11|game_persistence.rs: `filter(false)`|CAUGHT|db a_career_after_the_rollover_loads_back_unchanged, a_saved_season_distinguishes_a_transfer_from_a_player_still_due_to_age|4954/9|360.5|
|12|season-harness calendar.rs: `None`|CAUGHT|season-harness a_reload_keeps_the_day_the_player_developed|4955/8|276.9|

Every old text matched exactly once. Each file was restored after its run; the tree ended clean.
