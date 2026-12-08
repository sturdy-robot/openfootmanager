Cloud run board-pr6-users: DONE
- Setup: apt libs installed (exit 0); rust 1.95.0 (rust-toolchain.toml) present; no npm.
- Clone: used existing checkout (origin = fork), added upstream, fetched both.
- Branch `sweep` = origin/measure/club-ovr 7cbf785eda2adc3bb2848d6ac930f986d2af8e3a + `git merge upstream/develop` (clean) + merge of dd5f23965e509aa96a50b2a8c101e6f788b9453d (ced4dec11). NOTE: origin/feat/board-finance-grace is now 0376e59e4 (a later perf commit); I merged the named dd5f23965 as specified.
- Conflicts: ai_hiring.rs -> `--ours`; lib.rs module list -> kept both `mod board_judgement;` and `pub(crate) mod board_expectations;`. No others.
- Edits: anchor a (board_pressure.rs) matched 1x; anchor b (end_of_season/mod.rs) matched 1x. HEAD = 0a73447d1 `chore(measure): AI board finance charge and BOARD_LAMBDA rollover drift for the sweep`; stat: end_of_season/mod.rs +15, finances/board_pressure.rs +6 (2 files, 21 insertions).
- `cargo build --release -p season-harness --tests`: compiled (warnings only), 8m01s.
- Runs (sequential, seeds 21-32, 12 seeds): 
  - users-none: exit 0, wall 3052s, 1 passed (3051.98s)
  - users-0.2: exit 0, wall 2944s, 1 passed (2943.17s)
  - users-0.3: exit 0, wall 3955s, 1 passed (3949.37s). The first attempt was killed by a container restart; it was re-run from scratch with the same command.
- RUN FAILED lines: none in any run.
- Full logs (about 10 MB each) are users-none.txt, users-0.2.txt, users-0.3.txt at the repo root of this branch.

## users-none (no drift)

```
BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
BOARD_USER_SUMMARY decile 1 | runs 36 | sacked [0, 9, 15, 21, 26] | median 90 | on-course-yet-sacked 0 | vs-fit -3.5 | gap +3.79, met 32/113, change -5.2 / -4.4 / +1.8
BOARD_USER_SUMMARY decile 2 | runs 36 | sacked [0, 4, 10, 18, 27] | median 119 | on-course-yet-sacked 0 | vs-fit -3.0 | gap +3.33, met 42/123, change -3.8 / -4.8 / +2.1
BOARD_USER_SUMMARY decile 3 | runs 36 | sacked [3, 6, 10, 20, 27] | median 126 | on-course-yet-sacked 0 | vs-fit -1.8 | gap +3.03, met 42/117, change -3.3 / -4.8 / +2.8
BOARD_USER_SUMMARY decile 4 | runs 36 | sacked [1, 9, 18, 27, 31] | median 107 | on-course-yet-sacked 0 | vs-fit -3.0 | gap +3.78, met 30/97, change -4.4 / -4.4 / +2.0
BOARD_USER_SUMMARY decile 5 | runs 36 | sacked [2, 6, 9, 15, 25] | median 140 | on-course-yet-sacked 0 | vs-fit -2.3 | gap +3.35, met 41/124, change -3.8 / -3.6 / +1.8
BOARD_USER_SUMMARY decile 6 | runs 36 | sacked [4, 14, 16, 25, 30] | median 106 | on-course-yet-sacked 0 | vs-fit -3.9 | gap +3.90, met 28/97, change -6.7 / -3.4 / +1.4
BOARD_USER_SUMMARY decile 7 | runs 36 | sacked [4, 9, 15, 25, 27] | median 107 | on-course-yet-sacked 0 | vs-fit -1.2 | gap +3.18, met 32/101, change -3.0 / -4.9 / +2.4
BOARD_USER_SUMMARY decile 8 | runs 36 | sacked [4, 13, 19, 24, 29] | median 76 | on-course-yet-sacked 0 | vs-fit -2.1 | gap +3.51, met 28/95, change -4.8 / -3.5 / +1.7
BOARD_USER_SUMMARY decile 9 | runs 36 | sacked [5, 12, 18, 21, 26] | median 76 | on-course-yet-sacked 0 | vs-fit -3.9 | gap +4.01, met 27/101, change -7.8 / -2.5 / +2.5
BOARD_USER_SUMMARY decile 10 | runs 36 | sacked [6, 14, 21, 26, 27] | median 56 | on-course-yet-sacked 0 | vs-fit -4.1 | gap +3.24, met 26/88, change -7.5 / -2.9 / +3.4
BOARD_SACKED_MIDSEASON seasons 246 | in or above the target place when sacked 27 | mean league matches played 14.8 | mean position minus target +7.61 | mean vs-fit to date -9.0 | mean change from matches -12.5, other days -6.4
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 26, 0 | 0.072 | 59.0, 10.0% | +0.4
BOARD_AI_SUMMARY decile 2 | 360 | 14, 0 | 0.039 | 60.1, 3.4% | +1.2
BOARD_AI_SUMMARY decile 3 | 360 | 40, 0 | 0.111 | 55.0, 10.5% | -0.8
BOARD_AI_SUMMARY decile 4 | 360 | 42, 0 | 0.117 | 53.8, 12.1% | -0.9
BOARD_AI_SUMMARY decile 5 | 360 | 29, 0 | 0.081 | 55.8, 10.4% | +0.6
BOARD_AI_SUMMARY decile 6 | 360 | 56, 0 | 0.156 | 53.0, 15.0% | -0.4
BOARD_AI_SUMMARY decile 7 | 360 | 36, 0 | 0.100 | 52.7, 12.5% | +0.5
BOARD_AI_SUMMARY decile 8 | 360 | 37, 0 | 0.103 | 52.3, 13.2% | -0.2
BOARD_AI_SUMMARY decile 9 | 360 | 36, 0 | 0.100 | 51.2, 10.6% | -0.2
BOARD_AI_SUMMARY decile 10 | 360 | 41, 0 | 0.114 | 48.6, 14.9% | -0.2
```

## users-0.2 (BOARD_LAMBDA=0.2)

```
BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
BOARD_USER_SUMMARY decile 1 | runs 36 | sacked [0, 7, 13, 20, 29] | median 114 | on-course-yet-sacked 0 | vs-fit -3.4 | gap +3.84, met 31/117, change -4.9 / -4.3 / +1.7
BOARD_USER_SUMMARY decile 2 | runs 36 | sacked [0, 3, 11, 21, 29] | median 130 | on-course-yet-sacked 0 | vs-fit -2.2 | gap +3.08, met 38/120, change -2.6 / -4.6 / +1.5
BOARD_USER_SUMMARY decile 3 | runs 36 | sacked [3, 6, 10, 20, 24] | median 127 | on-course-yet-sacked 0 | vs-fit -1.2 | gap +2.65, met 47/119, change -2.0 / -4.6 / +1.7
BOARD_USER_SUMMARY decile 4 | runs 36 | sacked [1, 7, 14, 29, 34] | median 121 | on-course-yet-sacked 0 | vs-fit -3.0 | gap +4.01, met 29/100, change -4.0 / -4.7 / +1.2
BOARD_USER_SUMMARY decile 5 | runs 36 | sacked [2, 5, 11, 19, 26] | median 142 | on-course-yet-sacked 0 | vs-fit -1.9 | gap +3.38, met 42/123, change -2.4 / -3.5 / +0.5
BOARD_USER_SUMMARY decile 6 | runs 36 | sacked [4, 14, 16, 25, 31] | median 114 | on-course-yet-sacked 0 | vs-fit -4.0 | gap +3.89, met 27/96, change -6.6 / -3.6 / +1.8
BOARD_USER_SUMMARY decile 7 | runs 36 | sacked [4, 8, 15, 23, 28] | median 114 | on-course-yet-sacked 0 | vs-fit -1.6 | gap +3.49, met 30/103, change -3.5 / -4.8 / +2.5
BOARD_USER_SUMMARY decile 8 | runs 36 | sacked [4, 11, 19, 23, 26] | median 85 | on-course-yet-sacked 0 | vs-fit -1.6 | gap +2.90, met 34/102, change -3.9 / -3.6 / +2.1
BOARD_USER_SUMMARY decile 9 | runs 36 | sacked [5, 12, 17, 22, 24] | median 76 | on-course-yet-sacked 0 | vs-fit -4.4 | gap +4.22, met 23/109, change -8.1 / -2.3 / +3.2
BOARD_USER_SUMMARY decile 10 | runs 36 | sacked [6, 11, 19, 22, 26] | median 82 | on-course-yet-sacked 0 | vs-fit -4.5 | gap +3.31, met 30/101, change -8.0 / -3.0 / +4.7
BOARD_SACKED_MIDSEASON seasons 228 | in or above the target place when sacked 16 | mean league matches played 17.6 | mean position minus target +9.11 | mean vs-fit to date -11.6 | mean change from matches -15.9, other days -7.7
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 10, 0 | 0.028 | 56.0, 11.5% | +0.8
BOARD_AI_SUMMARY decile 2 | 360 | 8, 0 | 0.022 | 55.8, 6.3% | +0.5
BOARD_AI_SUMMARY decile 3 | 360 | 23, 0 | 0.064 | 54.0, 13.3% | -0.3
BOARD_AI_SUMMARY decile 4 | 360 | 32, 0 | 0.089 | 52.6, 8.8% | -0.7
BOARD_AI_SUMMARY decile 5 | 360 | 19, 0 | 0.053 | 54.6, 6.2% | +1.1
BOARD_AI_SUMMARY decile 6 | 360 | 30, 0 | 0.083 | 50.1, 14.3% | -0.6
BOARD_AI_SUMMARY decile 7 | 360 | 15, 0 | 0.042 | 52.4, 9.4% | +0.8
BOARD_AI_SUMMARY decile 8 | 360 | 17, 0 | 0.047 | 50.3, 14.9% | -0.1
BOARD_AI_SUMMARY decile 9 | 360 | 17, 0 | 0.047 | 49.0, 13.6% | -0.4
BOARD_AI_SUMMARY decile 10 | 360 | 26, 0 | 0.072 | 47.2, 13.3% | -1.0
```

## users-0.3 (BOARD_LAMBDA=0.3)

```
BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
BOARD_USER_SUMMARY decile 1 | runs 36 | sacked [0, 6, 12, 17, 25] | median 114 | on-course-yet-sacked 0 | vs-fit -3.5 | gap +3.77, met 33/124, change -4.9 / -3.9 / +2.8
BOARD_USER_SUMMARY decile 2 | runs 36 | sacked [0, 2, 13, 25, 28] | median 135 | on-course-yet-sacked 0 | vs-fit -1.8 | gap +3.03, met 38/117, change -2.3 / -4.4 / +1.7
BOARD_USER_SUMMARY decile 3 | runs 36 | sacked [3, 6, 12, 21, 29] | median 129 | on-course-yet-sacked 0 | vs-fit -0.6 | gap +2.21, met 47/112, change -0.9 / -4.6 / +1.1
BOARD_USER_SUMMARY decile 4 | runs 36 | sacked [1, 6, 13, 26, 33] | median 122 | on-course-yet-sacked 0 | vs-fit -2.4 | gap +3.84, met 29/104, change -3.2 / -4.4 / +1.7
BOARD_USER_SUMMARY decile 5 | runs 36 | sacked [2, 4, 10, 17, 23] | median 129 | on-course-yet-sacked 0 | vs-fit -1.4 | gap +3.36, met 42/127, change -1.8 / -3.6 / +0.7
BOARD_USER_SUMMARY decile 6 | runs 36 | sacked [4, 14, 16, 25, 31] | median 114 | on-course-yet-sacked 0 | vs-fit -3.5 | gap +3.98, met 25/96, change -6.1 / -3.8 / +2.3
BOARD_USER_SUMMARY decile 7 | runs 36 | sacked [4, 8, 15, 21, 27] | median 107 | on-course-yet-sacked 0 | vs-fit -1.6 | gap +3.34, met 35/107, change -3.0 / -4.9 / +3.1
BOARD_USER_SUMMARY decile 8 | runs 36 | sacked [4, 11, 18, 22, 28] | median 100 | on-course-yet-sacked 0 | vs-fit -2.1 | gap +3.27, met 34/103, change -4.5 / -3.4 / +2.1
BOARD_USER_SUMMARY decile 9 | runs 36 | sacked [5, 12, 16, 21, 25] | median 77 | on-course-yet-sacked 0 | vs-fit -3.5 | gap +3.72, met 27/105, change -7.0 / -2.3 / +3.9
BOARD_USER_SUMMARY decile 10 | runs 36 | sacked [6, 10, 16, 21, 25] | median 82 | on-course-yet-sacked 0 | vs-fit -4.5 | gap +3.47, met 27/105, change -8.3 / -2.9 / +5.7
BOARD_SACKED_MIDSEASON seasons 235 | in or above the target place when sacked 11 | mean league matches played 19.9 | mean position minus target +9.41 | mean vs-fit to date -13.1 | mean change from matches -17.8, other days -8.1
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 6, 0 | 0.017 | 55.3, 9.7% | +0.9
BOARD_AI_SUMMARY decile 2 | 360 | 9, 0 | 0.025 | 56.4, 6.0% | +0.9
BOARD_AI_SUMMARY decile 3 | 360 | 12, 0 | 0.033 | 52.2, 13.6% | +0.2
BOARD_AI_SUMMARY decile 4 | 360 | 21, 0 | 0.058 | 50.9, 13.3% | -1.1
BOARD_AI_SUMMARY decile 5 | 360 | 10, 0 | 0.028 | 53.0, 11.6% | +0.4
BOARD_AI_SUMMARY decile 6 | 360 | 25, 0 | 0.069 | 49.6, 14.1% | -0.7
BOARD_AI_SUMMARY decile 7 | 360 | 12, 0 | 0.033 | 51.4, 9.7% | +0.4
BOARD_AI_SUMMARY decile 8 | 360 | 10, 0 | 0.028 | 50.5, 12.9% | -0.0
BOARD_AI_SUMMARY decile 9 | 360 | 16, 0 | 0.044 | 49.8, 12.2% | -0.2
BOARD_AI_SUMMARY decile 10 | 360 | 22, 0 | 0.061 | 48.5, 9.6% | -0.7
```
