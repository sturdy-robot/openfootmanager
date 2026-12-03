Cloud run board-pr3-after4: DONE

Setup: apt libs installed, Rust 1.95.0 (rust-toolchain.toml) installed, `npm ci` ok. Built fine.

1. Clone + remotes: sturdy-robot/openfootmanager, upstream added, both fetched. origin/measure/club-ovr = 91e55eb16be481f815435f78701a94a2311e225e.
2. BEFORE: branch `before` from 91e55eb + `git merge --no-edit upstream/develop` (clean). HEAD = 0696433fedb0660ea9433cdd301710ac7fc83906.
   AFTER: worktree branch `after` from `before`; merged origin/feat/board-state = 2ea237b52a3070e29ee4b7e101c3530378155f06 (as expected). Conflict only in src-tauri/crates/ofm_core/src/lib.rs module list; kept both lines, committed. Resolved hunk:
     mod board_judgement;
     pub(crate) mod board_expectations;
   (followed by `pub mod board_objectives;`). HEAD = 3208bbc30e5c00c4d8dc133fcdcc26abc4cf5390.
3. `BOARD_SEEDS=4 cargo test --release -p season-harness --test measure_board -- --ignored --nocapture`
   - before: exit 0, wall 781s (incl. build), "1 passed; 0 failed; finished in 618.10s"
   - after: exit 0, wall 829s (incl. build), "1 passed; 0 failed; finished in 824.22s"
   Note: the container restarted mid-run and killed the first after run; the after run was re-run from scratch (same tree), and that rerun is what is reported. Before ran once, uninterrupted.
4. Compare: b.txt 41065 lines, a.txt 41065 lines, diff changed lines = 0.

IDENTICAL

Diff (first 60 lines): empty.
RUN FAILED lines: none in either run.

BOARD_USER_SUMMARY and BOARD_AI_SUMMARY lines: identical in both runs (verified by diff); printed once below.

    BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
    BOARD_USER_SUMMARY decile 1 | runs 12 | sacked [1, 5, 6, 6, 9] | median 73 | on-course-yet-sacked 0 | vs-fit -5.2 | gap +3.24, met 12/33, change -5.7 / -0.6 / +3.2
    BOARD_USER_SUMMARY decile 2 | runs 12 | sacked [4, 9, 10, 10, 12] | median 49 | on-course-yet-sacked 2 | vs-fit -1.2 | gap +3.47, met 6/15, change -7.9 / -0.5 / +2.3
    BOARD_USER_SUMMARY decile 3 | runs 12 | sacked [1, 6, 6, 6, 9] | median 49 | on-course-yet-sacked 0 | vs-fit -0.5 | gap +3.00, met 11/32, change -4.9 / -1.8 / +3.2
    BOARD_USER_SUMMARY decile 4 | runs 12 | sacked [2, 5, 7, 8, 12] | median 100 | on-course-yet-sacked 1 | vs-fit -4.8 | gap +4.58, met 4/26, change -5.8 / -2.7 / +1.2
    BOARD_USER_SUMMARY decile 5 | runs 12 | sacked [4, 7, 8, 9, 10] | median 47 | on-course-yet-sacked 1 | vs-fit -4.9 | gap +4.04, met 5/24, change -7.5 / -1.9 / +2.3
    BOARD_USER_SUMMARY decile 6 | runs 12 | sacked [5, 7, 7, 8, 10] | median 45 | on-course-yet-sacked 1 | vs-fit -1.7 | gap +2.78, met 8/23, change -5.9 / -0.3 / +3.7
    BOARD_USER_SUMMARY decile 7 | runs 12 | sacked [5, 10, 10, 10, 10] | median 38 | on-course-yet-sacked 1 | vs-fit -6.1 | gap +4.47, met 3/15, change -9.1 / -2.8 / +2.3
    BOARD_USER_SUMMARY decile 8 | runs 12 | sacked [4, 6, 8, 9, 10] | median 38 | on-course-yet-sacked 0 | vs-fit +0.8 | gap +2.71, met 9/24, change -2.3 / -3.8 / +3.0
    BOARD_USER_SUMMARY decile 9 | runs 12 | sacked [4, 6, 8, 9, 10] | median 38 | on-course-yet-sacked 1 | vs-fit -5.6 | gap +4.57, met 4/23, change -8.4 / -0.5 / +2.4
    BOARD_USER_SUMMARY decile 10 | runs 12 | sacked [5, 10, 10, 10, 10] | median 38 | on-course-yet-sacked 0 | vs-fit -5.2 | gap +3.87, met 3/15, change -12.9 / -1.6 / +5.7
    BOARD_AI_SUMMARY scope Everything
    BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
    BOARD_AI_SUMMARY decile 1 | 120 | 2, 0 | 0.017 | 62.5, 1.7% | +1.9
    BOARD_AI_SUMMARY decile 2 | 120 | 5, 0 | 0.042 | 61.2, 6.7% | +1.9
    BOARD_AI_SUMMARY decile 3 | 120 | 3, 0 | 0.025 | 62.0, 6.4% | -0.0
    BOARD_AI_SUMMARY decile 4 | 120 | 8, 0 | 0.067 | 55.3, 11.7% | +1.0
    BOARD_AI_SUMMARY decile 5 | 120 | 1, 0 | 0.008 | 60.3, 7.0% | +1.3
    BOARD_AI_SUMMARY decile 6 | 120 | 7, 0 | 0.058 | 52.4, 13.3% | -0.7
    BOARD_AI_SUMMARY decile 7 | 120 | 11, 0 | 0.092 | 53.5, 9.2% | -1.2
    BOARD_AI_SUMMARY decile 8 | 120 | 7, 0 | 0.058 | 57.9, 8.3% | +0.9
    BOARD_AI_SUMMARY decile 9 | 120 | 9, 0 | 0.075 | 48.9, 11.8% | -1.7
    BOARD_AI_SUMMARY decile 10 | 120 | 11, 0 | 0.092 | 42.5, 20.0% | -3.4
