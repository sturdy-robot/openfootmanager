Cloud run board-pr4-p3: DONE

Setup: apt libs installed (exit 0); Rust 1.95.0 per rust-toolchain.toml already present; no npm.
Used a fresh clone of sturdy-robot/openfootmanager in the scratchpad.

1. Checkout feat/board-harness-fit @ 9a4948611cacd472e773b6bae64e34c175f95f07; added upstream; fetched; `git merge --no-edit upstream/develop` -> "Already up to date." (exit 0). HEAD: 9a4948611 test(board): a forecast that records its settlement is scored again after a refit (no merge commit).
2. cargo fmt --all -- --check: exit 0.
3. cargo clippy -p ofm_core --all-targets -- -D warnings: exit 0 (only ts-rs "failed to parse serde attribute" warnings from a dependency).
4. cargo test -p ofm_core --lib board_expectations: exit 0, 20 passed; 0 failed; 2455 filtered out.
   cargo test -p ofm_core --lib turn::tests: exit 0, 4 passed; 0 failed; 2471 filtered out.
5. Revert checks (restored with `git checkout -- src-tauri`; `git status --short` empty after each):
   R11: exit non-zero; 19 passed; 1 failed: a_forecast_with_its_settlement_recorded_is_scored_again_after_a_refit. As expected, nothing else.
   R12: exit non-zero; 18 passed; 2 failed: a_forecast_from_an_older_model_is_scored_again_with_this_one, a_forecast_with_its_settlement_recorded_is_scored_again_after_a_refit. As expected, nothing else.
Nothing unexpected.
