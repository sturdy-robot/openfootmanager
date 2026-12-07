Cloud run board-pr5-p3: PARTIAL

**Setup:** worked (apt libs installed, Rust 1.95.0 from rust-toolchain.toml, `npm ci`). Checked out feat/board-finance-grace @ 009ea0a, merged upstream/develop with `--no-edit`: clean, no conflicts. Merged HEAD = ff905e254f56f3ce9704fd6f2b4126694d00daef. Biome 2.5.5.

**Preflight (merged tree)**
- a. cargo fmt --check: exit 0
- b. clippy -D warnings: exit 0
- c. clippy --features mcp -D warnings: exit 0
- d. cargo test --workspace --no-fail-fast: exit 101. 5839 passed, 1 failed, 73 ignored (summed over all "test result" lines).
  FAILED: `db --test save_round_trip_tests` :: a_career_after_the_rollover_loads_back_unchanged (save_round_trip_tests.rs:784): "after the rollover: what was read back differs from what was saved (1 paths)": game.emitted_events[229]: saved "squad_floor_state:26f2073e-4b7b-4c9d-8d3a-f1b29e5cf6ca:2027:Group(Defender):3" loaded "squad_floor_state:26f2073e-4b7b-4c9d-8d3a-f1b29e5cf6ca:2028:Group(Defender):3" (the season in the dedupe key differs after load).
- e. cargo test --lib --features mcp: exit 0, 1018 passed, 0 failed, 1 ignored
- f. wire types match (wire_types tests passed in d)
- g. biome --version 2.5.5; format:check exit 0 (1171 files)
- h. lint exit 0 (0 errors; 156 infos)
- i. knip exit 0 (2 config hints only)
- j. build exit 0
- k. npm test: exit 0, 492 files / 5377 tests passed (run after cargo finished)
- l. vitest src/i18n: exit 0, 13 files / 99 tests passed

**Revert checks** (each restored; git status clean)
- S1 (plain removal of the call line; built fine, no dead-code error):
  - ofm_core squad_floor: 41 passed, 1 failed: the_rollover_warns_the_players_club_of_a_shortage_on_the_day (squad_floor.rs:1334, left 0 right 1). As expected.
  - db save_round_trip_tests: 12 passed, 1 failed: a_career_after_the_rollover_loads_back_unchanged, as predicted, BUT UNEXPECTED: this test already fails on the unmutated tree (see d), so it does not discriminate S1. With the mutation it fails differently (2 paths: emitted_events list differs, and messages[squad_below_floor_..._2027-11-01_Group(Defender)_3] saved 0 loaded 1).
- F2: finances_tests 90 passed, 2 failed, exactly the predicted ones:
  - after_the_grace_a_seasons_finance_pressure_stops_at_the_cap (:1223) left (64,16,4) right (65,15,4)
  - the_pressure_message_reports_the_charge_actually_made (:1250) left (76,Some("4")) right (77,Some("3"))
  No extra failures.

**Branch:** cloud-run/board-pr5-p3 = starting commit ae5e94e7c56fd180c0873c07b9d51d42fc54c577 + the RESULT.md commit (the merge/checkout was done on a separate local branch and is not pushed).
