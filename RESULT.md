Cloud run board-pr3-p11: DONE

Setup: worked. apt libs installed (exit 0); rustup installed pinned 1.95.0 (clippy, rustfmt). No npm.
1. Checked out feat/board-state @ 7f7c5e365b461be2612bc33b9f1f53639cfe98c7; added upstream, fetched develop; `git merge --no-edit upstream/develop` exit 0 (clean, 22 files, +2891/-77). Merged HEAD: ebfe03d799a9811e6f347cbf0b82352fbe39d072.
2. cargo fmt --all -- --check: exit 0. cargo clippy --workspace --all-targets -- -D warnings: exit 0 (only ts-rs "failed to parse serde attribute" warnings).
3. cargo test -p ofm_core --no-fail-fast: exit 0. Lib: 2479 passed; 0 failed; 1 ignored. All 40 test binaries/doctests "ok", 0 failed anywhere.
4. R32 (forecast.rs `Some(clubs) => late_forecasts(...)` -> `Some(_clubs) => Vec::new()`; 1 match replaced):
 - `--lib board_expectations`: exit 101, 15 passed, 1 failed:
   board_expectations::forecast::tests::a_club_rated_after_its_edition_was_issued_gets_its_forecast_and_the_others_keep_theirs
 - `--lib turn::tests`: exit 101, 3 passed, 1 failed:
   turn::tests::a_club_short_of_a_side_on_the_day_its_league_is_forecast_gets_its_forecast_once_whole
 Failing tests are exactly the two expected; nothing UNEXPECTED.
 Restored with `git checkout -- src-tauri`; tree confirmed clean.

Note: the result branch is based on the session's starting commit ae5e94e, not the merged HEAD.
