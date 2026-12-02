Cloud run board-after2-1509: DONE

**Setup**: apt libs installed OK; Rust 1.95.0 (pinned) present; no npm steps (per job).
**Sources**: clone of sturdy-robot/openfootmanager, `feat/board-expected-points` @ 70e0da9e47b88020d3bf56c8300492c117fa802b; `git merge --no-edit upstream/develop` merged cleanly (merge commit e23402f7f). Result branch carries that merge commit, then the fix commit, board-after.txt, RESULT.md.

**Preflight**
- a. fmt --check: exit 0.
- b. clippy -D warnings: first run exit 101, one error, only in `measure_board.rs:816` (`unused variable: name`). Fixed (commit "fix(board): drop unused binding in measure_board record_league"); re-run exit 0.
- c. clippy --features mcp: exit 0.
- d. workspace tests --no-fail-fast: exit 0; 111 test binaries, 5585 passed, 0 failed, 73 ignored.
- e. `--lib --features mcp`: exit 0; 966 passed; 0 failed; 1 ignored.

Fix diff:
```
-            let Some((name, decile)) = self.deciles.get(&entry.team_id) else {
+            let Some((_, decile)) = self.deciles.get(&entry.team_id) else {
```

**Revert checks** (all restored; `git status --short` empty after each). FAILED as expected:
- R1: the_board_weighs_the_result_against_expectation_and_the_fans_by_a_fixed_amount, an_ai_managers_board_weighs_the_same_match_by_the_same_rule (2 failed, 5 passed).
- R2: rounding_each_match_does_not_drift_over_a_season (1 failed, 7 passed).
- R3: a_favourite_is_expected_more_than_its_underdog_by_the_same_margin, an_upset_win_gains_more_than_a_favourites_win, a_favourites_loss_costs_more_than_an_underdogs_loss (3 failed, 5 passed).
- R4: matches_before_the_manager_took_charge_do_not_count (1 failed, 7 passed).
- R5: process_day_fires_an_ai_manager_whose_board_has_run_out_of_patience FAILED (1 failed).
- R6: a_falling_division_average_does_not_reweigh_matches_already_judged (1 failed, 7 passed; no others).

**After-run**: BOARD_SEEDS=10, release. Exit 0, wall 1872 s (test itself 1710.06 s), 1 passed. Note: the tool caps foreground calls at 10 min, so it ran as a background job with a 2 h timeout and was waited on. board-after.txt (7688 lines, untrimmed) committed at repo root. No RUN FAILED lines.

Summary lines from board-after.txt:
```
BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
BOARD_USER_SUMMARY decile 1 | runs 30 | sacked [9, 14, 19, 20, 25] | median 63 | on-course-yet-sacked 5 | vs-fit -5.0 | gap +3.56, met 19/64, change -5.7 / -1.8 / +2.4
BOARD_USER_SUMMARY decile 2 | runs 30 | sacked [7, 20, 24, 24, 28] | median 52 | on-course-yet-sacked 4 | vs-fit +2.2 | gap +1.21, met 25/48, change -3.1 / -5.0 / +5.5
BOARD_USER_SUMMARY decile 3 | runs 30 | sacked [7, 15, 15, 17, 22] | median 49 | on-course-yet-sacked 4 | vs-fit +0.4 | gap +2.84, met 28/74, change -2.1 / -1.4 / +3.1
BOARD_USER_SUMMARY decile 4 | runs 30 | sacked [7, 15, 17, 20, 27] | median 67 | on-course-yet-sacked 3 | vs-fit -6.1 | gap +4.54, met 16/69, change -8.3 / -1.4 / +1.2
BOARD_USER_SUMMARY decile 5 | runs 30 | sacked [10, 19, 20, 21, 23] | median 38 | on-course-yet-sacked 4 | vs-fit -3.2 | gap +3.68, met 17/59, change -5.4 / -1.7 / +2.7
BOARD_USER_SUMMARY decile 6 | runs 30 | sacked [13, 17, 19, 21, 26] | median 38 | on-course-yet-sacked 3 | vs-fit -2.9 | gap +3.15, met 19/55, change -5.6 / -1.8 / +4.1
BOARD_USER_SUMMARY decile 7 | runs 30 | sacked [7, 21, 24, 24, 26] | median 39 | on-course-yet-sacked 2 | vs-fit -5.6 | gap +4.18, met 10/49, change -7.6 / -2.9 / +1.8
BOARD_USER_SUMMARY decile 8 | runs 30 | sacked [10, 21, 23, 25, 26] | median 38 | on-course-yet-sacked 2 | vs-fit -1.5 | gap +3.02, met 13/48, change -5.4 / -2.1 / +2.9
BOARD_USER_SUMMARY decile 9 | runs 30 | sacked [10, 16, 18, 21, 23] | median 38 | on-course-yet-sacked 3 | vs-fit -4.3 | gap +4.14, met 13/65, change -6.7 / -1.6 / +2.7
BOARD_USER_SUMMARY decile 10 | runs 30 | sacked [9, 21, 23, 23, 24] | median 38 | on-course-yet-sacked 2 | vs-fit -4.4 | gap +3.57, met 11/51, change -8.6 / -1.2 / +4.1
BOARD_BY_POSITION_MINUS_TARGET bucket | full seasons | sacked in or at the end of it | mean satisfaction at start | mean change from matches / other days / season end / net | mean W-D-L
BOARD_BY_POSITION_MINUS_TARGET 3+ above | 96 | 0 | 54.4 | +16.4 / -2.3 / +12.9 / +27.0 | 21.2-7.7-9.1
BOARD_BY_POSITION_MINUS_TARGET 1-2 above | 47 | 0 | 59.1 | +6.9 / -2.4 / +12.7 / +17.2 | 17.4-9.0-11.7
BOARD_BY_POSITION_MINUS_TARGET on target | 28 | 0 | 63.6 | +0.1 / -0.1 / +12.4 / +12.5 | 15.5-10.2-12.2
BOARD_BY_POSITION_MINUS_TARGET 1-2 below | 76 | 0 | 61.8 | +0.2 / -3.1 / +4.2 / +1.3 | 15.9-8.1-14.0
BOARD_BY_POSITION_MINUS_TARGET 3-5 below | 132 | 1 | 59.0 | -8.8 / -2.7 / +1.4 / -10.2 | 11.2-9.3-17.5
BOARD_BY_POSITION_MINUS_TARGET 6+ below | 203 | 17 | 62.6 | -20.4 / -1.2 / -4.7 / -26.2 | 9.5-9.1-19.4
BOARD_BY_POINTS_VS_FIT bucket | full seasons | sacked in or at the end of it | mean satisfaction at start | mean change from matches / other days / season end / net | mean W-D-L
BOARD_BY_POINTS_VS_FIT under -10 | 201 | 15 | 64.2 | -23.5 / -1.5 / -3.1 / -28.1 | 8.6-9.4-20.0
BOARD_BY_POINTS_VS_FIT -10 to -4 | 97 | 2 | 58.0 | -9.5 / -1.2 / +2.6 / -8.0 | 11.8-8.9-17.3
BOARD_BY_POINTS_VS_FIT -4 to +4 | 103 | 1 | 60.7 | -2.0 / -2.7 / +3.1 / -1.7 | 14.1-9.3-14.5
BOARD_BY_POINTS_VS_FIT +4 to +10 | 61 | 0 | 57.0 | +8.0 / -3.8 / +8.3 / +12.6 | 17.0-8.7-12.3
BOARD_BY_POINTS_VS_FIT over +10 | 120 | 0 | 56.0 | +16.5 / -1.9 / +10.7 / +25.2 | 21.1-7.3-9.6
BOARD_SACKED_MIDSEASON seasons 232 | in or above the target place when sacked 54 | mean league matches played 17.9 | mean position minus target +5.47 | mean vs-fit to date -4.8 | mean change from matches -16.4, other days -17.2
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 300 | 0, 13 | 0.000 | 60.9, 4.4% | +0.5
BOARD_AI_SUMMARY decile 2 | 300 | 0, 15 | 0.000 | 61.7, 7.3% | +1.7
BOARD_AI_SUMMARY decile 3 | 300 | 0, 12 | 0.000 | 62.6, 6.6% | +1.0
BOARD_AI_SUMMARY decile 4 | 300 | 0, 21 | 0.000 | 56.9, 8.4% | +0.5
BOARD_AI_SUMMARY decile 5 | 300 | 0, 13 | 0.000 | 53.5, 13.1% | -0.3
BOARD_AI_SUMMARY decile 6 | 300 | 0, 17 | 0.000 | 54.4, 11.1% | +0.1
BOARD_AI_SUMMARY decile 7 | 300 | 0, 23 | 0.000 | 52.3, 11.5% | -1.1
BOARD_AI_SUMMARY decile 8 | 300 | 0, 21 | 0.000 | 56.8, 8.8% | +0.2
BOARD_AI_SUMMARY decile 9 | 300 | 0, 22 | 0.000 | 52.6, 10.0% | -0.8
BOARD_AI_SUMMARY decile 10 | 300 | 0, 21 | 0.000 | 46.1, 15.4% | -1.7
BOARD_FIT league | club-seasons | ppg on reputation: slope per 100 reputation, residual ppg spread, R² | ppg on squad decile: slope per decile, residual ppg spread, R² | season points spread against the reputation fit | mean points between places 5 apart
BOARD_FIT England First Division | 1000 | +0.197, 0.369, 0.222 | -0.027, 0.411, 0.036 | 13.7 points over 38 games | 13.3
BOARD_FIT England Second Division | 1000 | +0.168, 0.365, 0.161 | -0.024, 0.393, 0.027 | 13.5 points over 38 games | 12.7
BOARD_FIT Portugal League | 1000 | +0.217, 0.326, 0.500 | -0.072, 0.413, 0.198 | 12.1 points over 38 games | 14.8
```
