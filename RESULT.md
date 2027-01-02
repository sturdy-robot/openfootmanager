Cloud run w595-contract-3-q1-30dec: DONE

Setup worked (apt, Rust 1.95.0, `npm ci`). Tested 2ffc0476a (parent bf4eba065). Env: CARGO_INCREMENTAL=0, DEV/TEST_DEBUG=0. Cargo used `--manifest-path src-tauri/Cargo.toml`.

1. At 2ffc0476a
- `cargo clippy -p ofm_core -p ofm-cli --all-targets --locked -- -D warnings`: exit 0, 76s (ts-rs "failed to parse serde attribute" notes printed).
- `cargo test -p ofm_core -p ofm-cli --locked --no-fail-fast`: exit 0, 277s. 44 result lines: 5589 passed, 0 failed, 9 ignored. ofm_core lib: 4021 passed, 1 ignored.
- `npm exec --no -- vitest run src/i18n` (used instead of `npx --no-install`): exit 0. Test Files 20 passed (20), Tests 181 passed (181).
- Failing tests: none.

2. New test on parent's code (all files from bf4eba065; diff to parent is only the 47 test lines)
- `cargo test -p ofm_core --locked --no-fail-fast a_league_that_is_too_long_hides_no_other_problem`: exit 101, 0 passed, 1 failed, as required.
- panicked at league_length.rs:390:9: assertion `left == right` failed
  left: ["be.error.package.tooManyLeagueLegs"]
  right: ["be.error.package.tooManyLeagueLegs", "be.error.competitionDef.invalidGroupQualification"]

3. Fault `.all(is_too_long)` -> `.all(|_| true)` in definition_findings
- `cargo test -p ofm_core --locked --no-fail-fast`: exit 0, 219s. 5487 passed, 0 failed, 9 ignored; ofm_core recompiled.
- Failing tests: NONE. The fault SURVIVED: no ofm_core test catches it.

Code restored afterwards; worktree clean. No expectation changed.
