Cloud run save-index-hardening-15dec: DONE

Setup: apt Tauri libs OK; Rust 1.95.0 (rust-toolchain.toml) OK; `npm ci` exit 0; one CARGO_TARGET_DIR. Fork branch fetched (252336c0e test, da5dd218f fix on c69a94704).

1. RED @252336c0e
- `-p db --test index_rebuild_reads_only`: exit 101, 1 passed / 3 failed.
  - a_rebuild_lists_an_older_save_without_upgrading_it: index_rebuild_reads_only.rs:69 `assertion left == right failed`
  - a_rebuild_neither_lists_nor_changes_a_linked_save: :105 `assertion failed: listed.is_empty()`
  - a_read_of_the_folder_neither_lists_nor_changes_a_linked_save: :131 `assertion left == right failed`
  - an_older_save_a_rebuild_listed_still_loads: ok
- `-p db --lib save_index::`: exit 101, 22 passed / 1 failed: an_index_write_replaces_the_file_rather_than_rewriting_it (save_index.rs:752 left == right). an_index_write_leaves_no_other_file: ok.
  Matches expectation.

2. GREEN @da5dd218f: compiles. Integration exit 0 (4 passed); `save_index::` exit 0 (23 passed). (First GREEN lib run failed on stale shared-target artifact, panic at RED line 752; after `touch` of sources and one rerun all passed.)

3. MUTATIONS (da5dd218f, each in its own worktree, discarded): all 4 caught.
- a `!path.is_file()`: integration exit 101, a_rebuild_neither_lists_nor_changes_a_linked_save fails (3 pass/1 fail); lib 23 pass.
- b `validate_db_file(path)`: a_rebuild_lists_an_older_save_without_upgrading_it fails; lib 23 pass.
- c `check_loadable(path)`: a_rebuild_lists_an_older_save_without_upgrading_it fails; lib 23 pass.
- d plain `fs::write`: integration 4 pass; lib 22 pass / 1 fail: an_index_write_replaces_the_file_rather_than_rewriting_it.

4. PREFLIGHT @da5dd218f
- cargo fmt --check: exit 0
- workspace tests --no-fail-fast: exit 0; 6277 passed, 0 failed, 80 ignored (121 suites)
- `--lib --features mcp`: exit 0; 1151 passed, 0 failed, 1 ignored
- clippy -D warnings: exit 0; with `--features mcp`: exit 0
- cargo machete: SKIPPED (`cargo install cargo-machete --locked` exit 101)
- Cargo.lock diff c69a94704..da5dd218f: exit 0 (no change)
- npm test: exit 0; 526 files passed, 5707 tests passed (668s)
- npm run build: exit 0
