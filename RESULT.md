Cloud run board-pr6-baseline: DONE

Setup: apt libs installed (exit 0); Rust 1.95.0 (rust-toolchain.toml) installed; no npm.
1. Checked out feat/board-finance-grace dd5f23965e509aa96a50b2a8c101e6f788b9453d as `base`, merged upstream/develop cleanly. HEAD: 34f26f0bcd709946c4879f73393349850f5e626d
2. harness.patch from origin/measure/club-ovr (7cbf785eda2adc3bb2848d6ac930f986d2af8e3a), `git apply --3way` exit 0, no conflicts. `git status --short`:
   M  src-tauri/crates/ofm_core/src/catchup.rs
   M  src-tauri/crates/season-harness/src/worlds.rs
   A  src-tauri/crates/season-harness/tests/measure_board.rs
   ?? harness.patch
   `cargo build --release -p season-harness --tests`: exit 0, 8m 01s.
3. `BOARD_SEED_FIRST=21 BOARD_SEEDS=12 cargo test --release -p season-harness --test measure_board -- --ignored --nocapture`: exit 0, wall 1482s. "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1482.04s". No "RUN FAILED" lines.
4. baseline.txt committed at repo root (separate commit).
5. Summary lines (verbatim):

```
BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
BOARD_USER_SUMMARY decile 1 | runs 36 | sacked [8, 17, 26, 32, 33] | median 76 | on-course-yet-sacked 0 | vs-fit +2.5 | gap +1.48, met 26/67, change -7.7 / -3.6 / +3.6
BOARD_USER_SUMMARY decile 2 | runs 36 | sacked [5, 13, 24, 30, 34] | median 81 | on-course-yet-sacked 2 | vs-fit +2.4 | gap +1.49, met 37/74, change -6.6 / -4.1 / +4.8
BOARD_USER_SUMMARY decile 3 | runs 36 | sacked [5, 14, 27, 30, 33] | median 82 | on-course-yet-sacked 1 | vs-fit +4.1 | gap +0.62, met 41/71, change -6.6 / -4.3 / +6.1
BOARD_USER_SUMMARY decile 4 | runs 36 | sacked [10, 19, 28, 34, 35] | median 51 | on-course-yet-sacked 2 | vs-fit +4.2 | gap +0.82, met 29/55, change -8.3 / -4.9 / +5.7
BOARD_USER_SUMMARY decile 5 | runs 36 | sacked [5, 14, 24, 32, 35] | median 79 | on-course-yet-sacked 0 | vs-fit +3.6 | gap +0.92, met 34/71, change -9.9 / -4.3 / +5.1
BOARD_USER_SUMMARY decile 6 | runs 36 | sacked [18, 24, 29, 35, 35] | median 37 | on-course-yet-sacked 2 | vs-fit +4.0 | gap +0.23, met 23/40, change -12.8 / -3.0 / +7.8
BOARD_USER_SUMMARY decile 7 | runs 36 | sacked [16, 27, 32, 35, 35] | median 38 | on-course-yet-sacked 0 | vs-fit +4.3 | gap +1.92, met 17/39, change -14.5 / -5.6 / +5.0
BOARD_USER_SUMMARY decile 8 | runs 36 | sacked [19, 26, 33, 34, 34] | median 33 | on-course-yet-sacked 0 | vs-fit +2.9 | gap +0.24, met 19/34, change -15.0 / -2.4 / +7.4
BOARD_USER_SUMMARY decile 9 | runs 36 | sacked [24, 33, 35, 36, 36] | median 31 | on-course-yet-sacked 2 | vs-fit +9.0 | gap -1.71, met 11/17, change -17.9 / -2.6 / +10.3
BOARD_USER_SUMMARY decile 10 | runs 36 | sacked [22, 31, 34, 35, 36] | median 30 | on-course-yet-sacked 2 | vs-fit +5.3 | gap -0.46, met 15/24, change -18.4 / -3.9 / +8.3
BOARD_SACKED_MIDSEASON seasons 333 | in or above the target place when sacked 18 | mean league matches played 18.6 | mean position minus target +7.84 | mean vs-fit to date -7.4 | mean change from matches -26.5, other days -4.3
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 461, 0 | 1.281 | 47.5, 10.4% | +1.1
BOARD_AI_SUMMARY decile 2 | 360 | 449, 0 | 1.247 | 47.2, 10.8% | +1.0
BOARD_AI_SUMMARY decile 3 | 360 | 476, 0 | 1.322 | 45.6, 12.4% | +0.7
BOARD_AI_SUMMARY decile 4 | 360 | 566, 0 | 1.572 | 45.6, 14.7% | -0.4
BOARD_AI_SUMMARY decile 5 | 360 | 501, 0 | 1.392 | 45.3, 11.1% | +1.8
BOARD_AI_SUMMARY decile 6 | 360 | 689, 0 | 1.914 | 43.7, 13.4% | -1.2
BOARD_AI_SUMMARY decile 7 | 360 | 616, 0 | 1.711 | 44.2, 14.2% | +0.2
BOARD_AI_SUMMARY decile 8 | 360 | 653, 0 | 1.814 | 43.1, 13.3% | -1.3
BOARD_AI_SUMMARY decile 9 | 360 | 691, 0 | 1.919 | 41.2, 16.3% | -0.7
BOARD_AI_SUMMARY decile 10 | 360 | 746, 0 | 2.072 | 42.1, 15.5% | -1.2
```
