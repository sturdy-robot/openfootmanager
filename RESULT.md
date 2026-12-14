Cloud run board-1600-r2-14dec: DONE

**Setup:** worked. apt libs installed; Rust 1.95.0 (rust-toolchain.toml); Node default was v22.23.5, installed lts/* = v26.15.0 (npm 11.21.3) and used it for all frontend gates. Biome 2.5.5 (not 0.3.3).
**Tree:** origin/feat/board-grace = 6b4fa4369e309f600f39f5dc9b3758284b4e91f2 (as expected). `git merge --no-edit upstream/develop` did NOT say "Already up to date": it merged 9 files. Tested HEAD = 9a7ec6a66b96118bc11aa9eff056266452297b33; upstream/develop = 79a55be60853214cc884dc1e9fe3cd11635fd579. Merged commits: PRs #1604, #1593, #1591, #1603, #1588 and their commits (updater pubkey/install-flake, rename-preset test, missing calibration set, penalty-kick count).

| Gate | Command | Exit | Counts |
|---|---|---|---|
| fmt | cargo fmt --all -- --check | 0 | clean |
| clippy | --locked --workspace --all-targets -D warnings | 0 | clean |
| clippy mcp | same + --features mcp | 0 | clean |
| tests | cargo test --workspace --no-fail-fast | 0 | 6041 passed / 0 failed / 77 ignored |
| tests mcp | cargo test --lib --features mcp --no-fail-fast | 0 | 1104 / 0 / 1 |
| wire_types | cargo test --manifest-path src-tauri/Cargo.toml --test wire_types | 0 | 9 / 0 / 0 |
| named | firing | 0 | 21 passed, incl. the_users_sacking_closes_his_board_stint |
| named | board_state | 0 | 17 passed, incl. an_incumbent_adopted_with_no_career_entry_is_past_the_grace, the_judged_count_survives_the_pruning_of_old_stints |
| named | world::build | 0 | 12 passed, incl. a_world_built_with_an_incumbent_and_no_career_entry_has_him_past_the_grace, a_world_built_with_a_manager_in_post_gives_the_board_his_stint |
| named | end_of_season_tests ...survive_the_rollover | 0 | 1 passed |
| named | board_judgement | 0 | 16 passed |
| named | turn_tests process_day_keeps_an_ai_manager... | 0 | 1 passed |
| named | db the_board_state_survives_a_save_and_a_fresh_load | 0 | 1 passed |
| npm ci | | 0 | |
| format:check | | 0 | 1194 files |
| lint | | 0 | 156 infos, no errors |
| knip | | 0 | 2 config hints only |
| build | | 0 | |
| npm test | | 0 | 506 files, 5485 tests passed |
| vitest src/i18n | | 0 | 14 files, 101 tests passed |

**Failures:** none in any gate. `git status --short` after the frontend: no tracked-file changes (only untracked test-mcp.txt, test-workspace.txt).

**Revert checks** (every anchor matched exactly once; tree restored after each):

| id | anchor count | failed tests | expected failed? |
|---|---|---|---|
| G1 | 1 | firing: an_ai_manager_has_the_same_grace_as_the_user, the_user_is_not_sacked_in_a_stints_first_ten_league_matches; turn_tests: process_day_keeps_an_ai_manager_in_a_stints_first_ten_league_matches | yes (all 3) |
| G2 | 1 | the_user_is_sacked_once_ten_league_matches_are_judged, an_ai_manager_has_the_same_grace_as_the_user, plus unexpected extra the_users_sacking_closes_his_board_stint | yes (both expected; 1 extra) |
| G3 | 1 | a_spell_under_way_before_the_count_is_past_its_grace | yes |
| W1 | 1 | the_user_is_not_sacked_in_a_stints_first_ten_league_matches | yes |
| C1 | 1 | a_judged_league_match_counts_for_both_stints_even_when_it_moves_no_board | yes |
| C2 | 1 | same as C1 | yes |
| O1 | 1 | a_stint_opened_at_an_appointment_counts_from_nought, a_stint_its_spell_backdates_is_past_its_grace, the_judged_count_survives_the_pruning_of_old_stints | yes (+1 extra: pruning test) |
| O2 | 1 | board_state: a_manager_adopted_in_post_since_before_today_is_past_the_grace, an_incumbent_adopted_with_no_career_entry_is_past_the_grace; world::build: a_world_built_with_an_incumbent_and_no_career_entry_has_him_past_the_grace | yes (all 3) |
| O3 | 1 | a_stint_its_spell_backdates_is_past_its_grace | yes |
| A1 | 1 | board_state: an_incumbent_adopted_with_no_career_entry_is_past_the_grace; world::build: a_world_built_with_an_incumbent_and_no_career_entry_has_him_past_the_grace | yes, nothing else |
| R1 | 1 | the_judged_league_matches_of_a_running_stint_survive_the_rollover | yes |

No compile errors in any revert check.
