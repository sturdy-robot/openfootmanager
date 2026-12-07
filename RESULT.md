Cloud run board-pr4-p2: DONE

Setup: apt libs, toolchain 1.95.0 (rust-toolchain.toml) and npm ci all worked (exit 0).
1. Sources: origin feat/board-harness-fit @ 76b3c44ef3e2377cafa7890c6739df9667e72bcb; `git merge --no-edit upstream/develop` -> "Already up to date". HEAD 76b3c44ef3e2377cafa7890c6739df9667e72bcb.

Preflight (all on that tree):
- a fmt --check: exit 0
- b clippy -D warnings: exit 0
- c clippy --features mcp -D warnings: exit 0
- d cargo test --workspace --no-fail-fast: exit 0; 114 suites, 5797 passed, 0 failed, 74 ignored
- e cargo test --lib --features mcp: exit 0; 1000 passed, 0 failed, 1 ignored
- f wire types match (wire_types test passed in d)
- g biome 2.5.5; format:check exit 0 ("Checked 1162 files ... No fixes applied")
- h lint: exit 0
- i knip: exit 0
- j build: exit 0
- k npm test: exit 0; Tests 5311 passed (5311); no failing files
- l vitest src/i18n: exit 0; 13 files, 99 tests passed
- m board_fit.py selftest: exit 0, "SELFTEST PASS" (scipy installed via pip --user)
- n measure_board_fit --no-run: exit 0

Revert checks (each restored with git checkout -- src-tauri; git status --short empty every time):
- R2: failed a_dormant_leagues_forecast_reads_the_scoreline_model (1 failed/18 passed). As expected.
- R3: failed a_followed_leagues_forecast_reads_the_match_engine_model (expected) PLUS UNEXPECTED extras: a_forecast_from_an_older_model_is_scored_again_with_this_one, a_forecast_is_scored_again_when_its_league_starts_being_played_by_the_engine (3 failed/16 passed).
- R9: failed a_job_in_a_dormant_league_has_its_forecasts_scored_by_the_engine_the_next_day (3 passed/1 failed). As expected.
- R10: board_expectations failed a_forecast_is_scored_again_when_its_league_starts_being_played_by_the_engine; turn::tests failed a_job_in_a_dormant_league_has_its_forecasts_scored_by_the_engine_the_next_day. As expected.
- R11: UNEXPECTED, predicted failure MISSING: board_expectations 19 passed, 0 failed (mutant survived).
- R12: failed a_forecast_from_an_older_model_is_scored_again_with_this_one. As expected.
- R14: failed the_residual_is_the_fitted_share_of_last_seasons_gap_per_game_over_this_seasons_games. As expected.

Anchors matched exactly once in every case. No pushes other than the result branch.
