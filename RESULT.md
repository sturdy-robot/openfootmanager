Cloud run board-pr5-after2: DONE

- Setup: apt libs installed (exit 0); Rust 1.95.0 via rust-toolchain.toml; no npm used (Rust-only harness).
- Fetched origin/measure/club-ovr = 91e55eb16be481f815435f78701a94a2311e225e, origin/feat/board-state = 6655ceb6b021ee1a92522e422eb9e1f8eb0f0c93, origin/feat/board-finance-grace = ae287f88626bce183b02b4ed4b60bf31bbd6a196 (all as expected).
- BEFORE: merged upstream/develop (clean), then board-state: conflict only in ofm_core/src/lib.rs module list (`mod board_judgement;` vs `pub(crate) mod board_expectations;`); kept both lines. HEAD 43b8dd9bc01d8ccde62530ad625c96077ea56a69.
- AFTER: merged board-finance-grace: only conflict ai_hiring.rs, resolved `--ours`. AI-manager charge edit applied (anchor count 1). HEAD fe5fd7048be99097802b237646fc236f1297176f. Merge stat: board.rs, end_of_season/mod.rs, board_pressure.rs (+260), gate.rs, finances/mod.rs, end_of_season_tests.rs, finances_tests.rs; 7 files, 670 insertions, 71 deletions.
- Runs (BOARD_SEEDS=4, release, one at a time; each: 1 passed, 0 failed):
  - before-on: exit 0, wall 1154s
  - after-on: exit 0, wall 1300s
  - before-off: exit 0, wall 1487s (both penalty constants anchors count 1, set to 0; reverted)
  - after-off: exit 0, wall 1542s (WARNING_CHARGE/CRITICAL_CHARGE anchors count 1, set to 0; reverted)
- Comparison (sorted BOARD_ lines; lines: before-on 41062, after-on 41439, before-off 41201, after-off 41201):
  - before-on vs after-on: DIFFERENT (46341 lines)  [diff < and > lines]
  - before-off vs after-off: IDENTICAL (0 lines)
- RUN FAILED lines: none in any run.

## Summary lines by run
```
## before-on
BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
BOARD_USER_SUMMARY decile 1 | runs 12 | sacked [1, 5, 6, 7, 9] | median 73 | on-course-yet-sacked 0 | vs-fit -5.9 | gap +3.36, met 11/33, change -6.5 / -0.6 / +2.9
BOARD_USER_SUMMARY decile 2 | runs 12 | sacked [4, 10, 10, 10, 11] | median 38 | on-course-yet-sacked 2 | vs-fit -3.5 | gap +4.60, met 5/15, change -10.7 / -0.5 / +0.9
BOARD_USER_SUMMARY decile 3 | runs 12 | sacked [1, 6, 6, 6, 11] | median 66 | on-course-yet-sacked 0 | vs-fit -1.6 | gap +3.26, met 12/31, change -6.4 / -1.1 / +2.7
BOARD_USER_SUMMARY decile 4 | runs 12 | sacked [2, 5, 7, 9, 10] | median 80 | on-course-yet-sacked 1 | vs-fit -4.8 | gap +4.37, met 5/27, change -6.2 / -1.5 / +1.2
BOARD_USER_SUMMARY decile 5 | runs 12 | sacked [4, 7, 9, 10, 10] | median 47 | on-course-yet-sacked 1 | vs-fit -2.6 | gap +3.95, met 4/21, change -5.0 / -2.2 / +2.0
BOARD_USER_SUMMARY decile 6 | runs 12 | sacked [5, 7, 7, 8, 10] | median 45 | on-course-yet-sacked 1 | vs-fit -0.6 | gap +2.83, met 10/23, change -4.5 / -0.3 / +5.0
BOARD_USER_SUMMARY decile 7 | runs 12 | sacked [5, 10, 10, 10, 10] | median 38 | on-course-yet-sacked 1 | vs-fit -7.3 | gap +4.47, met 3/15, change -10.3 / -2.8 / +1.7
BOARD_USER_SUMMARY decile 8 | runs 12 | sacked [4, 6, 8, 9, 9] | median 38 | on-course-yet-sacked 0 | vs-fit -2.4 | gap +3.44, met 8/25, change -6.1 / -1.5 / +2.7
BOARD_USER_SUMMARY decile 9 | runs 12 | sacked [4, 6, 9, 10, 11] | median 38 | on-course-yet-sacked 1 | vs-fit -6.5 | gap +4.60, met 4/20, change -9.5 / -0.6 / +3.0
BOARD_USER_SUMMARY decile 10 | runs 12 | sacked [5, 10, 10, 10, 10] | median 38 | on-course-yet-sacked 0 | vs-fit -4.3 | gap +3.87, met 3/15, change -12.9 / -1.6 / +5.7
BOARD_SACKED_MIDSEASON seasons 97 | in or above the target place when sacked 17 | mean league matches played 17.7 | mean position minus target +5.94 | mean vs-fit to date -6.5 | mean change from matches -17.7, other days -14.0
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 120 | 2, 0 | 0.017 | 62.7, 2.6% | +1.8
BOARD_AI_SUMMARY decile 2 | 120 | 3, 0 | 0.025 | 62.9, 5.0% | +2.2
BOARD_AI_SUMMARY decile 3 | 120 | 5, 0 | 0.042 | 60.9, 7.3% | -0.7
BOARD_AI_SUMMARY decile 4 | 120 | 7, 0 | 0.058 | 54.9, 11.7% | +1.4
BOARD_AI_SUMMARY decile 5 | 120 | 4, 0 | 0.033 | 59.4, 8.7% | +0.7
BOARD_AI_SUMMARY decile 6 | 120 | 9, 0 | 0.075 | 52.1, 14.2% | -0.6
BOARD_AI_SUMMARY decile 7 | 120 | 10, 0 | 0.083 | 52.6, 12.5% | -1.3
BOARD_AI_SUMMARY decile 8 | 120 | 6, 0 | 0.050 | 59.0, 9.2% | +1.2
BOARD_AI_SUMMARY decile 9 | 120 | 9, 0 | 0.075 | 47.6, 15.0% | -1.7
BOARD_AI_SUMMARY decile 10 | 120 | 12, 0 | 0.100 | 44.0, 17.5% | -3.1
## after-on
BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
BOARD_USER_SUMMARY decile 1 | runs 12 | sacked [1, 2, 4, 5, 8] | median 149 | on-course-yet-sacked 0 | vs-fit -5.5 | gap +3.17, met 15/41, change -6.6 / -2.2 / +3.4
BOARD_USER_SUMMARY decile 2 | runs 12 | sacked [2, 7, 8, 10, 11] | median 62 | on-course-yet-sacked 0 | vs-fit -1.2 | gap +3.13, met 8/23, change -6.4 / -5.5 / +0.8
BOARD_USER_SUMMARY decile 3 | runs 12 | sacked [0, 4, 6, 6, 9] | median 79 | on-course-yet-sacked 0 | vs-fit -2.4 | gap +3.53, met 14/36, change -6.8 / -2.2 / +1.3
BOARD_USER_SUMMARY decile 4 | runs 12 | sacked [1, 4, 7, 7, 10] | median 76 | on-course-yet-sacked 0 | vs-fit -5.2 | gap +4.94, met 5/32, change -6.8 / -2.9 / +0.9
BOARD_USER_SUMMARY decile 5 | runs 12 | sacked [0, 3, 7, 7, 11] | median 99 | on-course-yet-sacked 0 | vs-fit -3.5 | gap +3.25, met 10/32, change -5.3 / -4.7 / +2.4
BOARD_USER_SUMMARY decile 6 | runs 12 | sacked [1, 5, 6, 9, 11] | median 114 | on-course-yet-sacked 0 | vs-fit -2.4 | gap +4.22, met 8/32, change -7.8 / -2.9 / +1.3
BOARD_USER_SUMMARY decile 7 | runs 12 | sacked [1, 5, 8, 9, 11] | median 76 | on-course-yet-sacked 0 | vs-fit -1.4 | gap +3.62, met 9/26, change -4.1 / -4.9 / +1.2
BOARD_USER_SUMMARY decile 8 | runs 12 | sacked [2, 3, 6, 9, 9] | median 95 | on-course-yet-sacked 0 | vs-fit -2.4 | gap +3.70, met 10/33, change -5.3 / -3.7 / +1.4
BOARD_USER_SUMMARY decile 9 | runs 12 | sacked [2, 6, 7, 9, 9] | median 73 | on-course-yet-sacked 0 | vs-fit -5.6 | gap +4.00, met 7/27, change -8.4 / -3.0 / +2.4
BOARD_USER_SUMMARY decile 10 | runs 12 | sacked [3, 7, 10, 11, 11] | median 38 | on-course-yet-sacked 0 | vs-fit -4.7 | gap +4.15, met 4/20, change -9.8 / -4.5 / +1.5
BOARD_SACKED_MIDSEASON seasons 88 | in or above the target place when sacked 11 | mean league matches played 14.8 | mean position minus target +6.77 | mean vs-fit to date -8.5 | mean change from matches -12.6, other days -7.8
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 120 | 27, 0 | 0.225 | 45.1, 14.0% | +2.8
BOARD_AI_SUMMARY decile 2 | 120 | 32, 0 | 0.267 | 42.0, 18.3% | +2.0
BOARD_AI_SUMMARY decile 3 | 120 | 31, 0 | 0.258 | 45.2, 20.9% | +0.3
BOARD_AI_SUMMARY decile 4 | 120 | 40, 0 | 0.333 | 40.0, 23.3% | -0.4
BOARD_AI_SUMMARY decile 5 | 120 | 34, 0 | 0.283 | 39.7, 18.6% | +0.4
BOARD_AI_SUMMARY decile 6 | 120 | 40, 0 | 0.333 | 40.3, 19.2% | +0.8
BOARD_AI_SUMMARY decile 7 | 120 | 47, 0 | 0.392 | 37.4, 28.3% | -2.3
BOARD_AI_SUMMARY decile 8 | 120 | 36, 0 | 0.300 | 43.0, 19.2% | +1.4
BOARD_AI_SUMMARY decile 9 | 120 | 44, 0 | 0.367 | 39.5, 30.0% | -1.9
BOARD_AI_SUMMARY decile 10 | 120 | 50, 0 | 0.417 | 36.6, 23.3% | -3.0
## before-off
BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
BOARD_USER_SUMMARY decile 1 | runs 12 | sacked [1, 2, 4, 5, 7] | median 112 | on-course-yet-sacked 0 | vs-fit -7.3 | gap +3.67, met 15/43, change -8.4 / +0.0 / +2.3
BOARD_USER_SUMMARY decile 2 | runs 12 | sacked [0, 4, 5, 7, 10] | median 125 | on-course-yet-sacked 0 | vs-fit -5.3 | gap +4.26, met 11/35, change -7.9 / +0.0 / -0.5
BOARD_USER_SUMMARY decile 3 | runs 12 | sacked [0, 3, 5, 5, 9] | median 105 | on-course-yet-sacked 0 | vs-fit -3.8 | gap +3.69, met 16/39, change -7.4 / +0.0 / +1.5
BOARD_USER_SUMMARY decile 4 | runs 12 | sacked [0, 2, 4, 8, 10] | median 138 | on-course-yet-sacked 0 | vs-fit -5.8 | gap +4.69, met 8/39, change -7.8 / +0.0 / -0.4
BOARD_USER_SUMMARY decile 5 | runs 12 | sacked [0, 1, 3, 8, 9] | median 130 | on-course-yet-sacked 0 | vs-fit -5.6 | gap +4.27, met 9/41, change -7.1 / +0.0 / -0.0
BOARD_USER_SUMMARY decile 6 | runs 12 | sacked [1, 1, 1, 6, 9] | median 148 | on-course-yet-sacked 0 | vs-fit -3.4 | gap +4.50, met 11/44, change -6.8 / +0.0 / +0.7
BOARD_USER_SUMMARY decile 7 | runs 12 | sacked [0, 3, 6, 8, 10] | median 114 | on-course-yet-sacked 0 | vs-fit -6.4 | gap +5.37, met 6/35, change -7.7 / +0.0 / -1.8
BOARD_USER_SUMMARY decile 8 | runs 12 | sacked [0, 2, 3, 5, 7] | median 123 | on-course-yet-sacked 0 | vs-fit -4.5 | gap +4.14, met 10/43, change -6.6 / +0.0 / +1.1
BOARD_USER_SUMMARY decile 9 | runs 12 | sacked [1, 3, 7, 9, 10] | median 103 | on-course-yet-sacked 0 | vs-fit -6.8 | gap +4.67, met 5/30, change -8.8 / +0.0 / +2.0
BOARD_USER_SUMMARY decile 10 | runs 12 | sacked [0, 4, 6, 6, 8] | median 97 | on-course-yet-sacked 0 | vs-fit -4.6 | gap +4.11, met 8/36, change -7.5 / +0.0 / +0.1
BOARD_SACKED_MIDSEASON seasons 76 | in or above the target place when sacked 0 | mean league matches played 19.8 | mean position minus target +9.62 | mean vs-fit to date -12.5 | mean change from matches -17.3, other days +0.0
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 120 | 2, 0 | 0.017 | 62.7, 2.6% | +1.8
BOARD_AI_SUMMARY decile 2 | 120 | 3, 0 | 0.025 | 62.9, 5.0% | +2.2
BOARD_AI_SUMMARY decile 3 | 120 | 5, 0 | 0.042 | 60.9, 7.3% | -0.7
BOARD_AI_SUMMARY decile 4 | 120 | 7, 0 | 0.058 | 54.9, 11.7% | +1.4
BOARD_AI_SUMMARY decile 5 | 120 | 4, 0 | 0.033 | 59.4, 8.7% | +0.7
BOARD_AI_SUMMARY decile 6 | 120 | 9, 0 | 0.075 | 52.1, 14.2% | -0.6
BOARD_AI_SUMMARY decile 7 | 120 | 10, 0 | 0.083 | 52.6, 12.5% | -1.3
BOARD_AI_SUMMARY decile 8 | 120 | 6, 0 | 0.050 | 59.0, 9.2% | +1.2
BOARD_AI_SUMMARY decile 9 | 120 | 9, 0 | 0.075 | 47.6, 15.0% | -1.7
BOARD_AI_SUMMARY decile 10 | 120 | 12, 0 | 0.100 | 44.0, 17.5% | -3.1
## after-off
BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
BOARD_USER_SUMMARY decile 1 | runs 12 | sacked [1, 2, 4, 5, 7] | median 112 | on-course-yet-sacked 0 | vs-fit -7.3 | gap +3.67, met 15/43, change -8.4 / +0.0 / +2.3
BOARD_USER_SUMMARY decile 2 | runs 12 | sacked [0, 4, 5, 7, 10] | median 125 | on-course-yet-sacked 0 | vs-fit -5.3 | gap +4.26, met 11/35, change -7.9 / +0.0 / -0.5
BOARD_USER_SUMMARY decile 3 | runs 12 | sacked [0, 3, 5, 5, 9] | median 105 | on-course-yet-sacked 0 | vs-fit -3.8 | gap +3.69, met 16/39, change -7.4 / +0.0 / +1.5
BOARD_USER_SUMMARY decile 4 | runs 12 | sacked [0, 2, 4, 8, 10] | median 138 | on-course-yet-sacked 0 | vs-fit -5.8 | gap +4.69, met 8/39, change -7.8 / +0.0 / -0.4
BOARD_USER_SUMMARY decile 5 | runs 12 | sacked [0, 1, 3, 8, 9] | median 130 | on-course-yet-sacked 0 | vs-fit -5.6 | gap +4.27, met 9/41, change -7.1 / +0.0 / -0.0
BOARD_USER_SUMMARY decile 6 | runs 12 | sacked [1, 1, 1, 6, 9] | median 148 | on-course-yet-sacked 0 | vs-fit -3.4 | gap +4.50, met 11/44, change -6.8 / +0.0 / +0.7
BOARD_USER_SUMMARY decile 7 | runs 12 | sacked [0, 3, 6, 8, 10] | median 114 | on-course-yet-sacked 0 | vs-fit -6.4 | gap +5.37, met 6/35, change -7.7 / +0.0 / -1.8
BOARD_USER_SUMMARY decile 8 | runs 12 | sacked [0, 2, 3, 5, 7] | median 123 | on-course-yet-sacked 0 | vs-fit -4.5 | gap +4.14, met 10/43, change -6.6 / +0.0 / +1.1
BOARD_USER_SUMMARY decile 9 | runs 12 | sacked [1, 3, 7, 9, 10] | median 103 | on-course-yet-sacked 0 | vs-fit -6.8 | gap +4.67, met 5/30, change -8.8 / +0.0 / +2.0
BOARD_USER_SUMMARY decile 10 | runs 12 | sacked [0, 4, 6, 6, 8] | median 97 | on-course-yet-sacked 0 | vs-fit -4.6 | gap +4.11, met 8/36, change -7.5 / +0.0 / +0.1
BOARD_SACKED_MIDSEASON seasons 76 | in or above the target place when sacked 0 | mean league matches played 19.8 | mean position minus target +9.62 | mean vs-fit to date -12.5 | mean change from matches -17.3, other days +0.0
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 120 | 2, 0 | 0.017 | 62.7, 2.6% | +1.8
BOARD_AI_SUMMARY decile 2 | 120 | 3, 0 | 0.025 | 62.9, 5.0% | +2.2
BOARD_AI_SUMMARY decile 3 | 120 | 5, 0 | 0.042 | 60.9, 7.3% | -0.7
BOARD_AI_SUMMARY decile 4 | 120 | 7, 0 | 0.058 | 54.9, 11.7% | +1.4
BOARD_AI_SUMMARY decile 5 | 120 | 4, 0 | 0.033 | 59.4, 8.7% | +0.7
BOARD_AI_SUMMARY decile 6 | 120 | 9, 0 | 0.075 | 52.1, 14.2% | -0.6
BOARD_AI_SUMMARY decile 7 | 120 | 10, 0 | 0.083 | 52.6, 12.5% | -1.3
BOARD_AI_SUMMARY decile 8 | 120 | 6, 0 | 0.050 | 59.0, 9.2% | +1.2
BOARD_AI_SUMMARY decile 9 | 120 | 9, 0 | 0.075 | 47.6, 15.0% | -1.7
BOARD_AI_SUMMARY decile 10 | 120 | 12, 0 | 0.100 | 44.0, 17.5% | -3.1
```
