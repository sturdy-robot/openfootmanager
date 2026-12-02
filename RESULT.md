Cloud run board-pr1-clubovr: DONE

Setup: worked (apt libs installed; Rust 1.95.0 via rust-toolchain.toml; no npm steps). Built in a separate clone, /home/user/work/ofm.

1. Sources: `feat/club-ovr` @ 3b63ecfff02cba41f6b3424c844f12690a10c491 + `git merge --no-edit upstream/develop` = clean merge, no conflicts. HEAD fb3a49c6c.

2. Preflight (merged tree)
- a. fmt --check: exit 0.
- b. clippy -D warnings: exit 101. `error: function club_strength is never used` at crates/ofm_core/src/catchup.rs:37:15 (`-D dead-code`); `could not compile ofm_core (lib)`.
- c. clippy --features mcp: exit 101, same error.
- d. test --workspace --no-fail-fast: exit 101. Totals across 111 result lines: 5651 passed, 3 failed, 72 ignored. All 3 are in `-p ofm_core --test end_of_season_tests` (144 passed; 3 failed):
  - a_relegated_users_season_preview_covers_the_division_they_drop_into: end_of_season_tests.rs:590:5, left: "0", right: "2"
  - a_sacked_managers_season_preview_covers_his_last_clubs_league: :645:5, left: "0", right: "2"
  - the_season_preview_covers_the_users_division_only: :569:5, left: "0", right: "2"
- e. test --lib --features mcp: exit 0. 997 passed; 0 failed; 1 ignored.

3. Revert checks (`git status --short` empty after each)
- R1: FAILED a_tired_squad_is_rated_as_if_rested (4 passed, 1 failed). As expected.
- R2 club_rating: FAILED an_injured_star_counts_at_full_strength_but_not_today. As expected.
- R2 season_preview: FAILED the_season_previews_favourite_counts_injured_players_at_full_strength, plus the 3 baseline failures above (6 passed, 4 failed). As expected.
- R3: FAILED a_club_that_cannot_field_eleven_is_unrated. As expected.
- R4: the literal command `-p ofm_core --test turn_tests round_summary` ran 13 tests, all passed (exit 0). UNEXPECTED: the filter does not match a_tired_favourite_beaten_by_a_weaker_squad_is_still_an_upset, so that test never ran. Rerun with `... a_tired_favourite_beaten`: FAILED at turn_tests.rs:1951:10. As expected once the test is selected.
- R5: FAILED the_season_previews_favourite_counts_injured_players_at_full_strength (9 passed, 1 failed). As expected. The 3 baseline failures did not appear here.
- R6: FAILED the_users_saved_lineup_does_not_lower_the_club_ovr. As expected.
