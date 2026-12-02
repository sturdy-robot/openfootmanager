Cloud run board-pr3-after2: PARTIAL (stopped at AFTER merge; no measurement run)

- Setup: apt install of libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libayatana-appindicator3-dev exit 0; Rust 1.95.0 (rust-toolchain.toml) installed, cargo 1.95.0. `npm ci` not run (no npm step in job). Workspace not built.
- Fetched origin (fork) and upstream. origin/measure/club-ovr = 91e55eb16be481f815435f78701a94a2311e225e; origin/feat/board-state = 9c5c1be8d8c6549d5821b45a8a2e4823f0da8e6e (as expected).
- BEFORE: branch `before` from 91e55eb, `git merge --no-edit upstream/develop` clean. HEAD = 456e66040941fd6fd3075f9958969a45c51c34db.
- AFTER: `git worktree add -b after ../after before`, `git merge --no-edit origin/feat/board-state` (head 9c5c1be8d8c6549d5821b45a8a2e4823f0da8e6e; merge-base with `before` = 736ce9925). CONFLICTS in two files:
  1. src-tauri/crates/ofm_core/src/lib.rs (expected, module list only): HEAD `mod board_judgement;` vs theirs `pub(crate) mod board_expectations;` (lines 10-14).
  2. src-tauri/crates/db/src/save_manager.rs (NOT permitted): one hunk, lines 821-1052. HEAD side (upstream/develop) refactored the load-upgrade code into `let needs_resave = apply_load_upgrades(&db, &mut game, save_id, meta.as_ref(), save_format_version)?;`. The feat/board-state side still has the old inline upgrade block (format<4/5/7/8 steps, ledger_lost, archive_legacy_retirees) plus its additions (`ofm_core::board_state::adopt(&mut game)` and more). Resolving needs a real port of the board-state load steps into `apply_load_upgrades`.
  Per the job's rule (any other conflict outside season-harness: report and stop), I ran `git merge --abort`; the `after` worktree is at 456e66040 unmerged.
- Step 3 (BOARD_SEEDS=4 measure_board, before/after): NOT RUN. Exit codes / wall times: n/a.
- Step 4 comparison: NOT DONE. No board-before.txt, board-after.txt or diff.txt. Verdict line: none (neither IDENTICAL nor DIFFERENT).
- No BOARD_USER_SUMMARY / BOARD_AI_SUMMARY lines; no "RUN FAILED" lines.

Needed: rebase/merge feat/board-state onto current upstream/develop so save_manager.rs is conflict-free (or authorise me to resolve that hunk), then re-run.
