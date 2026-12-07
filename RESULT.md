Cloud run board-pr3-p10: PARTIAL

Setup: worked (apt libs, Rust 1.95.0 via rust-toolchain, `npm ci` exit 0). Source: feat/board-state f6cc03bca6edd00e5c97e49edf823f33feb407ef; `git merge --no-edit upstream/develop` → "Already up to date". HEAD = f6cc03bca6edd00e5c97e49edf823f33feb407ef.

Preflight:
- a. cargo fmt --check: exit 0
- b. clippy -D warnings: exit 0
- c. clippy --features mcp -D warnings: exit 0
- d. cargo test --workspace --no-fail-fast: exit 101. Totals: 5802 passed, 1 failed, 73 ignored. FAILED (ofm_core --lib, 2478 passed / 1 failed / 1 ignored):
  `turn::tests::a_club_short_of_a_side_on_the_day_its_league_is_forecast_gets_its_forecast_once_whole`
  panicked at crates/ofm_core/src/turn/mod.rs:444:9, assertion `left == right` failed
  left: ["a", "b"]
  right: ["a", "b", "c"]
  (Failure is on the UNMUTATED tree.)
- e. cargo test --lib --features mcp: exit 0, 1000 passed, 0 failed, 1 ignored
- f. wire_types passed (9 passed): wire types match
- g. biome 2.5.5; format:check exit 0 (1168 files)
- h. lint exit 0 (156 infos, no errors)
- i. knip exit 0 (2 config hints only)
- j. build exit 0
- k. npm test (run after all cargo steps): exit 0, 491 files / 5319 tests passed
- l. vitest src/i18n: exit 0, 13 files / 99 tests passed

Revert checks (tree restored each time; `git status --short` empty):
- R32: FAILED a_club_rated_after_its_edition_was_issued_gets_its_forecast_and_the_others_keep_theirs (board_expectations, 1 failed/15 passed); turn::tests FAILED a_club_short_of_a_side_on_the_day_its_league_is_forecast_gets_its_forecast_once_whole. As predicted, BUT that turn test already fails without the revert (see d), so it does not discriminate R32.
- R33: FAILED a_club_rated_after_its_edition_is_over_gets_no_forecast. As predicted.
- R34: FAILED a_club_rated_after_its_edition_was_issued_gets_its_forecast_and_the_others_keep_theirs. As predicted.

Note: a first attempt at (d) was killed by the 30-min background limit during compile; re-run completed normally.
