Cloud run board-10a-r2c-23dec: DONE

Setup: worked. `apt-get update && install` of the four libs exit 0; rustc/cargo 1.95.0. npm not used.
A1: origin/feat/board-explanation = `bdcefb0e7d335beea41fc0e4a229c7537e039e98` (matches expected).

A2 `cargo test -p ofm_core --test finances_tests board_support`: exit 0, 125s; 7 passed, 0 failed, 0 ignored, 98 filtered out.

| Test | Result |
|---|---|
| board_support_below_satisfied_is_recorded_as_finance_pressure | ok |
| board_support_is_charged_inside_the_seasons_finance_envelope | ok |
| board_support_is_keyed_on_the_users_league_season_not_the_mirror | ok |
| board_support_in_the_grace_still_costs_its_full_charge | ok |
| request_board_support_can_recover_runway_without_random_events | ok |
| request_board_support_rejects_second_support_package_in_same_season | ok |
| request_board_support_recovers_cash_crisis_and_applies_board_costs | ok |

`cargo fmt --all -- --check`: exit 0, 2s, no output.
`cargo clippy --locked -p ofm_core --all-targets -- -D warnings`: exit 0, 38s. 9 non-fatal "warning: failed to parse serde attribute" (ts-rs notes).

V10: anchor count 1; test exit 101, 41s; 6 passed, 1 failed (expected failure, mutant caught). Restored with `git checkout --`; tree clean.

Failure verbatim:
```
---- board_support_below_satisfied_is_recorded_as_finance_pressure stdout ----

thread 'board_support_below_satisfied_is_recorded_as_finance_pressure' (5990) panicked at crates/ofm_core/tests/finances_tests.rs:461:5:
assertion `left == right` failed
  left: (-12, 0)
 right: (-12, -4)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
