Cloud run y16: DONE

Setup: worked. apt deps installed (exit 0), Rust 1.95.0 per rust-toolchain.toml, Node v22.23.5, `npm ci` exit 0 after each checkout. No disk problem.

PART 1 (tip 5b3257475), all exit 0:
- format:check 0 (no files reported, so no biome commit and no `cloud-art/y16` push)
- lint 0
- knip 0
- build 0
- npm test 0: Test Files 514 passed (514); Tests 5535 passed (5535); 0 failures
- vitest run src/i18n 0: Test Files 14 passed (14); Tests 101 passed (101)
- cargo fmt --check 0
- clippy --locked -D warnings 0 (Finished `dev` profile in 5m 51s)
- cargo test -p engine role_after_coming_on 0: 5 passed; 0 failed (124 filtered out)

PART 2 (build, then vitest src/components/match src/i18n src/services), all exit 0:
- r3s4: build 0; 78 files, 613 tests passed
- r3s5: build 0; 76 files, 575 tests passed
- r3s5b: build 0; 78 files, 585 tests passed

PART 3 (copies of the tip in /tmp/rvN; nothing committed or pushed). Every mutant was caught:
- M2c: 2 failed | 32 passed. FAIL "cannot be discarded or escaped while a confirmation is in flight" (SubstitutionsDialog.test.tsx); FAIL "cannot confirm or discard from the leave prompt while a confirmation is in flight" (ChangesTray.test.tsx)
- M5: 1 failed | 20 passed. FAIL "lets go of the selection after a confirmation"
- M8: 1 failed | 7 passed. FAIL "hands the page the snapshot of a confirmed substitution"
- M9: 1 failed | 7 passed. FAIL "shows the first half's figures from the engine in a summary card"

No failing tests in the baseline, so no stacks to report. The mutated tests were not examined for their messages. The ChangesTray.tsx line 129 `disabled={busy}` was left alone (not one of the two named).
