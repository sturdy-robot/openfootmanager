Cloud run board-pr5-p2: DONE

Setup: apt libs + `npm ci` OK; Rust 1.95.0 from rust-toolchain.toml. Source ae287f88 + `merge upstream/develop` (1f046b11): clean merge, HEAD 53c99503.

Preflight (merged tree)
- a fmt --check: 0
- b clippy -D warnings: 0
- c clippy --features mcp: 0
- d workspace test --no-fail-fast: 101; 5807 passed, 1 failed, 73 ignored. Failing: db `save_round_trip_tests::a_career_after_the_rollover_loads_back_unchanged`: "game.emitted_events differs; game.messages[squad_below_floor_26f2073e-4b7b-4c9d-8d3a-f1b29e5cf6ca_2027-11-01_Group(Defender)_3]: saved 0 loaded 1"
- e lib --features mcp: 0; 1000 passed, 1 ignored
- f wire types match
- g biome 2.5.5; format:check 0 (1168 files)
- h lint 0; i knip 0; j build 0
- k npm test 0: 491 files, 5319 tests passed
- l vitest src/i18n 0: 13 files, 99 tests passed

Revert checks (each restored; `git status --short` empty)
- F6: only board_support_is_charged_inside_the_seasons_finance_envelope fails (91 pass, 1 fail). As expected.
- F7: board_support_is_charged_inside_the_seasons_finance_envelope and board_support_in_the_grace_still_costs_its_full_charge fail (90 pass, 2 fail). As expected.
- finances::gate: 19 passed, 0 failed; every_clubs_gates_read_at_once_match_each_clubs_own_forecast ok.

Round-trip A/B (db save_round_trip_tests)
- A (feat/board-state 6655ceb6 + develop = efa2118b, own target dir): 13 passed, 0 failed.
- B (this branch, merged): 12 passed, 1 failed, the test above. Deterministic (fails on 3 rebuilds).
- Caveat: sharing one target dir between worktrees made some runs reuse the other tree's binary and look green. Both results above come from clean builds.

Cause (diagnostic prints added temporarily, then reverted)
- The club is the harness user's own club, 26f2073e. Its manager is `save-round-trip-manager`, so no AI manager is involved.
- B: that manager keeps the job through 2027-11-01. On the last day before the rollover the club has Defender 4, Forward 6, Goalkeeper 2, Midfielder 5 (shortfall []). After `advance_to_next_season` it has Defender 3 (shortfall [Group(Defender),1]); the save date is 2027-11-01, the message date is the same day.
- The rollover drops the defender: `end_of_season/mod.rs:882` apply_seasonal_aging retires players. `plan_every_ai_squad` rebuilds AI clubs only. The user's club is never checked after the rollover, because the turn's check (`squad_floor.rs:276` keep_squads_at_the_floor, from `turn/mod.rs:205`) runs before it.
- The load repair `squad_floor.rs:301` repair_squads_on_load (called at `db/src/save_manager.rs:367`) then finds the shortfall and calls `squad_floor.rs:485` warn_user_club_is_short, which emits `squad_below_floor_...` (line 528) and the `squad_floor_state:` marker. The saved game has neither, hence the diff in messages and emitted_events.
- A: the same user manager is sacked on 2027-08-02 (career_history end_date), so `manager.team_id` is None and no user-club warning exists. A passed because the user was unemployed, not because the bug was absent. This PR's finance grace and cap keep the user's manager in post.

Smallest fix (not applied): at the end of `apply_season_end_squad_turnover` (after plan_every_ai_squad) call `warn_user_club_is_short` for the user's club, so the save already carries the message and marker. Alternatively make the test's load-settle step tolerate it. The first is the real fix.
