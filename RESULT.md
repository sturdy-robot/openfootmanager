Cloud run cap4: DONE

Setup: worked. apt dev libs installed, Rust 1.95.0 (pinned) installed, Node v22.23.5, `npm ci` exit 0, `node scripts/ensure-page-fixture.mjs` exit 0.
Tree: `job` = 6c1f8f54 (Merge upstream/develop into feat/staff-market-cap), on 76e99b31, 9107c0a7 (#1500), 64d93c42. `git rev-list --count HEAD..FETCH_HEAD` = 0, so no merge needed.

1. Rust
- cargo fmt --check: exit 0
- clippy --workspace --all-targets -D warnings: exit 0
- clippy ... --features mcp -D warnings: exit 0
- cargo test --workspace: exit 0. 110 `test result` lines, 5583 passed, 0 failed, 70 ignored.
  Main targets: db 471 passed/1 ignored; domain 114; engine 114; ofm_core lib 2362 passed/1 ignored; openfootmanager_lib 773 passed/1 ignored; season_harness 107; mcp_e2e 27; mcp_results 26; ofm_cli 32; ofm_sim_bench 21. All integration tests 0 failed.

2. Frontend
- tsc --noEmit: exit 0
- npm run lint: exit 0, "Checked 1142 files... Found 156 infos" (non-null assertion infos, no errors)
- npm run format:check: exit 0, "Checked 1140 files"
- npm run knip: exit 0 (2 config hints: tailwindcss in ignoreDependencies; .css excluded by project)
- npm run build: exit 0
- vitest run src/i18n: exit 0, 13 files, 99 tests passed (Russian positions and locale coverage included)
- npm test: exit 0, 480 files passed, 5161 tests passed, 0 failed (488.73s)

git status --short: empty (clean).
No failures anywhere. Nothing changed in the tree.
