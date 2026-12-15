Cloud run ofm-d15-c: DONE

Setup worked: apt libs installed (exit 0), Rust 1.95.0 from rust-toolchain.toml, Node v22.23.5, `npm ci` exit 0.

## PART 1 — tip1 (39973ba30, #1622)
1. `cargo fmt --check`: exit 0, no output. (Step 5 not needed; nothing pushed.)
2. `-p ofm_core --test live_match_manager_tests`: exit 0, `84 passed; 0 failed`; `the_second_role_of_a_plan_is_the_one_confirmation_gives ... ok`.
3. `--lib live_match`: exit 0, `100 passed; 0 failed; 844 filtered out`; `a_swap_missing_a_field_gets_the_substitutions_own_refusal ... ok`, `the_swaps_arrive_as_the_screen_sends_them ... ok`.
4. clippy `--workspace --all-targets --features mcp -D warnings`: exit 0 (5m10s).
6a. Revert (a): FAILED as expected. `live_match_manager_tests.rs:1335`: left `[Some(SweeperKeeper), Some(SweeperKeeper)]`, right `[Some(SweeperKeeper), Some(Standard)]`. Note: the job's call site `self.match_state.arrivals_independently` doesn't compile (helper lives on `self`), so I called `self.arrivals_independently(...)`.
6b. Revert (b): FAILED as expected. `a_swap_missing_a_field_gets_the_substitutions_own_refusal` panicked at src/commands/live_match.rs:4304:63: `a missing field defaults: Error("missing field `playerOnId`", line: 1, column: 21)`.

## PART 2 — tip2 (1f55f18e0, #1623)
7. `npm run build`: exit 0. vitest `src/components/match src/lib src/store`: exit 0, `Test Files 79 passed (79)`, `Tests 1378 passed (1378)`. `format:check`: exit 0, `Checked 1236 files... No fixes applied`. `lint`: exit 0, `Found 157 infos` (no errors). `knip`: exit 0 (two configuration hints: tailwindcss in ignoreDependencies; .css excluded by project).
8. Not needed (format clean); nothing pushed.
9. Revert (useEffect with `withoutRefusedRoles` deleted): exit 1, `2 failed | 32 passed`:
 - useStagedConfirm.test.ts > "drops a staged role the refreshed admitted roles refuse": `AssertionError: expected [ { kind: 'role', playerId: 'c', role: 'AttackingFB' } ] to deeply equal []`.
 - SubstitutionsDialog.test.tsx > "drops a staged role a formation change made invalid, and sends the rest" (line 451): `expect(element).not.toBeInTheDocument()`, found `<span class="font-semibold tabular-nums">#2 Fullback: tactics.playerRoles.Standard → tactics.playerRoles.AttackingFB</span>`.

All reverts restored (`git checkout .`); no code changed on either tip.
