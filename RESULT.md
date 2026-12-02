Cloud run board-pr2b-display: PARTIAL

Setup: worked (apt libs installed, Rust 1.95.0 via rust-toolchain.toml, `npm ci` ok).
Source: feat/club-ovr-display @ 6dca51871f16336743dfeb5a4265232f15778bb2 + `git merge --no-edit upstream/develop` -> clean merge, HEAD 0752a16b1cc09062cf923daa6c3a4342650a64db. No fixes applied.

Rust (all FAIL except a, f):
- a. cargo fmt --check: exit 0.
- b. clippy -D warnings: exit 101. E0308 at crates/ofm_core/tests/text_determinism_tests.rs:61:23 `strength: 40.0 + f64::from(n)` expected `Option<f64>`, found `f64` (strength is now Option<f64>; test not updated).
- c. clippy --features mcp: exit 101, same single error.
- d. cargo test --workspace --no-fail-fast: exit 101. Build aborted on the same error, so 0 tests ran (0 "test result" lines). No totals.
- e. cargo test --lib --features mcp: exit 101. 2 compile errors E0308 (expected `Option<f64>`, found floating-point number) at src-tauri/src/mcp_server/tools_impl/info.rs:1288:35 and :1292:35. 0 tests ran.
- f. wire_types did not fail in (d) (it never ran). Run directly: `cargo test --test wire_types` exit 0, 9 passed, 0 failed. Wire types match.

Frontend (all pass):
- g. biome --version 2.5.5; format:check exit 0 (1152 files, no fixes).
- h. lint exit 0 (1154 files; 156 infos, no errors).
- i. knip exit 0 (2 config hints only).
- j. build exit 0.
- k. npm test exit 0: Test Files 487 passed (487); Tests 5291 passed (5291).
- l. vitest src/i18n exit 0: 13 files, 99 tests passed.

Conclusion: Rust test code (ofm_core text_determinism_tests.rs:61, mcp_server info.rs:1288/1292) does not compile against Option<f64> `strength`; this blocks clippy and all Rust tests. Likely a merge interaction with upstream/develop.
