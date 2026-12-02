Cloud run board-pr3-c1: PARTIAL

Setup: worked. apt packages installed, Rust 1.95.0 (rust-toolchain.toml) auto-installed, `npm ci` exit 0.

Sources: fork branch feat/board-state at 81ae204cc08ab5b266aab37c3fa56b98cd39f4fc; `git merge --no-edit upstream/develop` (upstream/develop = 736ce9925) merged with NO conflicts. Merged HEAD = b112ffa6bbd8a4d94a066092c66d4530349042c6. All steps ran on that tree.

SEMANTIC MERGE BREAKAGE: the merged tree does not compile.
```
error[E0063]: missing field `stint_id` in initializer of `domain::manager::ManagerCareerEntry`
  --> crates/ofm_core/src/manager_records.rs:53:45
53 |         None => manager.career_history.push(ManagerCareerEntry {
   |                                             ^^^^^^^^^^^^^^^^^^ missing `stint_id`
error: could not compile `ofm_core` (lib) due to 1 previous error
```
Cause: upstream (47be40c2c, "one team-scoped lookup for a manager's open stint") added a new `ManagerCareerEntry { .. }` initializer in manager_records.rs; PR 3 added a required `stint_id` field to that struct.

a. cargo fmt --check: exit 0 (clean).
b. cargo clippy --locked --workspace --all-targets -D warnings: exit 101, the E0063 error above (only error).
c. same with --features mcp: exit 101, same E0063 error.
d. cargo test --workspace --no-fail-fast: exit 101, compile error E0063 (`ofm_core` lib); no tests ran, so no totals.
e. cargo test --lib --features mcp: exit 101, same E0063; no tests ran.
f. OFM_UPDATE_TS_TYPES=1 cargo test --test wire_types: exit 101, same E0063; nothing regenerated.
   `git diff src/store/generated`:
```
(empty: no diff, because the build failed before generation)
```

Nothing was fixed. Fix needed: add `stint_id` to the initializer at manager_records.rs:53.
