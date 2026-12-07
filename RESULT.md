Cloud run board-pr4-p4: DONE

Setup: apt libs, Rust 1.95.0 (pinned), `npm ci` all worked.
1. Merge `upstream/develop` into e39f0891c02df70d9a372f745e80365b3374d47c: clean, no conflicts (22 files, +2891/-77). Merged HEAD a7a0ebe4cbe5ca96949be3bb656a991f9a0322b5. (This branch holds e39f089 + this file only, not the merge.)

Preflight (all on merged tree):
- a fmt --check: rc 0
- b clippy -D warnings: rc 0
- c clippy --features mcp -D warnings: rc 0
- d cargo test --workspace --no-fail-fast: rc 0; 5830 passed, 0 failed, 74 ignored (114 suites)
- e cargo test --lib --features mcp: rc 0; 1018 passed, 0 failed, 1 ignored
- f wire types match (wire_types tests passed in d)
- g biome Version: 2.5.5; format:check rc 0 ("Checked 1171 files... No fixes applied")
- h lint: rc 0 (156 infos)
- i knip: rc 0 (2 configuration hints only)
- j build: rc 0 ("built in 1.32s")
- k npm test (run after all cargo): rc 0; Test Files 492 passed (492); Tests 5377 passed (5377)
- l vitest src/i18n: rc 0; 13 files, 99 tests passed
- m board_fit.py selftest: rc 0; "SELFTEST PASS"
- n measure_board_fit --no-run: rc 0, compiled

Revert checks (each restored; `git status --short` empty afterwards):
- R9 (turn::tests): FAILED a_job_in_a_dormant_league_has_its_forecasts_scored_by_the_engine_the_next_day — left Some(Scoreline), right Some(MatchEngine). 4 passed, 1 failed. As expected.
- R32 (board_expectations): FAILED a_club_rated_after_its_edition_was_issued_gets_its_forecast_and_the_others_keep_theirs ("a forecast for that club and edition"); 21 passed, 1 failed.
- R32 (turn::tests): FAILED a_club_short_of_a_side_on_the_day_its_league_is_forecast_gets_its_forecast_once_whole — left ["a","b"], right ["a","b","c"]; 4 passed, 1 failed. As expected.
- R35 (board_expectations): FAILED a_dormant_leagues_forecast_reads_the_scoreline_model — 4.450990718446645 against 3.436045080305089; 21 passed, 1 failed. As expected.

No UNEXPECTED results; all anchors matched once.
