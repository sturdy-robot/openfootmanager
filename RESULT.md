Cloud run board-pr6-devuser: DONE

- Setup: apt libs installed (exit 0); Rust 1.95.0 from rust-toolchain.toml auto-installed; no npm.
- upstream/develop HEAD (branch `dev`): 88900a9fe Merge pull request #1556 from sturdy-robot/feat/updater-check. origin/measure/club-ovr = 7cbf785eda2adc3bb2848d6ac930f986d2af8e3a (as expected).
- Harness patch (measure_board.rs, worlds.rs, catchup.rs; 1353 lines): `git apply --3way` exit 0, clean. Kept uncommitted/unpushed.
- `BOARD_SEED_FIRST=21 BOARD_SEEDS=12 cargo test --release -p season-harness --test measure_board -- --ignored --nocapture`: exit 0, wall 1615s. `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1429.06s`.
- "RUN FAILED" lines: none.
- develop-full.txt (127034 lines) committed at repo root.

```
BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
BOARD_USER_SUMMARY decile 1 | runs 36 | sacked [14, 25, 29, 32, 35] | median 42 | on-course-yet-sacked 3 | vs-fit +4.8 | gap +0.83, met 23/46, change -6.2 / -1.2 / +5.7
BOARD_USER_SUMMARY decile 2 | runs 36 | sacked [8, 23, 28, 32, 34] | median 58 | on-course-yet-sacked 5 | vs-fit +4.0 | gap +1.24, met 24/55, change -7.0 / -2.3 / +5.1
BOARD_USER_SUMMARY decile 3 | runs 36 | sacked [11, 19, 28, 33, 36] | median 60 | on-course-yet-sacked 4 | vs-fit +4.1 | gap +1.07, met 24/55, change -7.1 / -3.0 / +6.5
BOARD_USER_SUMMARY decile 4 | runs 36 | sacked [15, 26, 31, 35, 36] | median 38 | on-course-yet-sacked 6 | vs-fit +6.1 | gap +0.71, met 18/38, change -8.0 / -2.9 / +6.1
BOARD_USER_SUMMARY decile 5 | runs 36 | sacked [9, 19, 27, 31, 36] | median 76 | on-course-yet-sacked 1 | vs-fit +4.9 | gap +0.00, met 33/60, change -7.9 / -3.9 / +7.7
BOARD_USER_SUMMARY decile 6 | runs 36 | sacked [18, 27, 32, 34, 36] | median 38 | on-course-yet-sacked 5 | vs-fit +4.3 | gap +0.27, met 18/33, change -13.3 / -1.3 / +8.6
BOARD_USER_SUMMARY decile 7 | runs 36 | sacked [23, 32, 35, 36, 36] | median 34 | on-course-yet-sacked 4 | vs-fit +5.8 | gap +1.50, met 11/22, change -15.7 / -3.1 / +6.4
BOARD_USER_SUMMARY decile 8 | runs 36 | sacked [21, 28, 32, 33, 35] | median 28 | on-course-yet-sacked 2 | vs-fit +5.1 | gap -0.19, met 19/32, change -12.9 / -2.1 / +8.4
BOARD_USER_SUMMARY decile 9 | runs 36 | sacked [26, 33, 34, 36, 36] | median 28 | on-course-yet-sacked 5 | vs-fit +7.7 | gap -0.62, met 11/16, change -20.9 / -0.5 / +11.2
BOARD_USER_SUMMARY decile 10 | runs 36 | sacked [28, 34, 35, 35, 36] | median 27 | on-course-yet-sacked 5 | vs-fit +4.6 | gap -1.25, met 8/12, change -20.0 / -1.2 / +11.7
BOARD_SACKED_MIDSEASON seasons 344 | in or above the target place when sacked 46 | mean league matches played 19.2 | mean position minus target +6.79 | mean vs-fit to date -6.2 | mean change from matches -27.6, other days -9.2
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 320, 0 | 0.889 | 50.2, 10.6% | +0.3
BOARD_AI_SUMMARY decile 2 | 360 | 312, 0 | 0.867 | 51.7, 8.7% | +0.9
BOARD_AI_SUMMARY decile 3 | 360 | 355, 0 | 0.986 | 50.5, 7.4% | -0.2
BOARD_AI_SUMMARY decile 4 | 360 | 413, 0 | 1.147 | 49.5, 7.8% | -0.1
BOARD_AI_SUMMARY decile 5 | 360 | 347, 0 | 0.964 | 50.5, 9.4% | +1.7
BOARD_AI_SUMMARY decile 6 | 360 | 513, 0 | 1.425 | 47.4, 10.7% | -0.5
BOARD_AI_SUMMARY decile 7 | 360 | 463, 0 | 1.286 | 49.3, 9.8% | +0.7
BOARD_AI_SUMMARY decile 8 | 360 | 503, 0 | 1.397 | 47.2, 13.7% | -0.8
BOARD_AI_SUMMARY decile 9 | 360 | 541, 0 | 1.503 | 45.9, 12.5% | -1.0
BOARD_AI_SUMMARY decile 10 | 360 | 568, 0 | 1.578 | 46.3, 13.3% | -1.0
```
