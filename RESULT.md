Cloud run board-pr6-split: DONE

- Setup: apt libs installed (exit 0); Rust 1.95.0 via rust-toolchain.toml auto-installed; no npm.
- Step 1: /tmp/harness.patch = 1353 lines; origin/measure/club-ovr = 7cbf785eda2adc3bb2848d6ac930f986d2af8e3a.
- Tree D: upstream/develop, HEAD 88900a9fe06b3ee218f100e2cdae2f9ba6350381; `git apply --3way` exit 0 (clean; measure_board.rs added).
- Tree P: dd5f23965e509aa96a50b2a8c101e6f788b9453d + merge of upstream/develop, HEAD 728aa80e106068994233c0befae76096cbd937f4; apply exit 0; each const matched exactly once; now WARNING_CHARGE = 0, CRITICAL_CHARGE = 0.
- Run develop-alone: exit 0, wall 432s (incl. build), test finished in 230.55s, 1 passed.
- Run pr5-finance-off: exit 0, wall 420s (incl. build), test finished in 226.91s, 1 passed.
- No RUN FAILED lines in either run.
- Both BOARD_AI_SUMMARY blocks are identical, line for line.

## develop-alone
```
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

## pr5-finance-off
```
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
