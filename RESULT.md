Cloud run w1652-gates-r1-30dec: DONE

Head 92813ddc9; develop 3fa5d4cfb. Setup worked (rustc 1.95.0; CARGO_PROFILE_DEV_DEBUG=0, CARGO_INCREMENTAL=0).

1. `cargo fmt --all --check`: 0. clippy `-D warnings`: 0 (3m43.689s). `--features mcp`: 0 (41.604s).

2. Workspace tests: exit 101, **6695 passed, 7 failed, 85 ignored** (9m31.761s). `--lib --features mcp`: exit 0, 1308 passed, 0 failed, 1 ignored.
All 7 are in ofm_core `end_of_season_tests`, each with the full message
`panicked at crates/ofm_core/tests/end_of_season_tests/retirement.rs:25:5: assertion failed: ofm_core::end_of_season::is_regenerated_at_rollover(league)`:
- league_awards::a_retired_loanees_award_names_the_club_he_played_for (passes on develop)
- league_awards::retirement:: (new, absent on develop):
  a_contract_can_expire_between_the_two_season_ends; a_new_arrival_does_not_retire_for_a_season_that_ended_before_he_joined; a_transfer_out_of_an_unfinished_league_follows_the_new_club; a_veteran_finishes_his_own_league_before_retiring; a_youngster_develops_once_across_two_rollovers; the_first_half_of_a_split_season_does_not_retire_anyone

On develop the loanee test passes as written there; with the branch's test files these 7 fail at different lines (29:46, 125:5, 172:67, league_awards.rs:258:66).

Diagnosis (scratch, restored): bra-1's 2026-08-15 fixture becomes 2026-09-21, still Scheduled, during `final_day`'s `process_day`. The rollover had added a UUID competition with 72 fixtures (2026-06-01 to 06-21), skipped when the test jumps to 08-15. Adding this to `final_day` gave 195 passed, 0 failed:
`game.competitions.retain(|c| ["eng-1","eng-2","bra-1","opening"].contains(&c.id.as_str()));`
Inference, unverified: that is the World Cup, and the clock jump is the cause.

3. `npm ci`, `fixture:pages`, `OFM_UPDATE_TS_TYPES=1 ... wire_types`: exit 0, 9 passed; tracked `src/store/generated` unchanged (`git status` empty).

4. New tests on develop:
- retirement.rs (with branch league_awards.rs, for helpers): 13/13 FAIL; changed loanee test fails too (182 passed, 13 failed)
- a_saved_season_distinguishes_a_transfer_...: FAILS (3 others pass)
- a_reload_keeps_the_day_the_player_developed: no compile (E0609 player_development)
- a_save_without_individual_dates_...: no compile (E0609); without that assert, PASSES
- the_retirement_chance_counts_the_whole_retained_league: no compile (E0061); adapted to 3 args, FAILS (32 vs 14)
- a_free_agent_develops_in_each_of_two_seasons_without_a_league: PASSES on develop
