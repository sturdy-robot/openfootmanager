Cloud run board-pr5-p4: DONE

Setup: apt libs installed (exit 0); toolchain 1.95.0 (rust-toolchain.toml) already present with clippy+rustfmt. No npm.
- `git diff --stat 009ea0a..dd5f239`: 3 files, all under src-tauri (end_of_season/mod.rs, squad_floor.rs, tests/end_of_season_tests.rs), 31 insertions, 21 deletions. Nothing outside src-tauri.
- Source: sturdy-robot/openfootmanager feat/board-finance-grace = dd5f23965e509aa96a50b2a8c101e6f788b9453d. `git merge --no-edit upstream/develop`: clean merge, HEAD = 415f10b3afb8ae3b323c50f69d6be91c7b15eda1.

Checks (on 415f10b):
- cargo fmt --check: exit 0
- clippy --workspace --all-targets -D warnings: exit 0
- same with --features mcp: exit 0
- cargo test --workspace --no-fail-fast: exit 0; 113 result lines; passed 5840, failed 0, ignored 73. No failing tests.
- cargo test --lib --features mcp: exit 0; 1018 passed; 0 failed; 1 ignored.

Revert checks (restored with `git checkout -- src-tauri`; tree clean after each):
- Unmutated baseline: the_rollover_warns -> 1 passed; save_round_trip_tests -> 13 passed, 0 failed. No UNEXPECTED failure.
- S1 (line removed): the_rollover_warns_the_users_short_club_as_a_load_would FAILED (0 passed, 1 failed); save_round_trip_tests: a_career_after_the_rollover_loads_back_unchanged FAILED (panic at save_round_trip_tests.rs:784:5; 12 passed, 1 failed). As expected.
- S2 (old placement at end of function): the same two tests FAILED, same results (12 passed, 1 failed in db; panic at :784:5). As expected.

Nothing UNEXPECTED.

Delivery note: branch cloud-run/board-pr5-p4 is based on dd5f239 (the job's checkout commit), not the local merge commit 415f10b, and not the session's starting commit ae5e94e.
