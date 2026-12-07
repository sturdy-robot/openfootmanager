Cloud run board-pr6-sweep-b: DONE

- Setup: apt libs installed (exit 0); Rust 1.95.0 pinned toolchain already present; no npm used. Workspace builds.
- Step 1: sweep = origin/measure/club-ovr 7cbf785ed; merged upstream/develop cleanly; merged origin/feat/board-finance-grace (dd5f23965e, as expected). Conflicts: ai_hiring.rs (resolved `--ours`), ofm_core/src/lib.rs (module list only; kept both `board_judgement` and `board_expectations`). No others. Merge commit b7fe154bb.
- Step 2: edit a anchor count 1, edit b anchor count 1. HEAD 0e493cea3f5e148713ac8a7d2700b07b9b0253fc "measure: AI finance charge and BOARD_LAMBDA rollover drift" — 2 files changed, 21 insertions(+) (end_of_season/mod.rs +15, finances/board_pressure.rs +6). `cargo build --release -p season-harness --tests`: exit 0, 125s (2 ofm_core warnings, no errors).
- Step 3 (run from one nohup script, sequential): 
  - a lambda-none: exit 0, wall 292s, 1 passed, 0 failed
  - b lambda-0.3: exit 0, wall 276s, 1 passed, 0 failed
  - c lambda-0.4: exit 0, wall 283s, 1 passed, 0 failed
  - d finance-off: WARNING_CHARGE anchor count 1, CRITICAL_CHARGE anchor count 1; exit 0, wall 486s (includes a rebuild), 1 passed, 0 failed; `git checkout -- src-tauri` afterwards, tree clean.
- Step 4: four .txt files committed at repo root with this file (one commit, per the delivery rule).
- RUN FAILED lines: none in any run.
- Note: a Stop hook asked for untracked files to be pushed; I only pushed the result branch, per the job rules.

## lambda-none
```
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 26, 0 | 0.072 | 59.0, 10.0% | +0.4
BOARD_AI_SUMMARY decile 2 | 360 | 14, 0 | 0.039 | 60.1, 3.4% | +1.2
BOARD_AI_SUMMARY decile 3 | 360 | 40, 0 | 0.111 | 55.0, 10.5% | -0.8
BOARD_AI_SUMMARY decile 4 | 360 | 42, 0 | 0.117 | 53.8, 12.1% | -0.9
BOARD_AI_SUMMARY decile 5 | 360 | 29, 0 | 0.081 | 55.8, 10.4% | +0.6
BOARD_AI_SUMMARY decile 6 | 360 | 56, 0 | 0.156 | 53.0, 15.0% | -0.4
BOARD_AI_SUMMARY decile 7 | 360 | 36, 0 | 0.100 | 52.7, 12.5% | +0.5
BOARD_AI_SUMMARY decile 8 | 360 | 37, 0 | 0.103 | 52.3, 13.2% | -0.2
BOARD_AI_SUMMARY decile 9 | 360 | 36, 0 | 0.100 | 51.2, 10.6% | -0.2
BOARD_AI_SUMMARY decile 10 | 360 | 41, 0 | 0.114 | 48.6, 14.9% | -0.2
```

## lambda-0.3
```
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 6, 0 | 0.017 | 55.3, 9.7% | +0.9
BOARD_AI_SUMMARY decile 2 | 360 | 9, 0 | 0.025 | 56.4, 6.0% | +0.9
BOARD_AI_SUMMARY decile 3 | 360 | 12, 0 | 0.033 | 52.2, 13.6% | +0.2
BOARD_AI_SUMMARY decile 4 | 360 | 21, 0 | 0.058 | 50.9, 13.3% | -1.1
BOARD_AI_SUMMARY decile 5 | 360 | 10, 0 | 0.028 | 53.0, 11.6% | +0.4
BOARD_AI_SUMMARY decile 6 | 360 | 25, 0 | 0.069 | 49.6, 14.1% | -0.7
BOARD_AI_SUMMARY decile 7 | 360 | 12, 0 | 0.033 | 51.4, 9.7% | +0.4
BOARD_AI_SUMMARY decile 8 | 360 | 10, 0 | 0.028 | 50.5, 12.9% | -0.0
BOARD_AI_SUMMARY decile 9 | 360 | 16, 0 | 0.044 | 49.8, 12.2% | -0.2
BOARD_AI_SUMMARY decile 10 | 360 | 22, 0 | 0.061 | 48.5, 9.6% | -0.7
```

## lambda-0.4
```
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 4, 0 | 0.011 | 54.9, 8.5% | +1.2
BOARD_AI_SUMMARY decile 2 | 360 | 8, 0 | 0.022 | 54.2, 7.2% | +0.7
BOARD_AI_SUMMARY decile 3 | 360 | 12, 0 | 0.033 | 50.1, 11.5% | -0.8
BOARD_AI_SUMMARY decile 4 | 360 | 17, 0 | 0.047 | 50.0, 9.9% | -1.2
BOARD_AI_SUMMARY decile 5 | 360 | 8, 0 | 0.022 | 53.1, 7.9% | +1.0
BOARD_AI_SUMMARY decile 6 | 360 | 24, 0 | 0.067 | 49.7, 10.1% | -0.7
BOARD_AI_SUMMARY decile 7 | 360 | 8, 0 | 0.022 | 51.2, 10.6% | +0.7
BOARD_AI_SUMMARY decile 8 | 360 | 7, 0 | 0.019 | 50.0, 10.3% | -0.4
BOARD_AI_SUMMARY decile 9 | 360 | 13, 0 | 0.036 | 50.3, 7.2% | +0.0
BOARD_AI_SUMMARY decile 10 | 360 | 13, 0 | 0.036 | 48.6, 11.5% | -0.5
```

## finance-off
```
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 11, 0 | 0.031 | 60.5, 8.8% | +0.6
BOARD_AI_SUMMARY decile 2 | 360 | 10, 0 | 0.028 | 61.0, 4.9% | +1.4
BOARD_AI_SUMMARY decile 3 | 360 | 22, 0 | 0.061 | 55.8, 10.4% | -0.1
BOARD_AI_SUMMARY decile 4 | 360 | 29, 0 | 0.081 | 55.9, 8.8% | -1.0
BOARD_AI_SUMMARY decile 5 | 360 | 19, 0 | 0.053 | 57.7, 6.5% | +1.0
BOARD_AI_SUMMARY decile 6 | 360 | 32, 0 | 0.089 | 54.1, 12.6% | -1.0
BOARD_AI_SUMMARY decile 7 | 360 | 20, 0 | 0.056 | 55.0, 10.8% | +0.7
BOARD_AI_SUMMARY decile 8 | 360 | 27, 0 | 0.075 | 53.9, 9.2% | -0.7
BOARD_AI_SUMMARY decile 9 | 360 | 26, 0 | 0.072 | 53.5, 10.6% | -0.7
BOARD_AI_SUMMARY decile 10 | 360 | 25, 0 | 0.069 | 51.5, 10.7% | -0.2
```

