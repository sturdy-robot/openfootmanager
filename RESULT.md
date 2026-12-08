Cloud run board-pr6-a21c: DONE

Setup worked: apt libs installed, Rust 1.95.0 (rust-toolchain.toml) present, no npm.

1. origin/feat/board-match-judgement = 83f3388b0c57168bdf1d55b3f16d19a6c126f28f, checked out as local `m`, HEAD 83f3388b0c57168bdf1d55b3f16d19a6c126f28f, nothing merged. `const ROLLOVER_DRIFT: f64 = 0.3;` appears exactly once in drift.rs (line 14).
2. origin/measure/club-ovr = 7cbf785eda2adc3bb2848d6ac930f986d2af8e3a. /tmp/harness.patch = 1353 lines; `git apply --3way` clean (exit 0), no other edits. `cargo build --release -p season-harness --tests` compiled, exit 0 (12m16s).
3a. user+AI (seeds 21-32): exit 0, wall 5457s, 1 passed; 0 failed. Output users-21.txt.
3b. followed scope, AI only: exit 0, wall 240s, 1 passed; 0 failed. Output followed-21.txt.
No "RUN FAILED" lines in either file.

## Run a (users-21.txt)
BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
BOARD_USER_SUMMARY decile 1 | runs 36 | sacked [3, 9, 12, 14, 15] | median 68 | on-course-yet-sacked 0 | vs-fit -4.5 | gap +4.36, met 33/130, change +2.0 / -5.1 / +0.5
BOARD_USER_SUMMARY decile 2 | runs 36 | sacked [0, 1, 5, 9, 11] | median 114 | on-course-yet-sacked 0 | vs-fit -6.2 | gap +4.37, met 42/156, change +3.1 / -4.9 / +0.0
BOARD_USER_SUMMARY decile 3 | runs 36 | sacked [3, 7, 10, 11, 14] | median 100 | on-course-yet-sacked 0 | vs-fit -5.1 | gap +3.90, met 42/140, change +4.1 / -4.2 / -2.2
BOARD_USER_SUMMARY decile 4 | runs 36 | sacked [1, 6, 10, 14, 16] | median 114 | on-course-yet-sacked 0 | vs-fit -7.6 | gap +5.03, met 36/139, change +2.3 / -4.3 / -1.2
BOARD_USER_SUMMARY decile 5 | runs 36 | sacked [1, 3, 5, 8, 10] | median 128 | on-course-yet-sacked 0 | vs-fit -5.0 | gap +4.46, met 39/153, change +5.0 / -4.2 / -2.2
BOARD_USER_SUMMARY decile 6 | runs 36 | sacked [3, 10, 11, 14, 16] | median 62 | on-course-yet-sacked 0 | vs-fit -7.1 | gap +4.42, met 32/130, change +0.4 / -3.9 / +0.1
BOARD_USER_SUMMARY decile 7 | runs 36 | sacked [5, 9, 10, 12, 16] | median 66 | on-course-yet-sacked 0 | vs-fit -5.5 | gap +4.75, met 33/132, change +1.8 / -4.8 / +0.2
BOARD_USER_SUMMARY decile 8 | runs 36 | sacked [0, 8, 12, 13, 17] | median 81 | on-course-yet-sacked 0 | vs-fit -4.1 | gap +3.66, met 39/132, change +3.3 / -4.5 / -0.4
BOARD_USER_SUMMARY decile 9 | runs 36 | sacked [3, 9, 11, 13, 13] | median 57 | on-course-yet-sacked 0 | vs-fit -5.7 | gap +4.26, met 32/134, change +0.7 / -3.2 / +1.1
BOARD_USER_SUMMARY decile 10 | runs 36 | sacked [1, 4, 8, 11, 14] | median 87 | on-course-yet-sacked 0 | vs-fit -6.8 | gap +4.43, met 34/145, change +1.4 / -4.9 / +0.7
BOARD_SACKED_MIDSEASON seasons 110 | in or above the target place when sacked 5 | mean league matches played 17.1 | mean position minus target +8.82 | mean vs-fit to date -10.3 | mean change from matches -11.5, other days -12.2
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

## Run b (followed-21.txt)
BOARD_AI_SUMMARY scope Followed
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 63, 0 | 0.175 | 39.0, 20.1% | +1.6
BOARD_AI_SUMMARY decile 2 | 360 | 85, 0 | 0.236 | 37.8, 23.5% | +0.4
BOARD_AI_SUMMARY decile 3 | 360 | 81, 0 | 0.225 | 39.0, 22.4% | +0.5
BOARD_AI_SUMMARY decile 4 | 360 | 85, 0 | 0.236 | 37.3, 24.5% | -0.1
BOARD_AI_SUMMARY decile 5 | 360 | 74, 0 | 0.206 | 40.4, 20.4% | +0.9
BOARD_AI_SUMMARY decile 6 | 360 | 80, 0 | 0.222 | 37.6, 25.0% | -0.5
BOARD_AI_SUMMARY decile 7 | 360 | 77, 0 | 0.214 | 38.2, 22.3% | +1.2
BOARD_AI_SUMMARY decile 8 | 360 | 79, 0 | 0.219 | 36.2, 24.3% | -1.0
BOARD_AI_SUMMARY decile 9 | 360 | 79, 0 | 0.219 | 35.2, 25.6% | -1.0
BOARD_AI_SUMMARY decile 10 | 360 | 81, 0 | 0.225 | 35.5, 29.7% | -2.1

## Totals
- Run a, sum of on-course-yet-sacked over 10 deciles: 0.
- Run a, total sacked-by-S5 (last number of each list): 142 (15+11+14+16+10+16+16+17+13+14).
- Run a AI summary (scope Everything): total board sackings 930; highest per club-season 0.300 (decile 6), lowest 0.225 (decile 1).
- Run b AI summary (scope Followed): total board sackings 784; highest 0.236 (deciles 2 and 4), lowest 0.175 (decile 1).
