Cloud run board-pr6-followed: DONE

- Setup: apt libs installed (exit 0); Rust 1.95.0 (rust-toolchain.toml) present; no npm. Workspace builds.
- Merges (local branch `sweep`): origin/measure/club-ovr 7cbf785eda2adc3bb2848d6ac930f986d2af8e3a, then upstream/develop (clean), then dd5f23965e509aa96a50b2a8c101e6f788b9453d. NOTE: origin/feat/board-finance-grace tip is now 0376e59e45dc5e3a3edab5e729dfeeca7883b247 (one extra commit, "perf(finances): read every club's league position once for the weekly board charge"); I merged the pinned dd5f239 as expected, not the tip.
- Conflicts: ai_hiring.rs resolved with `--ours`; lib.rs module list kept both `mod board_judgement;` and `pub(crate) mod board_expectations;`. No others. Merge commit fe2b4f2cc.
- Edits: board_pressure.rs anchor matched 1x; end_of_season/mod.rs anchor matched 1x. Committed as HEAD 7112be3ae (2 files, +21): end_of_season/mod.rs 15, finances/board_pressure.rs 6.
- `cargo build --release -p season-harness --tests`: exit 0, 9m53s (warning: unused import `charged_this_season`).
- Runs (each exit 0, 1 passed; run sequentially from nohup script; wall time):
  - every-0.1: 234s
  - every-0.2: 226s
  - followed-none: 193s
  - followed-0.1: 193s
  - followed-0.2: 198s
  - followed-0.3: 200s
- "RUN FAILED" lines: none.

## BOARD_AI_SUMMARY lines

### every-0.1
```
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 15, 0 | 0.042 | 58.1, 10.3% | +0.8
BOARD_AI_SUMMARY decile 2 | 360 | 12, 0 | 0.033 | 58.7, 7.4% | +1.0
BOARD_AI_SUMMARY decile 3 | 360 | 25, 0 | 0.069 | 54.5, 9.9% | +0.1
BOARD_AI_SUMMARY decile 4 | 360 | 37, 0 | 0.103 | 53.5, 10.2% | -0.5
BOARD_AI_SUMMARY decile 5 | 360 | 24, 0 | 0.067 | 54.0, 8.2% | +0.4
BOARD_AI_SUMMARY decile 6 | 360 | 38, 0 | 0.106 | 50.8, 14.9% | -0.8
BOARD_AI_SUMMARY decile 7 | 360 | 31, 0 | 0.086 | 52.5, 11.4% | +0.3
BOARD_AI_SUMMARY decile 8 | 360 | 25, 0 | 0.069 | 49.7, 13.1% | -0.8
BOARD_AI_SUMMARY decile 9 | 360 | 25, 0 | 0.069 | 50.8, 11.7% | -0.2
BOARD_AI_SUMMARY decile 10 | 360 | 37, 0 | 0.103 | 48.6, 12.7% | -0.3
```

### every-0.2
```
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

### followed-none
```
BOARD_AI_SUMMARY scope Followed
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 5, 0 | 0.014 | 56.3, 1.8% | +1.7
BOARD_AI_SUMMARY decile 2 | 360 | 4, 0 | 0.011 | 53.8, 4.3% | +0.5
BOARD_AI_SUMMARY decile 3 | 360 | 14, 0 | 0.039 | 52.2, 6.2% | +0.3
BOARD_AI_SUMMARY decile 4 | 360 | 5, 0 | 0.014 | 50.8, 6.8% | -0.2
BOARD_AI_SUMMARY decile 5 | 360 | 7, 0 | 0.019 | 52.4, 6.8% | +0.8
BOARD_AI_SUMMARY decile 6 | 360 | 5, 0 | 0.014 | 50.5, 7.5% | -0.0
BOARD_AI_SUMMARY decile 7 | 360 | 11, 0 | 0.031 | 50.2, 6.4% | +0.7
BOARD_AI_SUMMARY decile 8 | 360 | 12, 0 | 0.033 | 47.4, 7.1% | -1.1
BOARD_AI_SUMMARY decile 9 | 360 | 11, 0 | 0.031 | 47.7, 9.7% | -1.1
BOARD_AI_SUMMARY decile 10 | 360 | 15, 0 | 0.042 | 48.1, 10.5% | -1.7
```

### followed-0.1
```
BOARD_AI_SUMMARY scope Followed
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 4, 0 | 0.011 | 55.5, 1.2% | +1.1
BOARD_AI_SUMMARY decile 2 | 360 | 3, 0 | 0.008 | 53.5, 2.0% | +0.7
BOARD_AI_SUMMARY decile 3 | 360 | 13, 0 | 0.036 | 52.6, 3.9% | +0.5
BOARD_AI_SUMMARY decile 4 | 360 | 4, 0 | 0.011 | 50.8, 3.9% | +0.0
BOARD_AI_SUMMARY decile 5 | 360 | 4, 0 | 0.011 | 52.1, 4.8% | +0.8
BOARD_AI_SUMMARY decile 6 | 360 | 6, 0 | 0.017 | 50.5, 4.5% | -0.3
BOARD_AI_SUMMARY decile 7 | 360 | 6, 0 | 0.017 | 51.5, 4.7% | +1.4
BOARD_AI_SUMMARY decile 8 | 360 | 10, 0 | 0.028 | 47.3, 6.6% | -1.1
BOARD_AI_SUMMARY decile 9 | 360 | 10, 0 | 0.028 | 47.6, 6.9% | -1.5
BOARD_AI_SUMMARY decile 10 | 360 | 14, 0 | 0.039 | 48.0, 7.1% | -1.6
```

### followed-0.2
```
BOARD_AI_SUMMARY scope Followed
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 3, 0 | 0.008 | 55.1, 1.5% | +1.4
BOARD_AI_SUMMARY decile 2 | 360 | 0, 0 | 0.000 | 52.5, 3.7% | +0.8
BOARD_AI_SUMMARY decile 3 | 360 | 11, 0 | 0.031 | 51.6, 5.1% | +0.1
BOARD_AI_SUMMARY decile 4 | 360 | 6, 0 | 0.017 | 51.0, 2.0% | -0.1
BOARD_AI_SUMMARY decile 5 | 360 | 4, 0 | 0.011 | 52.9, 2.3% | +1.4
BOARD_AI_SUMMARY decile 6 | 360 | 5, 0 | 0.014 | 50.1, 3.9% | -0.4
BOARD_AI_SUMMARY decile 7 | 360 | 2, 0 | 0.006 | 50.7, 4.7% | +1.1
BOARD_AI_SUMMARY decile 8 | 360 | 5, 0 | 0.014 | 47.7, 6.0% | -1.0
BOARD_AI_SUMMARY decile 9 | 360 | 6, 0 | 0.017 | 47.8, 5.6% | -1.4
BOARD_AI_SUMMARY decile 10 | 360 | 10, 0 | 0.028 | 47.6, 6.2% | -2.0
```

### followed-0.3
```
BOARD_AI_SUMMARY scope Followed
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 0, 0 | 0.000 | 54.0, 3.2% | +1.3
BOARD_AI_SUMMARY decile 2 | 360 | 0, 0 | 0.000 | 52.1, 3.4% | +0.7
BOARD_AI_SUMMARY decile 3 | 360 | 8, 0 | 0.022 | 51.6, 3.4% | +0.5
BOARD_AI_SUMMARY decile 4 | 360 | 3, 0 | 0.008 | 50.1, 3.1% | -0.3
BOARD_AI_SUMMARY decile 5 | 360 | 0, 0 | 0.000 | 52.0, 2.5% | +1.2
BOARD_AI_SUMMARY decile 6 | 360 | 4, 0 | 0.011 | 50.1, 3.1% | -0.3
BOARD_AI_SUMMARY decile 7 | 360 | 3, 0 | 0.008 | 51.3, 3.3% | +1.1
BOARD_AI_SUMMARY decile 8 | 360 | 4, 0 | 0.011 | 47.8, 4.0% | -1.0
BOARD_AI_SUMMARY decile 9 | 360 | 4, 0 | 0.011 | 48.2, 4.4% | -1.1
BOARD_AI_SUMMARY decile 10 | 360 | 9, 0 | 0.025 | 48.1, 5.4% | -1.9
```
