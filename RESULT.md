Cloud run board-pr6-h51b: DONE

## Steps
- Setup: apt libs installed (exit 0); Rust 1.95.0 from rust-toolchain.toml installed; no npm used. Worked.
- Step 1: HEAD of local branch `m` = 83f3388b0c57168bdf1d55b3f16d19a6c126f28f (origin/feat/board-match-judgement, as expected). `const ROLLOVER_DRIFT: f64 = 0.3;` appears exactly once in drift.rs. Nothing merged.
- Step 2: origin/measure/club-ovr = 7cbf785eda2adc3bb2848d6ac930f986d2af8e3a. /tmp/harness.patch = 1353 lines. `git apply --3way` exit 0, no conflicts. `cargo build --release -p season-harness --tests` exit 0 (10m40s).
- Step 3a (followed, AI only): exit 0, wall 147s; `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 147.16s`
- Step 3b (user and AI): exit 0, wall 3062s; `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3061.11s`
- Step 4: followed-51.txt and users-51.txt committed at repo root.
- "RUN FAILED" lines: none in either run.

## Run a (followed-51.txt)
```
BOARD_AI_SUMMARY scope Followed
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 240 | 70, 0 | 0.292 | 37.4, 26.5% | +0.6
BOARD_AI_SUMMARY decile 2 | 240 | 50, 0 | 0.208 | 37.6, 21.8% | +1.2
BOARD_AI_SUMMARY decile 3 | 240 | 39, 0 | 0.163 | 36.3, 25.9% | +0.9
BOARD_AI_SUMMARY decile 4 | 240 | 52, 0 | 0.217 | 40.7, 17.6% | +0.8
BOARD_AI_SUMMARY decile 5 | 240 | 60, 0 | 0.250 | 37.1, 23.3% | -1.0
BOARD_AI_SUMMARY decile 6 | 240 | 48, 0 | 0.200 | 36.2, 24.1% | +0.3
BOARD_AI_SUMMARY decile 7 | 240 | 50, 0 | 0.208 | 37.4, 20.4% | -1.4
BOARD_AI_SUMMARY decile 8 | 240 | 53, 0 | 0.221 | 38.4, 22.1% | -0.1
BOARD_AI_SUMMARY decile 9 | 240 | 44, 0 | 0.183 | 38.7, 23.4% | -0.0
BOARD_AI_SUMMARY decile 10 | 240 | 54, 0 | 0.225 | 38.5, 20.9% | -1.3
```

## Run b (users-51.txt)
```
BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
BOARD_USER_SUMMARY decile 1 | runs 24 | sacked [2, 7, 10, 13, 15] | median 76 | on-course-yet-sacked 0 | vs-fit -8.2 | gap +4.93, met 15/76, change -2.1 / -3.2 / +0.5
BOARD_USER_SUMMARY decile 2 | runs 24 | sacked [2, 8, 10, 12, 13] | median 76 | on-course-yet-sacked 0 | vs-fit -5.6 | gap +4.32, met 23/78, change +1.8 / -5.7 / +0.4
BOARD_USER_SUMMARY decile 3 | runs 24 | sacked [3, 7, 8, 9, 11] | median 71 | on-course-yet-sacked 0 | vs-fit -5.2 | gap +4.63, met 19/83, change +3.2 / -3.8 / -0.9
BOARD_USER_SUMMARY decile 4 | runs 24 | sacked [3, 7, 8, 9, 12] | median 67 | on-course-yet-sacked 0 | vs-fit -5.1 | gap +4.99, met 19/83, change +2.9 / -4.9 / -1.4
BOARD_USER_SUMMARY decile 5 | runs 24 | sacked [1, 7, 7, 9, 12] | median 71 | on-course-yet-sacked 0 | vs-fit -7.4 | gap +4.83, met 18/86, change +2.7 / -2.7 / -2.0
BOARD_USER_SUMMARY decile 6 | runs 24 | sacked [0, 3, 4, 8, 10] | median 115 | on-course-yet-sacked 0 | vs-fit -3.7 | gap +3.37, met 27/95, change +3.2 / -5.8 / +0.9
BOARD_USER_SUMMARY decile 7 | runs 24 | sacked [1, 3, 7, 10, 10] | median 103 | on-course-yet-sacked 0 | vs-fit -5.2 | gap +4.66, met 18/90, change +2.8 / -5.4 / -0.1
BOARD_USER_SUMMARY decile 8 | runs 24 | sacked [2, 6, 9, 9, 11] | median 76 | on-course-yet-sacked 0 | vs-fit -4.0 | gap +3.61, met 29/85, change +4.4 / -3.6 / -2.0
BOARD_USER_SUMMARY decile 9 | runs 24 | sacked [0, 6, 10, 11, 12] | median 81 | on-course-yet-sacked 0 | vs-fit -6.6 | gap +4.24, met 21/83, change +1.0 / -3.8 / -0.1
BOARD_USER_SUMMARY decile 10 | runs 24 | sacked [2, 7, 11, 14, 15] | median 85 | on-course-yet-sacked 0 | vs-fit -6.8 | gap +5.34, met 14/73, change +0.3 / -4.0 / -0.1
BOARD_SACKED_MIDSEASON seasons 103 | in or above the target place when sacked 8 | mean league matches played 18.9 | mean position minus target +7.95 | mean vs-fit to date -10.5 | mean change from matches -13.1, other days -11.6
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 240 | 79, 0 | 0.329 | 37.9, 26.2% | -0.2
BOARD_AI_SUMMARY decile 2 | 240 | 64, 0 | 0.267 | 41.5, 24.7% | -0.1
BOARD_AI_SUMMARY decile 3 | 240 | 48, 0 | 0.200 | 40.3, 21.0% | +0.7
BOARD_AI_SUMMARY decile 4 | 240 | 54, 0 | 0.225 | 42.6, 23.3% | +1.8
BOARD_AI_SUMMARY decile 5 | 240 | 67, 0 | 0.279 | 42.7, 21.5% | -0.8
BOARD_AI_SUMMARY decile 6 | 240 | 44, 0 | 0.183 | 42.4, 20.1% | +1.3
BOARD_AI_SUMMARY decile 7 | 240 | 61, 0 | 0.254 | 39.9, 24.8% | -0.7
BOARD_AI_SUMMARY decile 8 | 240 | 66, 0 | 0.275 | 40.3, 23.0% | -0.1
BOARD_AI_SUMMARY decile 9 | 240 | 65, 0 | 0.271 | 41.9, 25.5% | -0.7
BOARD_AI_SUMMARY decile 10 | 240 | 62, 0 | 0.258 | 40.0, 23.0% | -1.3
```

## Totals
- Run b, on-course-yet-sacked summed over the 10 deciles: 0.
- Run b, sacked-by-S5 total (last number of each list): 15+13+11+12+12+10+10+11+12+15 = 121.
- Run a AI summary: total board sackings 520. Highest decile: 0.292 per club-season (decile 1). Lowest: 0.163 (decile 3).
- Run b AI summary: total board sackings 610. Highest decile: 0.329 per club-season (decile 1). Lowest: 0.183 (decile 6).
