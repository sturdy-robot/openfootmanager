Cloud run board-pr3-p6: DONE

Setup: worked (apt libs installed, Rust 1.95.0 via rust-toolchain.toml, `npm ci` exit 0).
Sources: fork branch feat/board-state at bd0693f6b74ac1d42bb945533c788701affe2c2d + `git merge --no-edit upstream/develop`: clean merge, no conflicts. Merged HEAD 74c64eb7a8ed5d6bbd8f1d9b87a1af145d531552.

Preflight (nothing fixed):
- a. cargo fmt --check: exit 0
- b. clippy -D warnings (default): exit 0
- c. clippy -D warnings --features mcp: exit 0
- d. cargo test --workspace --no-fail-fast: exit 0; 5724 passed, 0 failed, 72 ignored (summed over all test binaries)
- e. cargo test --lib --features mcp: exit 0; 999 passed, 0 failed, 1 ignored
- f. wire types match (the_checked_in_typescript_matches_the_rust_wire_types ok)
- g. biome --version 2.5.5; format:check exit 0 (1162 files, no fixes)
- h. lint: exit 0 (156 infos, no errors)
- i. knip: exit 0 (2 configuration hints only)
- j. build: exit 0
- k. npm test: exit 0; 491 files passed, 5304 tests passed
- l. vitest src/i18n: exit 0; 13 files, 99 tests passed

Revert checks (each anchor found exactly once; tree restored, no tracked modifications after each):
- R4: FAILED ai_manager_appointments::tests::a_permanent_appointment_hands_the_board_stint_on (as expected)
- R4b: FAILED ai_manager_appointments::tests::a_permanent_appointment_hands_the_board_stint_on (as expected)
- R8: FAILED save_manager::tests::a_save_from_before_the_board_loads_with_the_default_state_and_is_adopted (as expected)
- R6: FAILED firing::tests::the_users_sacking_closes_his_board_stint (as expected)
- R18: FAILED board_state::tests::a_departure_closes_the_stint, board_state::tests::an_ai_appointment_opens_a_stint_and_the_career_entry_carries_its_id (as expected; 2417 passed, 2 failed)
- R19: FAILED board_state::tests::a_vacancy_filled_by_the_ai_opens_a_stint (as expected)
- R20: FAILED world::build::tests::a_world_built_with_a_manager_in_post_gives_the_board_his_stint (as expected)

No UNEXPECTED results.
