Cloud run board-pr3-p5: DONE

Setup: apt libs installed (rc 0), Rust 1.95.0 via rust-toolchain.toml, `npm ci` rc 0.
Sources: feat/board-state @ 53065c41fd4f5263fb1b01200bd77d543f2b385b; `git merge --no-edit upstream/develop` merged cleanly (no conflicts). Merged HEAD (local only, not pushed) = ddf2ecf7c323fe90279fd9ece779f298e0bbca5e. Result branch is 53065c41 + this commit.

Preflight (nothing fixed):
- a fmt --check: rc 0
- b clippy --locked -D warnings: rc 0
- c clippy --features mcp: rc 0
- d cargo test --workspace --no-fail-fast: rc 0; 5704 passed, 0 failed, 72 ignored (summed over all "test result" lines). No failing tests.
- e cargo test --lib --features mcp: rc 0; 999 passed, 0 failed, 1 ignored
- f wire types: wire types match (wire_types test passed in d)
- g biome --version: 2.5.5 (not 0.3.3); format:check rc 0
- h lint: rc 0
- i knip: rc 0
- j build: rc 0
- k npm test: rc 0; Test Files 491 passed (491), Tests 5304 passed (5304)
- l vitest src/i18n: rc 0; Test Files 13 passed (13), Tests 99 passed (99)

Revert checks (all anchors found exactly once; tree restored, `git status --short` clean of tracked changes each time):
- R4 (delete open_stint in ai_manager_appointments.rs): FAILED ai_manager_appointments::tests::a_permanent_appointment_hands_the_board_stint_on (8 passed, 1 failed) — as predicted
- R4b (delete close_stint of stand_in): FAILED ai_manager_appointments::tests::a_permanent_appointment_hands_the_board_stint_on (8 passed, 1 failed) — as predicted
- R8 (`if false {` in save_manager.rs): FAILED save_manager::tests::a_save_from_before_the_board_loads_with_the_default_state_and_is_adopted (4 passed, 1 failed) — as predicted
- R6 (delete close_stint in firing.rs): FAILED firing::tests::the_users_sacking_closes_his_board_stint (16 passed, 1 failed) — as predicted
- R18 (ai_hiring.rs open_stint with &started_on): FAILED board_state::tests::a_departure_closes_the_stint, board_state::tests::an_ai_appointment_opens_a_stint_and_the_career_entry_carries_its_id (2412 passed, 2 failed)
- R19 (ai_hiring.rs open_stint with &today): all passed (2414 passed, 0 failed, 1 ignored) — mutant NOT caught by ofm_core --lib
- R20 (world/build.rs open_missing_stints): all passed across the whole ofm_core package (lib 2414 passed, 0 failed) — mutant NOT caught
