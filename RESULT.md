Cloud run board-pr1e-clubovr: DONE

Setup: worked. apt libs installed (exit 0); Rust 1.95.0 from rust-toolchain.toml already present; no npm steps.
Sources: cloned fork, feat/club-ovr @ 051fdb1fb4bb8ccc61196d516083365972a6472f; `git merge --no-edit upstream/develop` = clean, exit 0. Merged HEAD (local only, not pushed): 48077cd90f316441a5b3fc9de9117d92130d8be3. All steps ran on it.

Preflight (nothing fixed):
- a. cargo fmt --check: exit 0.
- b. clippy --locked --workspace --all-targets -D warnings: exit 0 (only ts-rs "failed to parse serde attribute" warnings, not denied).
- c. same with --features mcp: exit 0.
- d. cargo test --workspace --no-fail-fast: exit 0. 5659 passed; 0 failed; 72 ignored (112 suites).
- e. cargo test --lib --features mcp: exit 0. 997 passed; 0 failed; 1 ignored.

Revert check R11 (squad_ovr: first_choice_eleven_fielded( -> first_choice_eleven( ), `-p ofm_core --lib club_rating`:
- Build did not stop: only `warning: function first_choice_eleven_fielded is never used`, so no #[allow(dead_code)] rerun needed.
- 5 passed, 1 failed. FAILED: club_rating::tests::today_fields_the_healthy_players_before_the_injured (and only it) = as expected.
- Restored with `git checkout -- src-tauri`; `git status --short` empty.

Branch note: cloud-run/board-pr1e-clubovr = 051fdb1 + this RESULT.md commit (the merge commit is not included).
