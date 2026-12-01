Cloud run v1482-c: DONE

Setup: worked. apt deps installed; Rust 1.95.0 (rust-toolchain.toml); `npm ci` exit 0.
Merge: feat/settings-stable-save-copy d739c15c + upstream develop e128a84b058700b358404526cac176d15778f222 → clean, no conflicts (merge commit 02a56e03).

A1. `cargo test --lib stable_save_copy`: exit 0. 24 passed; 0 failed (755 filtered). a_settings_copy_leaves_a_too_new_save_behind_with_its_reason ... ok.
A2. `vitest run src/components/menu`: exit 0. 30 files, 344 tests passed. "lists a too-new career as not copied, with its reason" ok; "explains a Settings copy that could not run" ok.
A3. format:check exit 0 (1142 files); lint exit 0 (156 infos, no errors); knip exit 0 (2 config hints only); build exit 0; `npm test` exit 0: 481 files, 5171 tests passed, 0 failed.
A4. cargo fmt --check exit 0; clippy -D warnings exit 0; clippy --features mcp exit 0.
A5. `cargo test --locked --workspace --no-fail-fast` exit 0: 110 suites, 5585 passed, 0 failed, 70 ignored. `--lib --features mcp` exit 0: 966 passed, 0 failed, 1 ignored.
(My first A5 attempt was killed by the harness' 10-min background limit; I reran it in full with a longer limit, results above.)

B. Revert check (catch → "done" with empty report): vitest menu exit 1, 3 failed | 341 passed (344). Caught by:
- StableSaveCopyPrompt.test.tsx > explains a copy that could not run
- StableSaveCopyPrompt.test.tsx > reads out why the copy could not run
- StableSaveCopyDialog.test.tsx > StableSaveCopyDialog from Settings > explains a Settings copy that could not run
Restored with `git checkout -- .` (tree clean).
