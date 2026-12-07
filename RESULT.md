Cloud run board-pr5-p1: DONE

Setup: apt libs, Rust 1.95.0 (rust-toolchain.toml), `npm ci` all worked. Source: origin fetch of feat/board-finance-grace @ 0f7eee1c; `git merge --no-edit upstream/develop` clean (no conflict). Merged HEAD = 7654ee51 (35 files).

Preflight (merged tree):
- a fmt --check: exit 0
- b clippy -D warnings: exit 0
- c clippy --features mcp: exit 0
- d workspace tests --no-fail-fast: exit 101. 113 binaries, 5801 passed, 2 failed, 73 ignored.
  1. `db` save_round_trip_tests::a_career_after_the_rollover_loads_back_unchanged (save_round_trip_tests.rs:784): "what was read back differs from what was saved (2 paths)": game.emitted_events differs; game.messages[squad_below_floor_26f2073e-..._2027-11-01_Group(Defender)_3]: saved 0 loaded 1
  2. `ofm_core` finances_tests::board_support_is_charged_inside_the_seasons_finance_envelope: panicked at finances/journal.rs:162 "cash journal drifted from Team.finance"
- e lib --features mcp: exit 0, 1000 passed, 0 failed, 1 ignored
- f: wire_types tests passed in (d): wire types match
- g biome 2.5.5; format:check exit 0
- h lint 0; i knip 0; j build 0
- k npm test: 0; 491 files, 5311 tests passed
- l vitest src/i18n: 0; 13 files, 99 passed

Reverts (tree clean after each; git status --short empty):
- F1 GRACE_DAYS=0: FU a_manager_in_his_first_thirteen_weeks_is_charged_nothing; FT a_manager_in_his_first_thirteen_weeks_loses_nothing_to_finances + board_support_is_charged_inside_the_seasons_finance_envelope (the latter already red at baseline)
- F2 drop .min(remaining): FU the_charge_stops_at_the_seasons_envelope; FT after_the_grace_a_seasons_finance_pressure_stops_at_the_cap, the_pressure_message_reports_the_charge_actually_made, board_support_is_charged_inside_the_seasons_finance_envelope. As expected.
- F3 users_charge: FT the_pressure_message_reports_the_charge_actually_made + board_support_is_charged_inside... (baseline-red, so not an extra caused by F3)
- F4 `if false &&`: FU a_stint_is_not_charged_twice_on_one_day. As expected.
- F5 ai_hiring `0 *`: FT an_ai_managers_club_in_the_same_state_feels_the_same_pressure + board_support_is_charged_inside... (baseline-red)
- F6: first form did NOT compile (mismatched closing delimiter); second form used. FT: only board_support_is_charged_inside_the_seasons_finance_envelope fails, same as baseline, so F6 is NOT discriminated: the test fails with or without the mutation. UNEXPECTED/UNPROVEN.
- F7 skip finance_used: FT board_support_in_the_grace_still_costs_its_full_charge + board_support_is_charged_inside... (baseline-red). The latter's failure can't be attributed to F7.
- F8 remove open_new_season_envelopes call: a_new_season_opens_a_new_finance_envelope_on_every_running_stint failed (compiled fine). As expected.

Flags: two baseline failures on this merged tree (see d). board_support_is_charged_inside_the_seasons_finance_envelope is red without any mutation, so it shows up as an "extra" in F1, F3, F5, F7 and masks F6.

Delivery: branch cloud-run/board-pr5-p1 = 0f7eee1c + RESULT.md commit. The merge commit is not included.
