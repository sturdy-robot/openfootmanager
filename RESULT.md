Cloud run board-pr3-p2: PARTIAL

Setup: worked (apt libs, Rust 1.95.0 via rust-toolchain.toml, npm ci). Branch feat/board-state @ 533a8d6af7b7e7f3b596f0fcad68a15a1f0a8dc4; `git merge --no-edit upstream/develop` merged cleanly (no conflicts). Merged HEAD: c9625842a95b3b563cbc58e599a2d5b18eae9b06.

Preflight (nothing fixed):
- a. cargo fmt --check: exit 0
- b. clippy -D warnings: exit 0
- c. clippy --features mcp -D warnings: exit 0
- d. cargo test --workspace --no-fail-fast: exit 0; 5702 passed, 0 failed, 72 ignored (112 suites)
- e. --lib --features mcp: exit 0; 999 passed, 0 failed, 1 ignored
- f. wire types: wire_types test passed in (d) -> wire types match
- g. biome 2.5.5; format:check exit 0 (1157 files)
- h. lint: exit 0 (156 infos)
- i. knip: exit 0 (2 config hints only)
- j. npm run build: **FAILED, exit 2** — 10 errors, all TS2353 in src/dev/pageHarness/fixture.generated.ts (lines 75,94-102): `'"stint_id"' does not exist in type 'ManagerCareerEntry'`. Cause: hand-written `interface ManagerCareerEntry` in src/store/types.ts:604 lacks `stint_id`, while generated src/store/generated/ManagerCareerEntry.ts has `stint_id?: number`.
- k. npm test: exit 0; 489 files passed, 5304 tests passed
- l. vitest src/i18n: exit 0; 13 files, 99 tests passed

Revert checks (tree restored after each; no tracked modifications):
- R15: FAILED a_new_career_starts_every_stint_on_its_first_day (as predicted; 8 passed, 1 failed)
- R16: FAILED a_new_career_forgets_the_stint_ids_of_the_old_one (as predicted; 8 passed, 1 failed)
- R17: FAILED save_manager::tests::a_new_career_from_a_save_does_not_inherit_the_old_boards_history (as predicted; 4 passed, 1 failed)
No ANCHOR MISSING, nothing UNEXPECTED.

Note: result branch is based on 533a8d6 (pre-merge), not the merge commit.
