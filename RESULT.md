Cloud run board-pr4-after1: DONE

- Setup: apt libs installed, Rust 1.95.0 auto-installed via rust-toolchain.toml, `npm ci` ran. Worked.
- Clone: used the existing fork checkout (origin = sturdy-robot/openfootmanager); added upstream, fetched both.
- BEFORE: measure/club-ovr 91e55eb16 → `before`; merged upstream/develop (ab8d56ef8) clean; merged origin/feat/board-state (6655ceb6b021ee1a92522e422eb9e1f8eb0f0c93). Conflict only in ofm_core/src/lib.rs module list (`mod board_judgement;` vs `pub(crate) mod board_expectations;`); kept both lines, no other conflicts. HEAD cbf673236527611a0789f59249238b67459fee99.
- AFTER: worktree branch `after` from before; merged origin/feat/board-harness-fit at 19dc24807afee6b57c32684a074f914572d7258c, no conflicts (`pub mod club_rating;` present). HEAD 072a019be8ee0c34477adc9d515a649dc70ac6f5.
- Runs: `BOARD_SEEDS=4 cargo test --release -p season-harness --test measure_board -- --ignored --nocapture`, one after the other. Deviation: the tool caps foreground at 10 min, so each ran under nohup in the background (same command, tee'd).
  - before: exit 0, wall 1190s (test finished in 936.89s), 1 passed; 0 failed
  - after: exit 0, wall 1157s (test finished in 937.66s), 1 passed; 0 failed
- Compare: b.txt 41062 lines, a.txt 41062 lines, differing lines (`grep -c '^[<>]'`) = 0. diff.txt is empty.

IDENTICAL

Diff (first 60 lines): none.

RUN FAILED lines: none.

## BOARD_USER_SUMMARY / BOARD_AI_SUMMARY (identical in both runs; before shown, after verified equal)
```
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

After-run summary lines match before byte-for-byte: yes
