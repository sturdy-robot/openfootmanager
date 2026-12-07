Cloud run board-pr3-p8: DONE

Setup: apt deps installed; Rust 1.95.0 (pinned) installed; `npm ci` ok. Everything built.
Sources: fork branch feat/board-state @ ec1186192344583102b3504f13f1e8826e1617c9. `git merge --no-edit upstream/develop` → "Already up to date" (upstream/develop is an ancestor). HEAD = ec1186192344583102b3504f13f1e8826e1617c9. Nothing was fixed.

Preflight:
- a fmt --check: exit 0
- b clippy -D warnings: exit 0
- c clippy --features mcp -D warnings: exit 0
- d cargo test --workspace --no-fail-fast: exit 0. 5772 passed, 0 failed, 73 ignored (113 suites). No failing tests.
- e cargo test --lib --features mcp: exit 0. 999 passed; 0 failed; 1 ignored.
- f wire types: wire types match (the_checked_in_typescript_matches_the_rust_wire_types ok).
- g biome --version: 2.5.5. format:check: exit 0 (Checked 1161 files, no fixes).
- h npm run lint: exit 0 (Checked 1163 files; 156 infos, no errors).
- i npm run knip: exit 0 (2 configuration hints only: tailwindcss ignoreDependencies, .css extension).
- j npm run build: exit 0 (built in 2.76s).
- k npm test (run after all cargo steps): exit 0. Test Files 490 passed (490); Tests 5308 passed (5308). No re-runs needed.
- l vitest run src/i18n: exit 0. 13 files, 99 tests passed.

Revert checks:
- R26 (board_state.rs: `.ensure_open_career_entry(&club_id, &club_name, &today);` → `.full_name();`): anchor found exactly once. Cargo exit 101, 11 passed, 1 failed. FAILED: board_state::tests::restarting_an_employed_users_career_names_his_stint (as expected; no unexpected failures). Restored with `git checkout -- src src-tauri`; `git status --short` clean.
