Cloud run board-after-1509: PARTIAL

Setup: apt libs installed (ok), toolchain 1.95.0 pinned (ok), npm ci ok. Tree: feat/board-expected-points @ 832d56f36af391a7048fdeeb2649ed622c929003 + `git merge --no-edit upstream/develop` = clean merge, HEAD aad5d51e1a3b016621a013c8c7f4db727e64dc39. Result branch is based on that merged HEAD (ancestor of it: the starting commit ae5e94e). No code fixes were made.

Preflight
- a. fmt --check: exit 0
- b. clippy -D warnings: exit 0
- c. clippy --features mcp -D warnings: exit 0
- d. cargo test --workspace: exit 101. With --no-fail-fast: 5573 passed, 1 failed, 71 ignored. The only failure is ofm_core `turn_tests::process_day_fires_ai_manager_after_heavy_losing_run` (tests/turn_tests.rs:182 `assert!(rival_team.manager_id.is_none())`; turn_tests = 132 passed, 1 failed). It is not in board_judgement.rs or post_match_reactions.rs, so not fixed. Not checked whether it also fails on upstream/develop. Other crates: db lib 472 ok, domain 114, engine 114, ofm_core lib 2346 ok, end_of_season 146, determinism 8, squad_floor_seasons 8, ofm_cli 32+5, mcp_results 26, mcp_e2e 27.
- e. cargo test --lib --features mcp: exit 0, 966 passed, 0 failed, 1 ignored
- f. npm run build 0; lint 0 (156 infos); format:check 0; knip 0 (2 config hints); npm test 0 (481 files, 5171 tests passed); vitest src/i18n 0 (13 files, 99 tests passed)

Revert checks (all restored, tree clean) — all failed as expected
- R1: the_board_weighs_the_result_against_expectation_and_the_fans_by_a_fixed_amount, an_ai_managers_board_weighs_the_same_match_by_the_same_rule (2 failed, 5 passed)
- R2: rounding_each_match_does_not_drift_over_a_season (1 failed, 6 passed)
- R3: a_favourite_is_expected_more_than_its_underdog_by_the_same_margin, a_favourites_loss_costs_more_than_an_underdogs_loss, an_upset_win_gains_more_than_a_favourites_win (3 failed, 4 passed)
- R4: matches_before_the_manager_took_charge_do_not_count (1 failed, 6 passed)

After-run: BOARD_SEEDS=10 measure_board: exit 0, wall 1770s (test 1769.86s), 1 passed. The first attempt hit the 30-minute background cap and was killed; rerun with a longer limit. board-after.txt committed untrimmed. No "RUN FAILED" lines.

```
BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
BOARD_USER_SUMMARY decile 1 | runs 30 | sacked [9, 14, 19, 22, 25] | median 64 | on-course-yet-sacked 5 | vs-fit -5.2 | gap +3.82, met 17/62, change -6.4 / -1.5 / +1.6
BOARD_USER_SUMMARY decile 2 | runs 30 | sacked [7, 21, 24, 24, 27] | median 49 | on-course-yet-sacked 4 | vs-fit +2.9 | gap +0.88, met 25/48, change -2.6 / -4.5 / +5.1
BOARD_USER_SUMMARY decile 3 | runs 30 | sacked [7, 15, 15, 18, 21] | median 39 | on-course-yet-sacked 4 | vs-fit -1.5 | gap +3.69, met 26/77, change -5.2 / -1.4 / +2.0
BOARD_USER_SUMMARY decile 4 | runs 30 | sacked [7, 15, 17, 22, 28] | median 76 | on-course-yet-sacked 3 | vs-fit -4.7 | gap +3.95, met 15/63, change -6.3 / -1.4 / +1.3
BOARD_USER_SUMMARY decile 5 | runs 30 | sacked [10, 19, 21, 23, 25] | median 38 | on-course-yet-sacked 3 | vs-fit -2.8 | gap +3.85, met 14/54, change -5.1 / -2.5 / +1.8
BOARD_USER_SUMMARY decile 6 | runs 30 | sacked [12, 18, 19, 21, 26] | median 42 | on-course-yet-sacked 3 | vs-fit -2.3 | gap +3.16, met 18/56, change -4.9 / -1.8 / +3.8
BOARD_USER_SUMMARY decile 7 | runs 30 | sacked [7, 21, 25, 26, 27] | median 38 | on-course-yet-sacked 2 | vs-fit -6.6 | gap +4.09, met 8/44, change -9.3 / -3.2 / +1.7
BOARD_USER_SUMMARY decile 8 | runs 30 | sacked [10, 21, 23, 26, 26] | median 38 | on-course-yet-sacked 2 | vs-fit -2.0 | gap +3.44, met 13/48, change -6.1 / -1.8 / +3.2
BOARD_USER_SUMMARY decile 9 | runs 30 | sacked [10, 16, 17, 21, 24] | median 41 | on-course-yet-sacked 3 | vs-fit -3.8 | gap +3.91, met 16/65, change -6.2 / -1.9 / +3.3
BOARD_USER_SUMMARY decile 10 | runs 30 | sacked [9, 21, 23, 23, 24] | median 38 | on-course-yet-sacked 2 | vs-fit -4.1 | gap +3.63, met 11/51, change -8.3 / -1.2 / +3.8
BOARD_BY_POSITION_MINUS_TARGET bucket | full seasons | sacked in or at the end of it | mean satisfaction at start | mean change from matches / other days / season end / net | mean W-D-L
BOARD_BY_POSITION_MINUS_TARGET 3+ above | 93 | 0 | 55.4 | +16.7 / -2.8 / +12.8 / +26.8 | 21.5-7.6-8.8
BOARD_BY_POSITION_MINUS_TARGET 1-2 above | 47 | 0 | 63.1 | +8.1 / -2.1 / +11.9 / +17.8 | 17.8-8.9-11.3
BOARD_BY_POSITION_MINUS_TARGET on target | 23 | 0 | 64.1 | +3.8 / -1.0 / +12.4 / +15.2 | 16.4-9.3-12.3
BOARD_BY_POSITION_MINUS_TARGET 1-2 below | 74 | 0 | 60.8 | -0.3 / -2.6 / +4.1 / +1.2 | 15.6-8.1-14.4
BOARD_BY_POSITION_MINUS_TARGET 3-5 below | 126 | 2 | 58.6 | -9.6 / -1.7 / +1.0 / -10.3 | 11.1-9.1-17.8
BOARD_BY_POSITION_MINUS_TARGET 6+ below | 205 | 17 | 63.6 | -20.4 / -1.8 / -4.6 / -26.8 | 9.6-9.2-19.2
BOARD_BY_POINTS_VS_FIT bucket | full seasons | sacked in or at the end of it | mean satisfaction at start | mean change from matches / other days / season end / net | mean W-D-L
BOARD_BY_POINTS_VS_FIT under -10 | 196 | 15 | 63.9 | -24.0 / -1.3 / -3.2 / -28.5 | 8.5-9.5-20.0
BOARD_BY_POINTS_VS_FIT -10 to -4 | 98 | 3 | 60.4 | -9.4 / -2.6 / +1.3 / -10.7 | 12.2-8.4-17.4
BOARD_BY_POINTS_VS_FIT -4 to +4 | 97 | 1 | 62.8 | -2.1 / -2.4 / +2.4 / -2.1 | 14.2-9.2-14.6
BOARD_BY_POINTS_VS_FIT +4 to +10 | 60 | 0 | 55.3 | +7.7 / -2.4 / +8.5 / +13.8 | 16.7-9.0-12.3
BOARD_BY_POINTS_VS_FIT over +10 | 117 | 0 | 56.9 | +17.0 / -2.3 / +10.9 / +25.5 | 21.4-7.3-9.3
BOARD_SACKED_MIDSEASON seasons 234 | in or above the target place when sacked 54 | mean league matches played 17.7 | mean position minus target +5.22 | mean vs-fit to date -4.8 | mean change from matches -16.2, other days -17.1
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 300 | 12, 0 | 0.040 | 57.9, 6.6% | -0.1
BOARD_AI_SUMMARY decile 2 | 300 | 12, 0 | 0.040 | 61.0, 4.4% | +1.2
BOARD_AI_SUMMARY decile 3 | 300 | 8, 0 | 0.027 | 65.4, 4.8% | +2.8
BOARD_AI_SUMMARY decile 4 | 300 | 16, 0 | 0.053 | 55.3, 10.3% | +0.7
BOARD_AI_SUMMARY decile 5 | 300 | 17, 0 | 0.057 | 53.8, 10.0% | -0.1
BOARD_AI_SUMMARY decile 6 | 300 | 21, 0 | 0.070 | 55.8, 8.7% | -0.7
BOARD_AI_SUMMARY decile 7 | 300 | 19, 0 | 0.063 | 51.3, 13.2% | -0.7
BOARD_AI_SUMMARY decile 8 | 300 | 17, 1 | 0.057 | 55.1, 8.1% | +0.1
BOARD_AI_SUMMARY decile 9 | 300 | 21, 0 | 0.070 | 50.8, 10.7% | -1.7
BOARD_AI_SUMMARY decile 10 | 300 | 23, 0 | 0.077 | 49.2, 12.4% | -1.5
BOARD_FIT league | club-seasons | ppg on reputation: slope per 100 reputation, residual ppg spread, R² | ppg on squad decile: slope per decile, residual ppg spread, R² | season points spread against the reputation fit | mean points between places 5 apart
BOARD_FIT England First Division | 1000 | +0.089, 0.396, 0.056 | -0.028, 0.400, 0.040 | 13.8 points over 38 games | 13.2
BOARD_FIT England Second Division | 1000 | +0.086, 0.367, 0.058 | -0.024, 0.372, 0.032 | 12.8 points over 38 games | 12.2
BOARD_FIT Portugal League | 1000 | +0.214, 0.332, 0.486 | -0.071, 0.416, 0.193 | 12.3 points over 38 games | 14.9
```
