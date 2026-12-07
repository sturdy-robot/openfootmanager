Cloud run board-pr4-p1: DONE

Setup: apt libs + Rust 1.95.0 (rustup auto-install) + `npm ci` all OK (exit 0).
Merge: `git merge --no-edit upstream/develop` → "Already up to date". HEAD = 19dc24807afee6b57c32684a074f914572d7258c.

Preflight
- a fmt --check: exit 0
- b clippy -D warnings: exit 0
- c clippy --features mcp -D warnings: exit 0
- d workspace tests --no-fail-fast: exit 0; 5793 passed, 0 failed, 74 ignored (summed over all `test result` lines)
- e --lib --features mcp: exit 0; 1000 passed, 0 failed, 1 ignored
- f wire types: wire types match (wire_types passed in d)
- g biome 2.5.5; format:check exit 0 ("Checked 1162 files… No fixes applied")
- h lint: exit 0 (156 infos, no errors)
- i knip: exit 0 (2 config hints only)
- j build: exit 0
- k npm test: exit 0; 491 files, 5311 tests passed, 0 failed (run after all cargo steps)
- l vitest src/i18n: exit 0; 13 files, 99 tests passed
- m board_fit.py selftest: exit 0; "SELFTEST empty input fails the calibration", "SELFTEST PASS" (pip-installed scipy; numpy was present)
- n measure_board_fit --no-run: exit 0 (compiled)

Revert checks (each reverted; `git status --short` empty after)
- R1 (0.0331→0.0827): failed only the_fitted_models_expected_points_at_level_and_five_point_gaps (outcomes.rs:126). UNEXPECTED: a_dormant_leagues_forecast_reads_the_scoreline_model did NOT fail (16 passed, 1 failed).
- R2 (`true ||`): failed a_dormant_leagues_forecast_reads_the_scoreline_model (forecast.rs:315). As expected.
- R3 (`false &&`): failed a_followed_leagues_forecast_reads_the_match_engine_model (forecast.rs:338). As expected.
- R4 (0.0827→0.064): anchor matched once (outcomes.rs:64; the match-engine model, since the tree is clean after R1's revert). Failed the_fitted_models_expected_points_at_level_and_five_point_gaps (outcomes.rs:126). As expected. Extra: 0.0331→0.064 also fails only that test.
- R5 (0.461→0.5): failed the_residual_is_the_fitted_share_of_last_seasons_gap_per_game_over_this_seasons_games (forecast.rs:502). As expected.
- R6: AssertionError "no rows must not pass a calibration" (board_fit.py:474), exit 1. As expected.

Note: clippy/test logs show many "ts-rs failed to parse this attribute" warnings; not failures.
