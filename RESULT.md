Cloud run board-pr3-after: PARTIAL (stopped at step 2: merge conflict outside season-harness; no tests run)

Setup: worked. apt packages installed (libwebkit2gtk-4.1-dev, libgtk-3-dev, librsvg2-dev, libayatana-appindicator3-dev); Rust 1.95.0 (pinned) installed via rustup. npm ci not run (no npm commands needed before stopping). Used the existing checkout of sturdy-robot/openfootmanager as the clone.

1. Added upstream remote; fetched origin and upstream. Exit 0.
   - origin/measure/club-ovr = 91e55eb16be481f815435f78701a94a2311e225e (as expected)
   - origin/feat/board-state = 3057ea651cef885477025b2646560e4282241cad (as expected)
   - upstream/develop = a01a340cce7413b73793a6aeb5d5b5b478b1b1b6
2. BEFORE tree: branch `before` from 91e55eb, `git merge --no-edit upstream/develop` merged cleanly.
   BEFORE HEAD = 9f0fb8c79c532e75e620186badf6612f639c216c
   AFTER tree: `git worktree add -b after ../after before` (the plain form in the job fails because `before` is already checked out), then `git merge --no-edit origin/feat/board-state` (head 3057ea6):
   CONFLICT (content) in src-tauri/crates/ofm_core/src/lib.rs, outside src-tauri/crates/season-harness, so per the job I stopped. Merge aborted; AFTER HEAD = 9f0fb8c79c532e75e620186badf6612f639c216c (unchanged, equals BEFORE).
   Conflict (the mod list in ofm_core/src/lib.rs, both sides add a module at the same spot):
     HEAD (before/upstream): `mod board_judgement;`
     feat/board-state:       `pub(crate) mod board_expectations;`
   (feat/board-state also adds `pub mod board_state;` just below, which merged cleanly.)
   Other auto-merged files with no conflict: ofm_core/src/turn/mod.rs, turn/squad.rs, tests/turn_tests.rs.
   Likely resolution: keep all three mods. Not applied because the job says to stop; I made no code change.
3. measure_board runs: NOT RUN (no wall time, no exit code).
4. Comparison: NOT DONE. No board-before.txt, board-after.txt or diff.txt.

IDENTICAL / DIFFERENT: undetermined (no runs).

BOARD_USER_SUMMARY / BOARD_AI_SUMMARY lines: none. RUN FAILED lines: none.
Rebase of feat/board-state onto current upstream/develop (which now carries board_judgement) is needed before this after-run is meaningful.
