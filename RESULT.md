Cloud run y6: DONE

Setup: apt deps installed (exit 0); Rust 1.95.0 (rust-toolchain.toml) with clippy+rustfmt; `npm ci` exit 0. Nothing was changed or fixed.

## Part 1: tip d5c536d7 (refactor(engine): ... LiveMatchState::squad)
1. cargo fmt --check: exit 0, no output.
2. clippy -p engine --all-targets -D warnings: exit 0.
3. clippy --workspace --all-targets -D warnings: exit 0.
4. cargo test -p engine: exit 0. Summed over all binaries: 345 passed, 0 failed, 1 ignored. Lib: 117 passed. The 3 booked_player tests are ok:
   - a_booked_away_player_substituted_off_keeps_his_card_on_his_side
   - a_booked_home_player_substituted_off_keeps_his_card_on_his_side
   - each_side_keeps_its_own_cards_when_only_one_player_has_gone_to_the_bench
5. cargo test -p ofm_core: exit 0. Summed: 3722 passed, 0 failed, 10 ignored (main lib: 2499 passed, 1 ignored). No FAILED. Only warnings are ts-rs "failed to parse serde attribute".

## Part 2: s1b 1e0b45f7
1. fmt --check: exit 0.
2. clippy --workspace -D warnings: exit 0; with --features mcp: exit 0.
3. test -p engine: exit 0, 346 passed, 0 failed, 1 ignored. These are ok:
   - the 3 team_stats tests (a_snapshot_carries_each_sides_running_figures, the_figures_run_on_as_the_match_goes, the_live_figures_are_the_reports_figures)
   - report::tests::a_report_counts_each_sides_figures_from_the_events
   test -p ofm_core: exit 0, 3722 passed, 0 failed, 10 ignored.
4. npm run knip: exit 0. npm run lint: exit 0 ("Checked 1184 files in 863ms. No fixes applied. Found 156 infos."). npm run build: exit 0. vitest src/components/match: exit 0, Test Files 28 passed (28), Tests 283 passed (283).

Note: the fetched tip is 4995 commits ahead of my start commit ae5e94e7 (the tip contains it). Cherry-picking d5c536d7 onto ae5e94e7 conflicted (live_match/mod.rs, snapshot.rs). cloud-run/y6 is therefore based on the tip d5c536d7 plus this commit.
