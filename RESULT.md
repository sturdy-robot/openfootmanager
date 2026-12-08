Cloud run board-pr6-v3: DONE

Setup: apt libs installed (exit 0); rust 1.95.0 from rust-toolchain.toml (cargo 1.95.0). No npm.
1. origin/feat/board-match-judgement = 83f3388b0c57168bdf1d55b3f16d19a6c126f28f, checked out as local `v`; HEAD 83f3388b0 "fix(board): judge dormant league matches by the same rule". Nothing merged.
2. `cargo fmt --all -- --check` exit 0. clippy `-D warnings` exit 0; clippy `--features mcp -D warnings` exit 0. Only warnings: 12 ts-rs "failed to parse serde attribute".
3. `cargo test --workspace --no-fail-fast` exit 0: 5879 passed, 0 failed, 74 ignored (114 result lines; test-workspace.txt). `cargo test --lib --features mcp --no-fail-fast` exit 0: 1046 passed, 0 failed, 1 ignored (test-mcp.txt). (A first workspace attempt was killed by my own 10-min timeout mid-compile; rerun in full.)
 - `turn::dormant`: 5 passed, 0 failed (dormant_competition_day_plays_due_fixtures_and_updates_standings, ..._ignores_fixtures_on_other_dates, dormant_knockout_draw_is_settled_by_shootout, judged_tests::a_dormant_league_match_is_judged_against_the_scoreline_expectation_it_kicked_off_with, a_dormant_day_from_strengths_found_once_settles_as_rating_each_fixture_does).
 - `board_judgement`: 8 passed, 0 failed. Six names are under board_judgement:: (drift: a_manager_out_of_work_has_no_board_to_drift, every_board_moves_the_same_share_of_the_way_back_to_the_middle; matches: a_club_that_cannot_field_eleven_leaves_its_match_unjudged, the_steps_of_a_season_add_up_to_its_rounded_total, both_boards_weigh_the_same_match_by_the_same_rule, the_stronger_side_is_expected_more_and_each_side_names_its_managers_stint). The other 2 match the filter by name elsewhere; I did not list them.
4. Revert checks (clean tree before/after, restored):
| Mutant | Anchor count | Failed tests | Expected |
|---|---|---|---|
| D1 | 1 | a_dormant_league_match_is_judged_against_the_scoreline_expectation_it_kicked_off_with (4 passed, 1 failed) | yes |
| D2 | 1 | same test (4 passed, 1 failed) | yes |
5. Identity (BOARD_SKIP_USER=1 SEED_FIRST=21 SEEDS=12, release; /tmp/harness.patch 1353 lines; origin/measure/club-ovr = 7cbf785e; patch applied cleanly both trees; ROLLOVER_DRIFT 0.3 count 1 both):
 - (a) 1cbdff138: exit 0, wall 391s, 1 test passed.
 - (b) 83f3388b0: exit 0, wall 374s, 1 test passed.
 - Reference: origin/cloud-run/board-pr6-g1:lambda-0.3.txt.
 - BOARD_AI_SUMMARY lines (12 each): a = g1 identical; b = g1 identical; a = b identical.
 - BOARD_ lines: 122061 in a, b and g1.
 - `diff <(grep '^BOARD_' a) <(grep '^BOARD_' b)` is NOT empty as the unsorted line-order diff: 198 differing lines, all BOARD_AI_DEPARTURE lines, only moved in position (first: `8d7`, `9a9`, `13d12`, `14a14`, ... same lines reordered). Sorted, the diff is empty (0 lines); a vs g1 likewise 0 sorted (357 unsorted diff lines). So content identical, order of departure lines differs between runs.
Note: `git apply --3way` stages changes; I reset with `git reset --hard` rather than `git checkout -- .` alone.
Files: test-workspace.txt, test-mcp.txt, identity-a.txt, identity-b.txt at repo root.
