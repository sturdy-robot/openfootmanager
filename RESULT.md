Cloud run board-pr3-p12: DONE

Setup: apt libs installed (exit 0); rust 1.95.0 toolchain from rust-toolchain.toml (auto-installed by rustup); no npm.
1. Checked out feat/board-state at 21f6afb8; added upstream, `git merge --no-edit upstream/develop`: exit 0, clean merge (22 files, +2891/-77). Merged HEAD 04851e7c65503e37ae46dff7e55bd458b914c7cc. All checks below ran on the merged tree. This branch is based on 21f6afb8 (unmerged) plus this commit only.
2. cargo fmt --check: exit 0. clippy --workspace --all-targets -D warnings: exit 0. Same with --features mcp: exit 0.
3. cargo test --workspace --no-fail-fast: exit 0. 113 test binaries: 5825 passed, 0 failed, 73 ignored. No failing tests.
4. Reverts (each restored with `git checkout -- src-tauri`; tree confirmed clean):
 - R33b (filter line removed, 1 match): exit 101, 16 passed, 2 failed: an_edition_that_is_over_is_never_forecast, a_club_rated_after_its_edition_is_over_gets_no_forecast. As expected.
 - R36 (2 occurrences replaced): exit 101, 17 passed, 1 failed: a_legacy_league_with_no_participant_list_is_forecast_from_its_table. As expected.
 - R37 (close_stint line removed, 1 match): exit 101, 44 passed, 1 failed: switch_manager_team_ends_the_old_board_stint_and_names_each_entry_its_own. As expected.
No UNEXPECTED results.
