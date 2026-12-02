Cloud run board-pr3-p4: DONE

**Setup**: apt libs installed, Rust 1.95.0 (pinned) present, `npm ci` ok. Workspace builds.
**Merge**: `feat/board-state` @ 9c5c1be8d8c6549d5821b45a8a2e4823f0da8e6e + `git merge --no-edit upstream/develop` CONFLICTED in `src-tauri/crates/db/src/save_manager.rs` (upstream moved the load upgrades into `apply_load_upgrades` stages, #refactor 92e3efe18; the branch had added `board_state::adopt` inside the old inline block). Resolved by taking upstream's side and re-inserting the `board_state::adopt(game)` call (with its comment) in `repair_legacy_roster_and_managers`, right after `archive_legacy_retirees`, before the manager count. Merge HEAD: f58087812a7123443203f58028f6bfc8ea9a431a. All checks ran on that tree. NOTE: the resolution is mine; the branch itself needs the same conflict resolved before merging.

**Preflight** (no fixes made)
- a fmt --check: exit 0
- b clippy -D warnings: exit 0
- c clippy --features mcp -D warnings: exit 0
- d cargo test --workspace --no-fail-fast: exit 0; 5704 passed, 0 failed, 72 ignored (112 result lines)
- e cargo test --lib --features mcp: exit 0; 999 passed, 0 failed, 1 ignored
- f wire types: wire types match (no wire_types failure)
- g biome 2.5.5; format:check exit 0
- h lint: exit 0
- i knip: exit 0
- j build: exit 0
- k npm test: exit 0; 489 files, 5304 tests passed
- l vitest src/i18n: exit 0; 13 files, 99 tests passed

**Reverts** (each restored; `git status --short` clean of tracked changes)
- R4 (open_stint, ai_manager_appointments): FAILED `ai_manager_appointments::tests::a_permanent_appointment_hands_the_board_stint_on` (as predicted; 8 passed, 1 failed)
- R4b (close_stint stand-in): FAILED `ai_manager_appointments::tests::a_permanent_appointment_hands_the_board_stint_on` (as predicted)
- R6 (firing close_stint): FAILED `firing::tests::the_users_sacking_closes_his_board_stint` (as predicted)
- R18 (ai_hiring open_stint `started_on`): FAILED `board_state::tests::a_departure_closes_the_stint`, `board_state::tests::an_ai_appointment_opens_a_stint_and_the_career_entry_carries_its_id` (2412 passed, 2 failed)
- R19 (ai_hiring open_stint `today`): all passed (2414 passed, 0 failed) — mutant NOT caught
- R20 (build.rs open_missing_stints): all passed (whole ofm_core package, every target) — mutant NOT caught
