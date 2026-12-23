Cloud run ofm-d23-a: DONE

Setup OK: apt, Rust 1.95.0, Node v22.24.0, `npm ci`. Tip 8b5a54fef. All reverts restored.

1.
- `npm run build`: exit 0, "✓ built in 1.31s" 224s.
- vitest `src/components/match src/lib`: exit 0, 43s, "Test Files 76 passed (76)", "Tests 1333 passed (1333)", no failures.
- `npm run format:check`: **exit 1**, 1s, "Found 1 error", `SubstitutionsDialog.test.tsx` (lines 449-452).
- `npm run lint`: exit 0, 1s, "Found 157 infos."
- `npm run knip`: exit 0, 2s, "Configuration hints (2)": tailwindcss, .css.

2.
- `cargo fmt --check`: exit 0, 4s.
- `live_match_manager_tests`: exit 0, 127s, "85 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out"; `the_roles_offered_follow_the_slot_after_a_formation_change ... ok`.
- clippy `-D warnings`: exit 0, 37s (ts-rs "failed to parse serde attribute" warnings).

3. Formatters exit 0. `git diff --stat`: `src/components/match/substitutions/SubstitutionsDialog.test.tsx | 5 +----` / `1 file changed, 1 insertion(+), 4 deletions(-)`. Pushed 511a6d7fd to `cloud-art/ofm-d23-a`. Re-runs: format:check exit 0, cargo fmt exit 0.

4. Run on 8b5a54fef (unformatted; line numbers refer to it). All three failed as expected.

(a1) exit 1, "1 failed | 26 skipped (27)": "offers the new slot's roles after a formation change, in the preview and the Shape tab"
```
AssertionError: expected [ Array(2) ] to deeply equal [ Array(2) ]
- Expected
+ Received
  [
    "tactics.playerRoles.Standard",
-   "tactics.playerRoles.Stopper",
+   "tactics.playerRoles.AttackingFB",
  ]
SubstitutionsDialog.test.tsx:459:23
```
(a2) exit 1, "1 failed | 26 skipped (27)": "drops a staged role a formation change made invalid, and sends the rest"
```
Error: expect(element).not.toBeInTheDocument()

expected document not to contain element, found <span
  class="font-semibold tabular-nums"
>
  #2 Fullback: tactics.playerRoles.Standard → tactics.playerRoles.AttackingFB
</span> instead
SubstitutionsDialog.test.tsx:483:52
```
(b) exit 101, "0 passed; 1 failed; 0 ignored; 0 measured; 84 filtered out": `the_roles_offered_follow_the_slot_after_a_formation_change`
```
panicked at crates/ofm_core/tests/live_match_manager_tests.rs:1320:5:
assertion failed: after[&right_back].contains(&engine::PlayerRole::Stopper)
```
