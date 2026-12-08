Cloud run board-pr6-a21: DONE

- Setup: apt libs installed (exit 0); rust-toolchain 1.95.0 already usable; no npm.
- Step 1: origin/feat/board-match-judgement = 1cbdff138394f1c5a5ea95a0b83902b4655f983f, local branch m, HEAD 1cbdff138394f1c5a5ea95a0b83902b4655f983f, nothing merged. `const ROLLOVER_DRIFT: f64 = 0.3;` appears exactly once (drift.rs line 14).
- Step 2: origin/measure/club-ovr = 7cbf785eda2adc3bb2848d6ac930f986d2af8e3a; harness.patch 1353 lines; `git apply --3way` clean (exit 0). `cargo build --release -p season-harness --tests` exit 0, 8m39s.
- Step 3a (user and AI): exit 0, wall 4447s. 0 "RUN FAILED" lines.
- Step 3b (followed, AI only): exit 0, wall 194s. 0 "RUN FAILED" lines.
- Step 4: users-21.txt, followed-21.txt committed on this branch. Harness patch reverted (git reset --hard on m); not committed or pushed.

## Run a: users-21.txt
```
BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
BOARD_USER_SUMMARY decile 1 | runs 36 | sacked [3, 10, 13, 14, 17] | median 74 | on-course-yet-sacked 0 | vs-fit -4.7 | gap +4.50, met 33/127, change +2.2 / -5.1 / -0.2
BOARD_USER_SUMMARY decile 2 | runs 36 | sacked [0, 1, 5, 6, 11] | median 145 | on-course-yet-sacked 0 | vs-fit -6.0 | gap +4.26, met 46/159, change +3.4 / -5.2 / +0.0
BOARD_USER_SUMMARY decile 3 | runs 36 | sacked [3, 7, 10, 11, 13] | median 61 | on-course-yet-sacked 0 | vs-fit -4.0 | gap +3.85, met 43/139, change +5.6 / -4.3 / -2.4
BOARD_USER_SUMMARY decile 4 | runs 36 | sacked [1, 6, 9, 13, 13] | median 90 | on-course-yet-sacked 0 | vs-fit -6.8 | gap +4.73, met 38/143, change +3.7 / -4.2 / -1.5
BOARD_USER_SUMMARY decile 5 | runs 36 | sacked [1, 4, 6, 7, 8] | median 77 | on-course-yet-sacked 0 | vs-fit -4.9 | gap +4.10, met 41/155, change +5.5 / -4.4 / -2.1
BOARD_USER_SUMMARY decile 6 | runs 36 | sacked [3, 10, 11, 12, 13] | median 54 | on-course-yet-sacked 0 | vs-fit -7.2 | gap +4.73, met 31/135, change +1.0 / -4.0 / +0.1
BOARD_USER_SUMMARY decile 7 | runs 36 | sacked [5, 9, 11, 13, 19] | median 83 | on-course-yet-sacked 0 | vs-fit -5.2 | gap +4.60, met 34/129, change +1.8 / -4.9 / -0.2
BOARD_USER_SUMMARY decile 8 | runs 36 | sacked [0, 8, 12, 13, 16] | median 79 | on-course-yet-sacked 0 | vs-fit -4.2 | gap +4.07, met 32/132, change +2.9 / -4.5 / -0.3
BOARD_USER_SUMMARY decile 9 | runs 36 | sacked [3, 9, 11, 12, 12] | median 57 | on-course-yet-sacked 0 | vs-fit -5.5 | gap +4.12, met 31/136, change +0.9 / -3.0 / +0.9
BOARD_USER_SUMMARY decile 10 | runs 36 | sacked [1, 4, 10, 11, 16] | median 104 | on-course-yet-sacked 0 | vs-fit -6.7 | gap +4.42, met 31/142, change +1.5 / -4.9 / +0.7
BOARD_SACKED_MIDSEASON seasons 105 | in or above the target place when sacked 6 | mean league matches played 17.0 | mean position minus target +8.90 | mean vs-fit to date -9.9 | mean change from matches -11.5, other days -12.2
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 81, 0 | 0.225 | 42.1, 22.0% | +1.1
BOARD_AI_SUMMARY decile 2 | 360 | 84, 0 | 0.233 | 40.9, 22.9% | +0.9
BOARD_AI_SUMMARY decile 3 | 360 | 101, 0 | 0.281 | 41.3, 21.1% | -0.3
BOARD_AI_SUMMARY decile 4 | 360 | 92, 0 | 0.256 | 41.8, 20.1% | -0.4
BOARD_AI_SUMMARY decile 5 | 360 | 89, 0 | 0.247 | 44.2, 22.1% | +1.1
BOARD_AI_SUMMARY decile 6 | 360 | 108, 0 | 0.300 | 39.5, 22.3% | -1.0
BOARD_AI_SUMMARY decile 7 | 360 | 91, 0 | 0.253 | 42.7, 17.5% | +0.7
BOARD_AI_SUMMARY decile 8 | 360 | 99, 0 | 0.275 | 40.6, 22.2% | -1.0
BOARD_AI_SUMMARY decile 9 | 360 | 92, 0 | 0.256 | 42.5, 17.4% | -0.2
BOARD_AI_SUMMARY decile 10 | 360 | 93, 0 | 0.258 | 40.3, 20.8% | -0.9
```
## Run b: followed-21.txt
```
BOARD_AI_SUMMARY scope Followed
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 39, 0 | 0.108 | 34.2, 37.9% | +1.5
BOARD_AI_SUMMARY decile 2 | 360 | 52, 0 | 0.144 | 33.7, 40.1% | +0.5
BOARD_AI_SUMMARY decile 3 | 360 | 57, 0 | 0.158 | 33.9, 41.7% | +0.6
BOARD_AI_SUMMARY decile 4 | 360 | 57, 0 | 0.158 | 32.1, 45.8% | -0.1
BOARD_AI_SUMMARY decile 5 | 360 | 45, 0 | 0.125 | 34.3, 41.7% | +0.5
BOARD_AI_SUMMARY decile 6 | 360 | 60, 0 | 0.167 | 32.4, 45.8% | -0.3
BOARD_AI_SUMMARY decile 7 | 360 | 56, 0 | 0.156 | 32.3, 44.0% | +1.0
BOARD_AI_SUMMARY decile 8 | 360 | 58, 0 | 0.161 | 31.0, 46.8% | -0.4
BOARD_AI_SUMMARY decile 9 | 360 | 64, 0 | 0.178 | 31.0, 45.3% | -1.4
BOARD_AI_SUMMARY decile 10 | 360 | 55, 0 | 0.153 | 30.7, 50.4% | -1.8
```

## Totals
- Run a: on-course-yet-sacked summed over 10 deciles = 0; sacked-by-S5 total = 138.
- Run a AI summary (scope Everything): board sackings 930; sackings per club-season highest 0.300 (decile 6), lowest 0.225 (decile 1).
- Run b AI summary (scope Followed): board sackings 543; highest 0.178 (decile 9), lowest 0.108 (decile 1).
