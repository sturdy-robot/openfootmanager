Cloud run board-before-1509: DONE

- Setup: apt libs installed (exit 0); Rust 1.95.0 from rust-toolchain.toml (clippy, rustfmt). No npm/vitest used, so no `npm ci` needed. nproc = 4.
- Sources: fork branch feat/board-expected-points at bc14cd55c3f710ca1cb33e332ddfd26a165957f6. Merge of upstream/develop: "Already up to date" (no-op). HEAD = bc14cd55c3f710ca1cb33e332ddfd26a165957f6.
- Clippy gate `cargo clippy -p season-harness -p ofm_core --all-targets -- -D warnings`: exit 0 (1m05s). No fix needed, so no "fix(harness)" commit and no diff.
- Smoke BOARD_SEEDS=1: exit 0, `1 passed; 0 failed`, test finished in 200.10s; wall 6m30.216s (includes release build); 4 cores. RUN FAILED lines: 0.
- Full: estimate 10 x 200s = ~33 min (< 100), so BOARD_SEEDS=10. Exit 0, `1 passed`, wall 20m55.699s (user 79m34.730s). RUN FAILED lines: 0.
- Deliverables: board-smoke.txt, board-before.txt at repo root (untrimmed).
- Branch cloud-run/board-before-1509 is based on bc14cd55 (the merge was a no-op).

Verbatim lines from board-before.txt:

```
BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
BOARD_USER_SUMMARY decile 1 | runs 30 | sacked [11, 17, 26, 26, 30] | median 59 | on-course-yet-sacked 8 | vs-fit -0.1 | gap +1.74, met 18/42, change -11.4 / -1.0 / +5.7
BOARD_USER_SUMMARY decile 2 | runs 30 | sacked [12, 21, 26, 27, 29] | median 38 | on-course-yet-sacked 4 | vs-fit +7.8 | gap -0.89, met 23/35, change -4.1 / -3.4 / +8.3
BOARD_USER_SUMMARY decile 3 | runs 30 | sacked [12, 20, 21, 26, 28] | median 42 | on-course-yet-sacked 3 | vs-fit +4.9 | gap +0.63, met 24/43, change -5.6 / -3.4 / +5.8
BOARD_USER_SUMMARY decile 4 | runs 30 | sacked [13, 17, 20, 28, 30] | median 38 | on-course-yet-sacked 4 | vs-fit +0.7 | gap +1.55, met 20/42, change -9.9 / -1.6 / +6.9
BOARD_USER_SUMMARY decile 5 | runs 30 | sacked [15, 23, 26, 28, 28] | median 37 | on-course-yet-sacked 3 | vs-fit +4.1 | gap +0.23, met 17/30, change -5.7 / -1.7 / +4.9
BOARD_USER_SUMMARY decile 6 | runs 30 | sacked [17, 20, 26, 27, 28] | median 31 | on-course-yet-sacked 6 | vs-fit +2.9 | gap +0.03, met 20/32, change -10.9 / -2.2 / +8.5
BOARD_USER_SUMMARY decile 7 | runs 30 | sacked [18, 26, 29, 29, 29] | median 29 | on-course-yet-sacked 2 | vs-fit +3.9 | gap +2.16, met 9/19, change -13.9 / -3.2 / +5.4
BOARD_USER_SUMMARY decile 8 | runs 30 | sacked [20, 25, 28, 29, 29] | median 31 | on-course-yet-sacked 3 | vs-fit +3.5 | gap +0.05, met 11/19, change -13.4 / -4.4 / +7.1
BOARD_USER_SUMMARY decile 9 | runs 30 | sacked [19, 28, 30, 30, 30] | median 33 | on-course-yet-sacked 4 | vs-fit +5.8 | gap +1.69, met 5/13, change -17.2 / -0.9 / +5.8
BOARD_USER_SUMMARY decile 10 | runs 30 | sacked [26, 30, 30, 30, 30] | median 24 | on-course-yet-sacked 2 | vs-fit +18.9 | gap -4.25, met 4/4, change -9.5 / -1.5 / +15.0
BOARD_BY_POSITION_MINUS_TARGET bucket | full seasons | sacked in or at the end of it | mean satisfaction at start | mean change from matches / other days / season end / net | mean W-D-L
BOARD_BY_POSITION_MINUS_TARGET 3+ above | 88 | 0 | 53.1 | +5.3 / -3.5 / +14.0 / +15.8 | 21.7-7.4-8.9
BOARD_BY_POSITION_MINUS_TARGET 1-2 above | 41 | 0 | 56.3 | -7.7 / -0.5 / +13.3 / +5.1 | 17.8-9.4-10.8
BOARD_BY_POSITION_MINUS_TARGET on target | 22 | 0 | 68.1 | -0.2 / -4.0 / +10.4 / +6.2 | 21.1-7.6-9.3
BOARD_BY_POSITION_MINUS_TARGET 1-2 below | 39 | 0 | 57.5 | -9.6 / -2.6 / +3.4 / -8.8 | 17.8-8.5-11.7
BOARD_BY_POSITION_MINUS_TARGET 3-5 below | 36 | 0 | 62.1 | -15.2 / -1.1 / -0.3 / -16.6 | 16.1-9.3-12.6
BOARD_BY_POSITION_MINUS_TARGET 6+ below | 53 | 2 | 72.4 | -33.9 / -1.9 / -5.0 / -40.8 | 12.8-8.7-16.5
BOARD_BY_POINTS_VS_FIT bucket | full seasons | sacked in or at the end of it | mean satisfaction at start | mean change from matches / other days / season end / net | mean W-D-L
BOARD_BY_POINTS_VS_FIT under -10 | 43 | 2 | 75.1 | -37.7 / -0.5 / -2.9 / -41.0 | 11.6-9.5-16.9
BOARD_BY_POINTS_VS_FIT -10 to -4 | 34 | 0 | 69.5 | -15.9 / -5.1 / +1.6 / -19.4 | 15.7-10.0-12.3
BOARD_BY_POINTS_VS_FIT -4 to +4 | 64 | 0 | 56.8 | -13.3 / -2.8 / +6.2 / -9.9 | 17.1-8.0-12.9
BOARD_BY_POINTS_VS_FIT +4 to +10 | 52 | 0 | 54.0 | -7.7 / -2.2 / +10.4 / +0.6 | 18.7-8.3-11.0
BOARD_BY_POINTS_VS_FIT over +10 | 86 | 0 | 55.4 | +9.8 / -1.9 / +11.5 / +19.3 | 22.7-7.5-7.8
BOARD_SACKED_MIDSEASON seasons 289 | in or above the target place when sacked 52 | mean league matches played 19.8 | mean position minus target +5.90 | mean vs-fit to date -5.7 | mean change from matches -27.6, other days -9.3
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 300 | 244, 17 | 0.813 | 51.2, 9.3% | +0.2
BOARD_AI_SUMMARY decile 2 | 300 | 304, 18 | 1.013 | 51.4, 7.9% | +1.1
BOARD_AI_SUMMARY decile 3 | 300 | 258, 15 | 0.860 | 50.1, 13.6% | +1.9
BOARD_AI_SUMMARY decile 4 | 300 | 277, 18 | 0.923 | 51.6, 8.9% | +0.8
BOARD_AI_SUMMARY decile 5 | 300 | 318, 13 | 1.060 | 49.0, 11.0% | -0.5
BOARD_AI_SUMMARY decile 6 | 300 | 384, 13 | 1.280 | 49.0, 8.2% | -0.6
BOARD_AI_SUMMARY decile 7 | 300 | 378, 24 | 1.260 | 44.6, 14.7% | -1.1
BOARD_AI_SUMMARY decile 8 | 300 | 413, 12 | 1.377 | 46.8, 11.6% | +0.0
BOARD_AI_SUMMARY decile 9 | 300 | 394, 12 | 1.313 | 47.6, 10.2% | -0.1
BOARD_AI_SUMMARY decile 10 | 300 | 492, 11 | 1.640 | 45.3, 12.9% | -1.7
BOARD_FIT league | club-seasons | ppg on reputation: slope per 100 reputation, residual ppg spread, R² | ppg on squad decile: slope per decile, residual ppg spread, R² | season points spread against the reputation fit | mean points between places 5 apart
BOARD_FIT England First Division | 1000 | +0.097, 0.394, 0.066 | -0.023, 0.403, 0.027 | 13.7 points over 38 games | 13.4
BOARD_FIT England Second Division | 1000 | +0.080, 0.375, 0.047 | -0.021, 0.379, 0.025 | 13.0 points over 38 games | 12.3
BOARD_FIT Portugal League | 1000 | +0.215, 0.324, 0.500 | -0.064, 0.419, 0.162 | 12.1 points over 38 games | 14.7
```
