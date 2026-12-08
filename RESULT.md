Cloud run board-pr6-h51: DONE

**Setup:** worked. apt libs installed (exit 0); Rust 1.95.0 (rust-toolchain.toml) already present; no npm.
**Step 1:** origin/feat/board-match-judgement = 1cbdff138394f1c5a5ea95a0b83902b4655f983f (matches), checked out as local `m`, nothing merged. HEAD = 1cbdff138394f1c5a5ea95a0b83902b4655f983f. `const ROLLOVER_DRIFT: f64 = 0.3;` appears exactly once in drift.rs.
**Step 2:** origin/measure/club-ovr = 7cbf785eda2adc3bb2848d6ac930f986d2af8e3a (matches). /tmp/harness.patch = 1353 lines. `git apply --3way` exit 0, no conflicts (catchup.rs, worlds.rs, measure_board.rs). `cargo build --release -p season-harness --tests` compiled OK (8m12s). Patch was reverted for the result branch (not committed).
**Step 3a (AI only, BOARD_SKIP_USER=1, seeds 51-58):** exit 0, wall 145s, `test result: ok. 1 passed; 0 failed` (145.13s).
**Step 3b (user + AI):** exit 0, wall 2536s, `test result: ok. 1 passed; 0 failed` (2535.76s).
**Step 4:** ai-51.txt and users-51.txt committed on this branch. "RUN FAILED" lines: none in either run.

## Run a (ai-51.txt)
No BOARD_USER_SUMMARY or BOARD_SACKED_MIDSEASON lines (AI only).
```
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

## Run b (users-51.txt)
```
BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
BOARD_USER_SUMMARY decile 1 | runs 24 | sacked [2, 7, 10, 10, 12] | median 76 | on-course-yet-sacked 0 | vs-fit -8.3 | gap +5.22, met 16/83, change -2.1 / -2.7 / +0.4
BOARD_USER_SUMMARY decile 2 | runs 24 | sacked [2, 7, 8, 12, 14] | median 79 | on-course-yet-sacked 0 | vs-fit -6.1 | gap +4.50, met 24/80, change +1.6 / -5.8 / +0.4
BOARD_USER_SUMMARY decile 3 | runs 24 | sacked [3, 7, 8, 10, 11] | median 71 | on-course-yet-sacked 0 | vs-fit -5.8 | gap +4.85, met 17/82, change +2.6 / -3.6 / -1.2
BOARD_USER_SUMMARY decile 4 | runs 24 | sacked [3, 7, 8, 10, 10] | median 49 | on-course-yet-sacked 0 | vs-fit -4.9 | gap +4.93, met 22/84, change +3.2 / -5.0 / -1.1
BOARD_USER_SUMMARY decile 5 | runs 24 | sacked [1, 7, 7, 9, 12] | median 71 | on-course-yet-sacked 0 | vs-fit -5.8 | gap +4.61, met 19/84, change +3.5 / -2.8 / -2.6
BOARD_USER_SUMMARY decile 6 | runs 24 | sacked [0, 3, 6, 8, 10] | median 114 | on-course-yet-sacked 0 | vs-fit -4.7 | gap +3.43, met 25/94, change +2.1 / -5.7 / +0.7
BOARD_USER_SUMMARY decile 7 | runs 24 | sacked [1, 3, 8, 9, 11] | median 101 | on-course-yet-sacked 0 | vs-fit -5.8 | gap +4.78, met 18/93, change +2.3 / -5.8 / -0.6
BOARD_USER_SUMMARY decile 8 | runs 24 | sacked [2, 7, 10, 10, 11] | median 75 | on-course-yet-sacked 0 | vs-fit -4.4 | gap +3.84, met 25/81, change +4.0 / -3.6 / -2.4
BOARD_USER_SUMMARY decile 9 | runs 24 | sacked [0, 6, 9, 11, 12] | median 91 | on-course-yet-sacked 0 | vs-fit -6.2 | gap +4.12, met 19/84, change +1.8 / -3.9 / -0.4
BOARD_USER_SUMMARY decile 10 | runs 24 | sacked [2, 6, 9, 13, 15] | median 114 | on-course-yet-sacked 0 | vs-fit -6.7 | gap +5.25, met 13/79, change -0.1 / -4.3 / -0.2
BOARD_SACKED_MIDSEASON seasons 95 | in or above the target place when sacked 8 | mean league matches played 19.0 | mean position minus target +7.69 | mean vs-fit to date -10.9 | mean change from matches -13.5, other days -11.5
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

## Sums
- Run b, on-course-yet-sacked over the 10 deciles: **0**.
- Run b, sacked by S5 total (12+14+11+10+12+10+11+11+12+15): **118** (of 240 runs).
- Run a AI summary: total board sackings **610** (79+64+48+54+67+44+61+66+65+62); highest decile 1 at 0.329 per club-season, lowest decile 6 at 0.183.
- Run b AI summary: identical to run a: total **610**; highest decile 1 at 0.329, lowest decile 6 at 0.183.
