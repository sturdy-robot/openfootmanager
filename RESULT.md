Cloud run board-pr6-t2: DONE

Setup: apt libs installed (exit 0); Rust 1.95.0 from rust-toolchain.toml (rustfmt added); no npm. Used the existing fork clone; added upstream, fetched both. Local branch `pr6` = origin/feat/board-match-judgement, HEAD 1a09b8f4d4d143cb347bc6ce82a33d3b229646a6 (as expected; develop not merged).

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0. No clippy lints; only ts-rs build warnings "failed to parse serde attribute ... alias = "first_season" / "judging_potential" ... ts-rs failed to parse this attribute. It will be ignored." (12 warning lines).
- same with `--features mcp`: exit 0; same ts-rs warnings only.
- `cargo test --test wire_types` (no var set): exit 0, 9 passed, 0 failed.
- `cargo test --workspace --no-fail-fast`: exit 0; 114 suites, 5877 passed, 0 failed, 74 ignored. (A first attempt hit my 10-min tool limit and was killed; re-run completed.)
- `cargo test --lib --features mcp --no-fail-fast`: exit 0; 1 suite, 1046 passed, 0 failed, 1 ignored.
- `-p ofm_core --lib board_judgement`: 8 passed, 0 failed (drift: 2; matches: 6 incl. both_boards_weigh_the_same_match_by_the_same_rule, the_steps_of_a_season_add_up_to_its_rounded_total, a_result_from_before_the_manager_took_charge_is_judged_for_nobody).
- `-p ofm_core --lib ai_hiring`: 24 passed, 0 failed.
- `-p db --test save_round_trip_tests`: 13 passed, 0 failed.

Revert checks (tree restored with `git checkout -- src-tauri` after each; clean):

| Mutant | Anchor count | Failed tests | Expected failed? |
|---|---|---|---|
| J1 no judgement | 1 | none (8 passed, 0 failed) | NO – mutant survived, incl. both_boards_weigh_the_same_match_by_the_same_rule |
| J3 no kick-off expectation | 1 | kick_off::a_league_match_kicks_off_with_what_each_side_is_expected_to_take (kick_off.rs:325) | yes |
| J4 rounded alone | 1 | the_steps_of_a_season_add_up_to_its_rounded_total (matches.rs:366) | yes |
| J5 ended stint judged | 1 | a_result_from_before_the_manager_took_charge_is_judged_for_nobody (matches.rs:390) | yes |
| J9 no 1950 retiree | 1 | a_career_after_the_rollover_loads_back_unchanged, a_career_after_two_seasons_has_no_calendar_repairs, the_live_game_leaves_no_fixtures_scheduled_in_the_past, a_reversed_archived_table_is_a_difference – all panic "the rollover retired managers" (save_round_trip_tests.rs:746) | yes |

Finding: J1 is not caught by any `board_judgement` test, so nothing there exercises the post_match call site.

Committed: test-workspace.txt, test-mcp.txt. Nothing else changed.
