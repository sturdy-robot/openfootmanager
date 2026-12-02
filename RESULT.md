Cloud run board-recheck-1509: DONE

Setup: apt libs installed (exit 0); Rust 1.95.0 pinned toolchain present; no npm needed. Workspace builds.

1. Checkout 52f6974409b383c7ffa07dc432ec1c7fd9dcc592 (feat/board-expected-points), merged upstream/develop with `--no-edit`, clean merge. HEAD = d4a8ba4cddcc102dc80d8a4eb5c84d2cb0ae319b.
2. clippy -p ofm_core --all-targets --locked -D warnings: exit 0.
3. cargo test -p ofm_core: exit 0, 39 test binaries, 0 failing tests. Summaries:
- lib.rs: 2346 passed, 0 failed, 1 ignored
- ai_readiness_probe.rs: 2 passed, 0 failed, 1 ignored
- ai_tactical_review_tests.rs: 2 passed, 0 failed, 0 ignored
- calendar_reconcile_properties.rs: 4 passed, 0 failed, 0 ignored
- calendar_reload.rs: 2 passed, 0 failed, 0 ignored
- club_tests.rs: 2 passed, 0 failed, 0 ignored
- contracts_tests.rs: 97 passed, 0 failed, 0 ignored
- determinism_tests.rs: 8 passed, 0 failed, 0 ignored
- end_of_season_tests.rs: 146 passed, 0 failed, 0 ignored
- familiarity_probe.rs: 0 passed, 0 failed, 1 ignored
- finances_tests.rs: 85 passed, 0 failed, 0 ignored
- legacy_save_migration_tests.rs: 2 passed, 0 failed, 0 ignored
- live_match_feed_tests.rs: 1 passed, 0 failed, 0 ignored
- live_match_manager_tests.rs: 79 passed, 0 failed, 0 ignored
- match_injury_fitness_tests.rs: 1 passed, 0 failed, 0 ignored
- messages_tests.rs: 24 passed, 0 failed, 0 ignored
- out_of_position_tests.rs: 16 passed, 0 failed, 0 ignored
- player_events_tests.rs: 95 passed, 0 failed, 0 ignored
- player_rating_tests.rs: 25 passed, 0 failed, 0 ignored
- random_events_tests.rs: 95 passed, 0 failed, 0 ignored
- role_distribution_probe.rs: 0 passed, 0 failed, 1 ignored
- scenario_tests.rs: 2 passed, 0 failed, 2 ignored
- scouting_tests.rs: 51 passed, 0 failed, 0 ignored
- shootout_order_tests.rs: 9 passed, 0 failed, 0 ignored
- slices_players_tests.rs: 53 passed, 0 failed, 0 ignored
- slices_squad_tests.rs: 4 passed, 0 failed, 0 ignored
- slices_staff_tests.rs: 8 passed, 0 failed, 0 ignored
- slices_teams_tests.rs: 30 passed, 0 failed, 0 ignored
- squad_floor_seasons.rs: 8 passed, 0 failed, 0 ignored
- tactical_adaptation_probe.rs: 1 passed, 0 failed, 1 ignored
- tactical_identity_probe.rs: 0 passed, 0 failed, 1 ignored
- text_determinism_tests.rs: 8 passed, 0 failed, 0 ignored
- training_tests.rs: 60 passed, 0 failed, 0 ignored
- transfers_tests.rs: 137 passed, 0 failed, 0 ignored
- turn_tests.rs: 133 passed, 0 failed, 0 ignored
- watched_equals_unwatched.rs: 2 passed, 0 failed, 1 ignored
- world_tests.rs: 2 passed, 0 failed, 0 ignored
- youth_intake_wages_probe.rs: 0 passed, 0 failed, 1 ignored
- doc-tests: 0 passed, 0 failed, 0 ignored
(turn_tests = 133 passed.)
4. Revert check (ai_hiring.rs and turn/mod.rs taken from upstream/develop), `--test turn_tests process_day_fires_an_ai_manager_whose_board_has_run_out_of_patience`: exit 101, FAILED as expected.
   Message: `panicked at crates/ofm_core/tests/turn_tests.rs:178:5: assertion failed: rival_team.manager_id.is_none()`
   Summary: `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 132 filtered out`.
   Restored with `git checkout -- src-tauri`; `git status --short` empty.
