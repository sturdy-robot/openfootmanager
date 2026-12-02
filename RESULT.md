Cloud run board-pr3-p1: PARTIAL

Setup: worked (apt libs, Rust 1.95.0 pinned, `npm ci` ok). Tree: feat/board-state @ 3057ea651cef885477025b2646560e4282241cad + `git merge --no-edit upstream/develop` = clean merge, HEAD 7f6663a9427a31b4c88faae587d99d1968123c5f. (This result branch is based on 3057ea65, not the merge.)

## Preflight
- a fmt --check: exit 0
- b clippy -D warnings: exit 0
- c clippy --features mcp -D warnings: exit 0
- d cargo test --workspace --no-fail-fast: exit 0; 5700 passed, 0 failed, 72 ignored
- e cargo test --lib --features mcp: exit 0; 999 passed, 0 failed, 1 ignored
- f wire types: wire_types passed in (d); wire types match
- g biome 2.5.5; format:check exit 0 (1157 files)
- h lint: exit 0 (156 infos, no errors)
- i knip: exit 0 (2 config hints only)
- j build: **exit 2** — 10x `error TS2353: ... '"stint_id"' does not exist in type 'ManagerCareerEntry'` in src/dev/pageHarness/fixture.generated.ts (lines 75, 94-102). Cause: hand-written `interface ManagerCareerEntry` in src/store/types.ts:604 lacks `stint_id`; generated src/store/generated/ManagerCareerEntry.ts has `stint_id?: number`. No other errors.
- k npm test: exit 0; 489 files passed, 5304 tests passed, 0 failed
- l vitest src/i18n: exit 0; 13 files, 99 tests passed

## Revert checks (all restored; git status clean of tracked changes)
- R1: FAILED a_day_issues_the_boards_forecasts_for_a_scheduled_league (as expected)
- R2: FAILED the_rollover_closes_the_boards_forecasts_with_the_final_table (as expected)
- R3: FAILED a_user_hire_opens_a_stint_and_the_career_entry_carries_its_id, a_manager_who_returns_to_a_club_gets_a_new_stint_with_a_new_id
- R4: all passed — **UNEXPECTED** (an_ai_appointment_opens_a_stint_and_the_career_entry_carries_its_id did not fail; 7 passed)
- R5: FAILED a_departure_closes_the_stint (as expected)
- R6: all passed (2410 passed, 1 ignored) — the user's sacking close is not covered
- R7: FAILED board_state::tests::a_manager_who_returns_to_a_club_gets_a_new_stint_with_a_new_id (2409 passed, 1 failed)
- R8: FAILED a_save_from_before_the_board_loads_with_the_default_state_and_is_adopted (as expected)
- R9: ANCHOR MISSING (line occurs 2 times in save_manager.rs); skipped
- R10: FAILED an_unreadable_board_state_fails_the_read, a_save_whose_board_state_does_not_read_does_not_load (as expected)
- R11: FAILED the_residual_is_half_of_last_seasons_gap_per_game_over_this_seasons_games (as expected)
- R12: FAILED an_edition_already_under_way_is_forecast_partial (as expected)
- R13: FAILED rollover_keeps_open_and_recent_stints_and_drops_older_ones (as expected)
- R14: FAILED adopting_twice_changes_nothing (as expected)
