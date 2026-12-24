Cloud run engine-806-1-23dec: DONE

Tested d4680c942 (this branch's base). Setup worked (apt 0, Rust 1.95.0, npm ci 0). **No compile, lint or format fixes needed: no fix commit, no diff.** Two tests fail; neither is a proven product bug.

**1. Tests** (passed/failed/ignored)
- ofm_core: exit 101, 3923/1/10
- db: 0, 608/0/2
- season-harness: 101, 167/1/42
- openfootmanager --lib: 0, 967/0/1

Failures, verbatim:
- `transfers::tests::a_club_the_player_does_not_follow_shops_the_market_too`: `panicked at crates/ofm_core/src/transfers/tests.rs:151:9: team3 did not bid`. **Test wrong:** `MAX_NEW_INCOMING_OFFERS_PER_USER_PLAYER_PER_DAY` is 1, so team2 takes the only slot.
- `a_manager_the_board_would_sack_is_reported_when_nothing_holds_them_on`: `panicked at crates/season-harness/tests/gate.rs:200:10: a sacked manager must stop the run, not be run through: RunSummary { days: 291, live_days: 0 }`. **Test wrong:** it leans on seed 1's season as it went before unfollowed fixtures were played: it passes under revert a and fails under b-h. Revert a leaves those fixtures unplayed rather than scoreline-settled, so this is a pointer, not proof. Develop sacks on seeds 1 (day 103) and 6, not 2-5.

Proposed edits (not committed) are at the end; both pass.

**2. Revert checks** (ofm_core, db, harness, lib; baseline failures don't count; d and f are always-true early returns)

| mutant | result: caught by |
|---|---|
| a | CAUGHT: `a_new_season_reuses_no_fixture_id_from_the_last`; `unfollowed::an_unfollowed_match_is_played_on_an_ordinary_day`, `..._on_the_day_of_the_users_own`, `..._makes_no_news`; `unwatched::a_club_in_an_unfollowed_competition_does_not_train_on_its_matchday`; db `a_reload_before_an_unfollowed_matchday_does_not_change_its_results`, `a_rolled_over_career_reloads_with_the_same_calendar`, `the_live_game_leaves_no_fixtures_scheduled_in_the_past`, `careers_on_other_seeds_have_no_calendar_repairs`; harness `a_season_played_through_the_live_path_holds_every_invariant`, `a_generated_world_holds_every_invariant_across_consecutive_seasons`, `a_package_world_holds_every_invariant_across_two_seasons` |
| b | CAUGHT: `unfollowed::an_unfollowed_match_makes_no_news` |
| c | CAUGHT: same test |
| d | CAUGHT: 12 `turn::news::tests`; `generate_matchday_news_creates_roundup_and_standings`, `process_day_full_integration`, `process_day_generates_news`, `unfollowed::a_followed_match_makes_the_news` |
| e | **SURVIVES as committed**: only the already-failing transfer test (message becomes `team2 did not bid`). With the proposed edit: caught |
| f | CAUGHT: `a_forecast_from_an_older_model_is_scored_again_with_this_one`, `a_forecast_is_scored_again_when_its_league_starts_being_played_by_the_engine`, `a_forecast_with_its_settlement_recorded_is_scored_again_after_a_refit`, `a_rescore_keeps_the_settlement_each_earlier_match_was_played_under`, `an_old_saves_scoreline_forecasts_change_once_and_its_mandates_do_not` |
| g | CAUGHT: `a_rescore_keeps_the_settlement_each_earlier_match_was_played_under` |
| h | CAUGHT: `a_played_club_fixture_without_a_report_is_noticed`, `an_unfollowed_competition_needs_its_reports_too` |

**3. Whole run** (test branch merged, release, shipped seed 1, daily trail)
**IDENTICAL**: Followed and Everything trails match (293 looks, 9399 captures each). Left out (followed/everything): news 119821/1777492, both id lists 293/293.

| | wall | median day | slowest day | news at end |
|---|---|---|---|---|
| branch followed | 45.58s, 47.13s | 120.72ms, 124.19ms | 405.92ms, 427.33ms | 828 |
| develop followed | 30.72s, 30.86s | 95.69ms, 96.34ms | 185.81ms, 193.09ms | 752 |

Branch fixtures (before = before career's first day):

| competition | before: report/none | after: report/none |
|---|---|---|
| ar-cup | 0/0 | 15/0 |
| ar-d1-apertura | 0/220 | 160/0 |
| ar-d1-clausura | 0/0 | 380/0 |
| be-cup | 0/0 | 19/0 |
| be-d1 | 0/0 | 420/0 |
| br-cup | 0/0 | 33/0 |
| br-d1 | 0/220 | 160/0 |
| br-d2 | 0/150 | 230/0 |
| br-state-north-central-west | 0/0 | 15/0 |
| br-state-northeast | 0/0 | 17/0 |
| br-state-south | 0/0 | 9/0 |
| br-state-southeast | 0/0 | 31/0 |
| continental-champions-cup | 0/0 | 3/0 |
| de-cup | 0/0 | 39/0 |
| de-d1 | 0/0 | 420/0 |
| de-d2 | 0/0 | 420/0 |
| eng-cup | 0/0 | 39/0 |
| eng-d1 | 0/0 | 420/0 |
| eng-d2 | 0/0 | 420/0 |
| es-cup | 0/0 | 39/0 |
| es-d1 | 0/0 | 420/0 |
| es-d2 | 0/0 | 420/0 |
| fr-cup | 0/0 | 39/0 |
| fr-d1 | 0/0 | 420/0 |
| fr-d2 | 0/0 | 420/0 |
| hr-cup | 0/0 | 19/0 |
| hr-d1 | 0/0 | 420/0 |
| ie-cup | 0/0 | 19/0 |
| ie-d1 | 0/0 | 420/0 |
| it-cup | 0/0 | 39/0 |
| it-d1 | 0/0 | 420/0 |
| it-d2 | 0/0 | 420/0 |
| nir-cup | 0/0 | 19/0 |
| nir-d1 | 0/0 | 420/0 |
| nl-cup | 0/0 | 19/0 |
| nl-d1 | 0/0 | 420/0 |
| pt-cup | 0/0 | 19/0 |
| pt-d1 | 0/0 | 420/0 |
| sco-cup | 0/0 | 19/0 |
| sco-d1 | 0/0 | 420/0 |
| se-cup | 0/0 | 19/0 |
| se-d1 | 0/0 | 420/0 |
| wal-cup | 0/0 | 19/0 |
| wal-d1 | 0/0 | 420/0 |
| **total** | **0/590** | **9399/0** |

Develop total: before 0/590, after 462/8937.

**4. Preflight**
- exit 0: fmt --check; clippy both ways; `test --lib --features mcp` (1212/0/1); npm ci, fixture:pages, lint, format:check, knip, build, tsc; npm test (528 files, 5759 tests); vitest src/i18n (14 files, 101 tests)
- `cargo test --workspace --no-fail-fast`: **101**, 6332/2/80 (the two above)

**Proposed edits**
```diff
--- a/src-tauri/crates/ofm_core/src/transfers/tests.rs
+++ b/src-tauri/crates/ofm_core/src/transfers/tests.rs
@@ a_club_the_player_does_not_follow_shops_the_market_too
     game.active_competition_ids = vec!["followed-league".to_string()];
 
+    evaluate_transfer_market(&mut game);
+    // One new bid per player per day: the second club gets its turn the next day.
+    game.clock.current_date += chrono::Duration::days(1);
     evaluate_transfer_market(&mut game);
--- a/src-tauri/crates/season-harness/tests/gate.rs
+++ b/src-tauri/crates/season-harness/tests/gate.rs
@@ a_manager_the_board_would_sack_is_reported_when_nothing_holds_them_on
-    let mut game = about_to_be_sacked(1);
+    let mut game = about_to_be_sacked(8);
```
The seed change stays seed-dependent (on this branch seeds 8, 9, 12 sack; 1-7, 10, 11 don't).
