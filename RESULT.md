Cloud run deps-gates-r3-30dec: DONE

Setup OK (apt, rustc 1.95.0, npm ci, npm run build). Head 5a790b106; develop e587fa43 (29 commits past merge-base bf37f9c17).

1. `cargo check --locked --workspace`: d17c06150 0, 4b6649fa7 0, faccc9999 0, 5a790b106 0.
2. `cargo clippy ... --all-targets -- -D warnings`: exit 0, no errors.
3. `cargo test ... --no-fail-fast`: exit 0; 127 suites, 6663 passed, 0 failed, 85 ignored.
4. All 14 tests opening the v0.2.0 fixture: ok. No v0.1/alpha fixtures exist.
- v020_save_loads: a_v020_save_is_listed, a_v020_career_loads_as_it_was_saved, a_v020_career_survives_a_save_in_this_build, a_v020_career_copies_and_becomes_a_second_career_after_play_there, an_old_careers_first_rollover_does_not_cut_on_a_journal_it_does_not_have
- index_rebuild_reads_only: a_rebuild_lists_an_older_save_without_upgrading_it, listing_a_refused_older_save_leaves_it_as_it_was, an_older_save_a_rebuild_listed_still_loads, a_rebuild_neither_lists_nor_changes_a_linked_save, a_read_of_the_folder_neither_lists_nor_changes_a_linked_save, a_rebuilt_entry_carries_the_original_files_checksum, a_rebuild_judges_whether_a_copy_loads_before_migrating_it
- save_index_manager: a_save_whose_check_fails_to_write_is_named_not_dropped, a_refused_save_whose_migration_cannot_write_is_named_not_dropped
The 19 legacy_migration tests (saves.db built in code) also ok.

Round trip (develop creates, 14 days; branch re-saves; develop loads it, exit 0, and re-saves): integrity_check ok every time (SQLite 3.46.0/3.54.1); 28 tables, 18913 rows. Not literally identical, but develop alone differs the same way: timestamps, rumour autoincrement ids (and sqlite_sequence), teams JSON key order; the first re-save also changes game_meta board_json/world_history_json. Ignoring timestamps, ids and key order: branch re-save vs develop re-save, and both vs develop's final re-save, have no differences. Empty here: transfer_log, match stats.
Extra 90-day career (140 team, 1779 player match stats): branch re-save vs develop re-save, and both final develop re-saves, no differences. transfer_log stayed empty; an injected row is dropped on load+save by both versions, so the changed fee code is covered only by test_league_transfer_log_roundtrip (ok).

5. Release, 5 runs, median ms (two rounds):

| | load | save |
|---|---|---|
| develop | 246.381, 234.135 | 305.336, 322.319 |
| branch | 246.692, 241.073 | 293.927, 302.003 |
