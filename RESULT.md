Cloud run w1885-3-q1-30dec: DONE

Compile fixes: none. Test failures at 2eb2b390a: none. Setup (apt, Rust 1.95.0) worked.

## 1. At 2eb2b390a

| command (`--locked`) | exit | result |
|---|---|---|
| fmt --all --check | 0 | clean |
| clippy --workspace --all-targets -D warnings | 0 | clean |
| clippy -p openfootmanager --features mcp | 0 | clean |
| test --workspace --no-fail-fast | 0 | 148 binaries: 8698 passed, 0 failed, 97 ignored |
| test -p openfootmanager --lib --features mcp | 0 | 1612 passed, 0 failed, 1 ignored |

## 2. Non-test code back to the parent (both compile)

| commit | new test, as committed | reverted |
|---|---|---|
| 09526f95b | passes | FAILS, closing.rs:912: left `Some("2028-03-15")`, right `Some("2028-03-22")` |
| 74ddd9a6a | passes | FAILS, competitions.rs:769: left starts `(16, 75, 99, None)` (worn players), right all `(100, 75, 100, None)` |

`clippy -p ofm_core --all-targets -D warnings`: 09526f95b 0, 74ddd9a6a 0, 2eb2b390a 0.

## 3. Faults on 2eb2b390a (`test -p ofm_core --no-fail-fast`, each exit 101)

Test names: "playoff" = a_playoff_after_the_last_round_gives_its_clubs_their_rest; "mid" = qualifiers_settled_in_the_middle_of_a_campaign_do_not_reach_the_players; "before" = qualifiers_settled_before_their_day_do_not_reach_the_players; "draw-day" = a_qualifier_on_the_day_of_the_draw_still_tires_its_players.

| fault | passed / failed | failing tests |
|---|---|---|
| a | 5275 / 1 | playoff |
| b | 5275 / 1 | playoff |
| c | 5275 / 1 | mid |
| d | 5273 / 3 | draw-day, before, mid |
| e | 5274 / 2 | draw-day, before |

None MISSED. Source restored.

## 4. Timing (release, 4 cores, one job at a time)

No harness or test times `calendar_reconcile` alone or starts with three archived seasons. These two time days (whole day, not just the sweep):

| measure | 31e679764 | 2eb2b390a |
|---|---|---|
| perf_baseline, 30x process_day, ms/day, runs 1/2/3 | 65.060537 / 71.055283 / 68.847653 | 69.03188 / 66.53937 / 69.328549 |
| measure_every_match, followed: season (291 days) | 47.2s | 47.2s |
| followed: busiest day 2033-09-19 (211 matches) | 348.36ms | 340.63ms |
| followed: slowest day 2034-04-17 | 569.36ms | 577.91ms |
| everything: season | 50.0s | 49.2s |
| everything: busiest day | 376.38ms | 372.62ms |
| everything: slowest day | 639.97ms | 632.90ms |

measure_every_match ran once per commit (`a_season_of...`, exit 0); perf_baseline runs all exit 0.
