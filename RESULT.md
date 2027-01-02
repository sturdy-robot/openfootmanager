Cloud run wboard-7-q1-30dec: DONE

Setup OK (apt 0, rustup 1.95.0 0, npm ci 0). Tested 2288a340e (base b1c601140); report branch starts at ae5e94e, the session's start commit. CARGO_INCREMENTAL=0, debug=0, fresh mktemp worktree.

## 1–2. Head
- `cargo fmt --all --check`: exit 0
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: exit 0 (5m4.169s)
- `cargo test --workspace --locked --no-fail-fast`: exit 101 (14m47.963s); 151 result lines, 9115 passed, 3 failed, 104 ignored

| Failing test (ofm_core) | Message | Meaning / commit / kind |
|---|---|---|
| `board_expectations::forecast::tests::the_residual_is_the_fitted_share_of_last_seasons_gap_per_game_over_this_seasons_games` (forecast.rs:933) | printed: `0.2588421052631579` (actual only). Computed expectation from the test, games×0.445×10/38: 0.23421052631578948 | Share of last season's over-performance carried over. 2288a340e. Recorded refitted constant (0.4918) |
| `board_expectations::outcomes::tests::the_fitted_models_expected_points_at_level_and_five_point_gaps` (outcomes.rs:120) | `MatchEngine at +0: 1.5108 / 1.2689` (expects 1.4970 / 1.2613) | Expected points of the fitted models. 2288a340e. Recorded refitted constants |
| `warning_finances_reduce_board_satisfaction_midseason` (finances_tests.rs:1294) | ``assertion `left == right` failed  left: 60  right: 58`` | 106% wage bill docks 2 and sends a warning. 1f946acd3. Rule changed on purpose (wages in 101–110% not charged) |

None of the three looks otherwise worrying.

Hidden behind the first assert (scratch output):
- Outcomes: MatchEngine +5 is 2.0428 / 0.7630 (expects 1.9468 / 0.8333); −5 is 0.9634 / 1.8274 (expects 1.0383 / 1.7275). All Scoreline rows match.
- Finance: satisfaction 60; `finance_board_pressure_` messages 0 (test expects 1); only `wage_over_budget` and `finance_levers` messages exist. Changing 58 alone won't fix it.

## 3. Each commit (checked out in history order)
| Commit | clippy | `test -p ofm_core` | passed / failed / ignored | Failing |
|---|---|---|---|---|
| base b1c601140 | not run | 0 | 5479 / 0 / 9 | none |
| 1f946acd3 | 0 | 101 | 5481 / 1 / 9 | warning_finances |
| 6103c1f16 | 0 | 101 | 5482 / 1 / 9 | warning_finances |
| 2288a340e | 0 | 101 | 5480 / 3 / 9 | all three above |

## 4. Faults (`-p ofm_core`, each exit 101; compared with head's 3 failures)
| Fault | passed / failed | Newly failing |
|---|---|---|
| a `self.overall()` | 5479 / 4 | `board_concern_tests::wages_within_the_policy_cost_the_manager_nothing` (left Warning, right Stable), `…wages_past_the_policy_count_only_when_the_club_cannot_carry_them` (Critical/Stable). warning_finances turns green |
| b weekly net `> 0` | 5479 / 4 | `…wages_past_the_policy…` (line 1916, Critical/Stable) |
| c `>= RUNWAY_WATCH_WEEKS` | 5479 / 4 | `…wages_past_the_policy…` (line 1918, Watch/Critical) |
| d ignore last_places | 5479 / 4 | `mandate::tests::no_board_asks_for_one_of_the_last_places` (20/17) |
| e last_places = 2 | 5477 / 6 | that test (18/17), `the_opening_mandate_asks_for_the_last_safe_place` and `the_weakest_club_is_asked_to_stay_up_not_to_finish_in_the_drop_zone` (both Some(4)/Some(5)) |
| f slope 0.0827 | 5480 / 3 | **none: not caught now.** The outcomes test stops at row +0, which slope doesn't affect. Scratch ±5 rows (1.9708 / 0.8292, 1.0391 / 1.7477) differ from head, so it should catch it once expectations are updated |

All scratch edits were reverted; nothing in the repository's expectations changed.
