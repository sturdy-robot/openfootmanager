Cloud run board-followed-1509: DONE

**Setup:** worked (apt GTK/webkit libs installed; Rust 1.95.0 from rust-toolchain.toml already present).

**1. Sources:** `feat/board-expected-points` = 3bb9ddef28674a995826cadf1d3c67433fac5e17 (fetched from origin, the fork). `git merge --no-edit upstream/develop` (b8f6848d) merged cleanly, no conflicts. Merged HEAD: 4e0040808ff37b2bf3ca87baaa1ec6fcd664acdc. Test ran on this merged tree.

**2.** `BOARD_SEEDS=2 BOARD_AI_SCOPE=followed cargo test --release -p season-harness --test measure_board -- --ignored --nocapture`
- Exit code 0; `test result: ok. 1 passed; 0 failed`, test finished in 303.66s. Wall time (incl. compile) real 8m9.589s.
- Output header confirms `BOARD_AI_SUMMARY scope Followed`.

**3.** board-followed.txt (untrimmed) committed at repo root.

**4. Counts**
- (a) BOARD_AI_DEPARTURE lines: 274
- (b) BOARD_CLUB_SEASON lines: England First Division 200; England Second Division 200; Portugal League 200
- (c) RUN FAILED lines: 0

BOARD_AI_SUMMARY lines, verbatim:
```
BOARD_AI_SUMMARY scope Followed
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 60 | 27, 0 | 0.450 | 49.9, 1.8% | -0.1
BOARD_AI_SUMMARY decile 2 | 60 | 31, 1 | 0.517 | 50.6, 0.0% | +1.2
BOARD_AI_SUMMARY decile 3 | 60 | 17, 1 | 0.283 | 51.5, 1.8% | -0.3
BOARD_AI_SUMMARY decile 4 | 60 | 20, 0 | 0.333 | 50.5, 6.7% | +0.3
BOARD_AI_SUMMARY decile 5 | 60 | 26, 1 | 0.433 | 50.1, 5.0% | +2.1
BOARD_AI_SUMMARY decile 6 | 60 | 33, 1 | 0.550 | 47.5, 6.7% | +0.1
BOARD_AI_SUMMARY decile 7 | 60 | 30, 1 | 0.500 | 51.2, 5.1% | -1.0
BOARD_AI_SUMMARY decile 8 | 60 | 24, 1 | 0.400 | 49.9, 5.0% | +0.2
BOARD_AI_SUMMARY decile 9 | 60 | 23, 3 | 0.383 | 48.3, 3.4% | -1.7
BOARD_AI_SUMMARY decile 10 | 60 | 31, 3 | 0.517 | 48.3, 7.0% | -0.8
```
