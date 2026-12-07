Cloud run board-pr6-sweep-c: DONE

- Setup: apt libs installed (exit 0); Rust 1.95.0 from rust-toolchain.toml installed; no npm.
- Step 1: sweep = 7cbf785 + merge upstream/develop (clean) + merge origin/feat/board-finance-grace (dd5f239). Conflicts: ai_hiring.rs resolved `--ours`; lib.rs module list kept both `mod board_judgement;` and `pub(crate) mod board_expectations;`. Merge commit eaa3ac57f.
- Step 2: anchor counts: board_pressure.rs 1, end_of_season/mod.rs 1. HEAD 5a40232a1 "measure: AI finance charge and BOARD_LAMBDA rollover drift": end_of_season/mod.rs +15, board_pressure.rs +6 (2 files, 21 insertions). `cargo build --release -p season-harness --tests`: exit 0, 8m15s.
- Step 3 (one nohup script, sequential): λ0.5 exit 0, wall 217s (test 216.88s); λ0.6 exit 0, wall 218s (217.34s); λ0.75 exit 0, wall 229s (229.46s). Each: 1 passed; 0 failed. No "RUN FAILED" lines in any run.
- Step 4: lambda-0.5.txt, lambda-0.6.txt, lambda-0.75.txt committed at repo root (cloud-run/board-pr6-sweep-c, based on ae5e94e). The sweep tree commits are not on this branch.

Columns: decile | club-seasons | mid-season sackings, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit

## λ=0.5
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 5, 0 | 0.014 | 54.1, 6.5% | +1.0
BOARD_AI_SUMMARY decile 2 | 360 | 3, 0 | 0.008 | 54.2, 6.0% | +1.1
BOARD_AI_SUMMARY decile 3 | 360 | 6, 0 | 0.017 | 51.4, 8.5% | +0.3
BOARD_AI_SUMMARY decile 4 | 360 | 12, 0 | 0.033 | 50.1, 10.2% | -0.9
BOARD_AI_SUMMARY decile 5 | 360 | 6, 0 | 0.017 | 52.5, 6.2% | +0.8
BOARD_AI_SUMMARY decile 6 | 360 | 16, 0 | 0.044 | 49.1, 10.1% | -0.8
BOARD_AI_SUMMARY decile 7 | 360 | 10, 0 | 0.028 | 51.9, 7.5% | +0.9
BOARD_AI_SUMMARY decile 8 | 360 | 9, 0 | 0.025 | 49.3, 10.4% | -1.1
BOARD_AI_SUMMARY decile 9 | 360 | 7, 0 | 0.019 | 49.0, 8.9% | -0.6
BOARD_AI_SUMMARY decile 10 | 360 | 10, 0 | 0.028 | 48.7, 11.3% | -0.5

## λ=0.6
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 7, 0 | 0.019 | 53.0, 7.1% | +0.7
BOARD_AI_SUMMARY decile 2 | 360 | 6, 0 | 0.017 | 52.8, 8.0% | +0.3
BOARD_AI_SUMMARY decile 3 | 360 | 6, 0 | 0.017 | 50.1, 11.5% | -0.8
BOARD_AI_SUMMARY decile 4 | 360 | 8, 0 | 0.022 | 50.9, 7.0% | +0.0
BOARD_AI_SUMMARY decile 5 | 360 | 7, 0 | 0.019 | 52.5, 6.5% | +0.8
BOARD_AI_SUMMARY decile 6 | 360 | 15, 0 | 0.042 | 49.5, 10.6% | -0.3
BOARD_AI_SUMMARY decile 7 | 360 | 7, 0 | 0.019 | 50.6, 8.1% | +0.5
BOARD_AI_SUMMARY decile 8 | 360 | 2, 0 | 0.006 | 48.8, 8.9% | -0.6
BOARD_AI_SUMMARY decile 9 | 360 | 7, 0 | 0.019 | 49.5, 6.9% | +0.1
BOARD_AI_SUMMARY decile 10 | 360 | 7, 0 | 0.019 | 48.3, 10.1% | -0.7

## λ=0.75
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 5, 0 | 0.014 | 52.4, 8.3% | +1.0
BOARD_AI_SUMMARY decile 2 | 360 | 2, 0 | 0.006 | 51.5, 6.6% | +0.4
BOARD_AI_SUMMARY decile 3 | 360 | 5, 0 | 0.014 | 50.7, 7.9% | -0.3
BOARD_AI_SUMMARY decile 4 | 360 | 7, 0 | 0.019 | 50.3, 7.6% | -0.4
BOARD_AI_SUMMARY decile 5 | 360 | 1, 0 | 0.003 | 50.4, 7.3% | +0.1
BOARD_AI_SUMMARY decile 6 | 360 | 11, 0 | 0.031 | 48.5, 10.7% | -0.8
BOARD_AI_SUMMARY decile 7 | 360 | 3, 0 | 0.008 | 51.7, 6.7% | +1.2
BOARD_AI_SUMMARY decile 8 | 360 | 1, 0 | 0.003 | 49.2, 7.4% | -0.7
BOARD_AI_SUMMARY decile 9 | 360 | 6, 0 | 0.017 | 49.6, 8.3% | -0.3
BOARD_AI_SUMMARY decile 10 | 360 | 6, 0 | 0.017 | 49.6, 9.3% | -0.3
