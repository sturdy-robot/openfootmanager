Cloud run board-pr4-p5: DONE

Setup: apt libs (webkit2gtk-4.1, gtk-3, rsvg2, ayatana-appindicator3) installed, exit 0. Rust 1.95.0 from rust-toolchain.toml worked. No npm.

1. Clone sturdy-robot/openfootmanager, checkout feat/board-harness-fit @ 010ad0efaa937ac7a7d9371590efbcd618637fcf; `git merge --no-edit upstream/develop` -> exit 0, clean merge (22 files, +2891/-77). Merge HEAD: f34378df9ffe5f1c48d5138fa45cf369b5816d1c
2. cargo fmt --all -- --check: exit 0
   cargo clippy --workspace --all-targets -- -D warnings: exit 0
   cargo clippy --workspace --all-targets --features mcp -- -D warnings: exit 0
3. cargo test --workspace --no-fail-fast: exit 0. 114 suites; passed=5833 failed=0 ignored=74. No failing tests. (First attempt was killed by the 30-min background limit mid-compile; rerun completed.)
4. Revert (forecast.rs filter line replaced by empty line): `cargo test -p ofm_core --lib board_expectations` exit 101, "22 passed; 2 failed; 2466 filtered out".
   Failing, exactly as expected:
   - board_expectations::forecast::tests::an_edition_that_is_over_is_never_forecast (panic forecast.rs:607)
   - board_expectations::forecast::tests::a_club_rated_after_its_edition_is_over_gets_no_forecast (panic forecast.rs:643)
   Restored with git checkout; git status clean.

Note: this RESULT branch is based on the session's starting commit ae5e94e (the workspace checkout), not on the merge in the scratch clone.
