Cloud run board-1600-r1-14dec: PARTIAL

Setup worked: apt libs installed; Rust 1.95.0 (rust-toolchain.toml); container Node was v22.23.5, lts/* is v26.15.0 so I installed v26.15.0 (npm 11.21.3) and ran every frontend gate on it (v22 gave identical results). Biome 2.5.5 (not 0.3.3).

Source: `pre` = origin/feat/board-grace 691d5017eeb141fd53c0d57577ce7c0604c090ff. `git merge --no-edit upstream/develop` -> "Already up to date." HEAD 691d5017eeb141fd53c0d57577ce7c0604c090ff; upstream/develop 49118f823d47405a252549edad127206364959d0. No failing tests anywhere.

## Gates
| gate | command | exit | counts |
|---|---|---|---|
| fmt | cargo fmt --all -- --check | 0 | |
| clippy | cargo clippy --locked --workspace --all-targets -- -D warnings | 0 | |
| clippy mcp | ... --features mcp -- -D warnings | 0 | |
| workspace tests | cargo test --workspace --no-fail-fast | 0 | 6039 passed, 0 failed, 77 ignored (117 suites) |
| mcp tests | cargo test --lib --features mcp --no-fail-fast | 0 | 1104 passed, 0 failed, 1 ignored |
| wire_types | cargo test --manifest-path src-tauri/Cargo.toml --test wire_types | 0 | 9 passed, 0 failed |
| biome | node_modules/.bin/biome --version | 0 | 2.5.5 |
| format | npm run format:check | 0 | |
| lint | npm run lint | 0 | |
| knip | npm run knip | 0 | |
| build | npm run build | 0 | |
| frontend | npm test | 0 | 506 files, 5484 tests passed |
| i18n | npm exec --no -- vitest run src/i18n | 0 | 14 files, 101 tests passed |

Named filters (all passed, none matched zero):
- `-p ofm_core --lib firing`: 21 passed, incl. the_users_sacking_closes_his_board_stint, the_user_is_not_sacked_in_a_stints_first_ten_league_matches, the_user_is_sacked_once_ten_league_matches_are_judged, an_ai_manager_has_the_same_grace_as_the_user, a_spell_under_way_before_the_count_is_past_its_grace.
- `--lib board_state`: 17 passed, incl. an_incumbent_adopted_with_no_career_entry_is_past_the_grace, the_judged_count_survives_the_pruning_of_old_stints, a_stint_opened_at_an_appointment_counts_from_nought, a_stint_its_spell_backdates_is_past_its_grace, a_manager_adopted_in_post_since_before_today_is_past_the_grace.
- end_of_season_tests the_judged_league_matches_of_a_running_stint_survive_the_rollover: 1 passed.
- `--lib board_judgement`: 16 passed (incl. a_judged_league_match_counts_for_both_stints_even_when_it_moves_no_board).
- turn_tests process_day_keeps_an_ai_manager_in_a_stints_first_ten_league_matches: 1 passed.
- `-p db the_board_state_survives_a_save_and_a_fresh_load`: 1 passed.

git status --short after frontend: only `?? test-mcp.txt`, `?? test-workspace.txt` (untracked); no tracked file changed.

## Revert checks (each from clean src-tauri; restored after)
| id | anchor count | failed tests | expected failed |
|---|---|---|---|
| G1 | 1 | firing: an_ai_manager_has_the_same_grace_as_the_user, the_user_is_not_sacked_in_a_stints_first_ten_league_matches; turn_tests: process_day_keeps_an_ai_manager_in_a_stints_first_ten_league_matches | yes (all 3) |
| G2 | 1 | the_user_is_sacked_once_ten_league_matches_are_judged, an_ai_manager_has_the_same_grace_as_the_user, plus the_users_sacking_closes_his_board_stint (extra) | yes (both expected; 1 extra) |
| G3 | 1 | a_spell_under_way_before_the_count_is_past_its_grace | yes |
| W1 | 1 | the_user_is_not_sacked_in_a_stints_first_ten_league_matches | yes |
| C1 | 1 | a_judged_league_match_counts_for_both_stints_even_when_it_moves_no_board | yes |
| C2 | 1 | same | yes |
| O1 | 1 | a_stint_opened_at_an_appointment_counts_from_nought, a_stint_its_spell_backdates_is_past_its_grace, the_judged_count_survives_the_pruning_of_old_stints | yes |
| O2 | **0** (job's anchor absent) | not run as specified | n/a |
| O3 | 1 | a_stint_its_spell_backdates_is_past_its_grace | yes |
| A1 | 1 | an_incumbent_adopted_with_no_career_entry_is_past_the_grace (only) | yes |
| R1 | 1 | the_judged_league_matches_of_a_running_stint_survive_the_rollover | yes |

O2: the file's actual lines are `if start == StintStart::Adoption || started_on < today {` / `mark_under_way(game, id);` / `}` (board_state.rs:134-136), so the job's `if started_on < today {` three-line anchor matches 0 times. As a labelled deviation I replaced those actual three lines with `let _ = (id, mark_under_way as fn(&mut Game, u64));` (count 1): failed a_manager_adopted_in_post_since_before_today_is_past_the_grace (expected) and an_incumbent_adopted_with_no_career_entry_is_past_the_grace (also an Adoption case). No compile errors in any mutant. Tree restored (git status clean of tracked changes).
