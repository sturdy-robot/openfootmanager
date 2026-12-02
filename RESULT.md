Cloud run cap7: DONE

Setup worked: apt deps installed (exit 0), Rust 1.95.0 per rust-toolchain.toml, Node v22.23.5, `npm ci` exit 0, `ensure-page-fixture.mjs` exit 0 (wrote fixture.generated.ts, 668 KB).
Start: job = 8a3e1987 (Merge upstream/develop into feat/staff-market-cap); previous: 2aad9151, b8f6848d.
`git rev-list --count HEAD..FETCH_HEAD` (upstream develop) = 0, so no merge needed.

1. Backend
- cargo fmt --check: exit 0
- clippy --workspace --all-targets -D warnings: exit 0
- clippy ... --features mcp -D warnings: exit 0
- cargo test --workspace --no-fail-fast: exit 0; 110 "test result" lines, summed 5598 passed, 0 failed, 70 ignored. Failures: none. (My first attempt, without --no-fail-fast, was killed at the 30-min background limit during compilation; it was rerun to completion.)
- cargo test --lib --features mcp: exit 0; 970 passed, 0 failed, 1 ignored.

2. Frontend
- tsc --noEmit: exit 0
- npm run lint: exit 0 (156 infos, 0 errors; "Checked 1144 files")
- npm run format:check: exit 0 (1142 files, no fixes)
- npm run knip: exit 0 (2 config hints only: tailwindcss in ignoreDependencies; .css extension)
- npm run build: exit 0 ("built in 1.30s")
- vitest run src/i18n: exit 0; 13 files, 99 tests passed
- npm test: exit 0; 481 files, 5173 tests passed, 0 failed; duration 381.43s

No failures, nothing fixed or changed in code.
