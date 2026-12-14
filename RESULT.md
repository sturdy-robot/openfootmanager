Cloud run board-1600-r3-14dec: PARTIAL

Setup worked: apt libs installed; Rust 1.95.0 (rust-toolchain.toml); the container's Node was v22.23.5, so I installed lts/* = **v26.15.0** (npm 11.21.3) for the frontend gates; `npm ci` exit 0; Biome 2.5.5 (not 0.3.3).

Why PARTIAL: revert anchors O2 and A1 match **0** times in this tree. The code reads `if incumbent {` (board_state.rs ~l.135), not `if start == StintStart::InPost {`. I ran the nearest equivalents as a supplement (below). Every other anchor matched once.

## 1. Tree
`pre` = origin/feat/board-grace = cdeb7be8ea8c18dd84214d05559a8799231c34e7. `git merge --no-edit upstream/develop`: "Already up to date." (no commits merged). HEAD = cdeb7be8ea8c18dd84214d05559a8799231c34e7; upstream/develop = 9999d4a5e59b3ab6605788939e93e3dba4e47b14.

## Gates (no failing tests anywhere)
| gate | command | exit | counts |
|---|---|---|---|
| fmt | cargo fmt --all -- --check | 0 | |
| clippy | clippy --locked --workspace --all-targets -D warnings | 0 | |
| clippy mcp | same + --features mcp | 0 | |
| tests | cargo test --workspace --no-fail-fast | 0 | 117 suites: 6055 passed, 0 failed, 77 ignored |
| tests mcp | cargo test --lib --features mcp --no-fail-fast | 0 | 1116 passed, 0 failed, 1 ignored |
| wire_types | cargo test --manifest-path src-tauri/Cargo.toml --test wire_types | 0 | 9 passed, 0 failed, 0 ignored |
| firing | cargo test -p ofm_core --lib firing | 0 | 21 passed (incl. the_users_sacking_closes_his_board_stint ok) |
| board_state | ... --lib board_state | 0 | 19 passed (incl. an_incumbent_adopted_with_no_career_entry_is_past_the_grace, the_judged_count_survives_the_pruning_of_old_stints, a_new_careers_incumbents_are_past_the_grace, a_new_careers_user_has_the_grace_of_an_appointment: all ok) |
| world::build | ... --lib world::build | 0 | 12 passed (incl. a_world_built_with_an_incumbent_and_no_career_entry_has_him_past_the_grace, a_world_built_with_a_manager_in_post_gives_the_board_his_stint: ok) |
| eos | end_of_season_tests the_judged_league_matches_of_a_running_stint_survive_the_rollover | 0 | 1 passed |
| board_judgement | ... --lib board_judgement | 0 | 16 passed |
| turn | turn_tests process_day_keeps_an_ai_manager_in_a_stints_first_ten_league_matches | 0 | 1 passed |
| db | cargo test -p db the_board_state_survives_a_save_and_a_fresh_load | 0 | 1 passed |
| npm ci | npm ci | 0 | |
| format:check / lint / knip / build | npm run ... | 0 / 0 / 0 / 0 | |
| npm test | npm test | 0 | 512 files, 5558 tests passed |
| i18n | npm exec --no -- vitest run src/i18n | 0 | 14 files, 101 tests passed |

Failures: none. `git status --short` after the frontend: only `?? test-mcp.txt`, `?? test-workspace.txt` (no tracked change).

## Revert checks
| id | anchor count | failed tests | expected failed |
|---|---|---|---|
| G1 | 1 | firing: an_ai_manager_has_the_same_grace_as_the_user, the_user_is_not_sacked_in_a_stints_first_ten_league_matches; turn_tests: process_day_keeps_an_ai_manager_in_a_stints_first_ten_league_matches | yes |
| G2 | 1 | an_ai_manager_has_the_same_grace_as_the_user, the_user_is_sacked_once_ten_league_matches_are_judged, the_users_sacking_closes_his_board_stint (extra) | yes (+1 extra) |
| G3 | 1 | a_spell_under_way_before_the_count_is_past_its_grace | yes |
| W1 | 1 | the_user_is_not_sacked_in_a_stints_first_ten_league_matches | yes |
| C1 | 1 | a_judged_league_match_counts_for_both_stints_even_when_it_moves_no_board | yes |
| C2 | 1 | same | yes |
| O1 | 1 | a_stint_opened_at_an_appointment_counts_from_nought, a_stint_its_spell_backdates_is_past_its_grace, a_new_careers_user_has_the_grace_of_an_appointment, the_judged_count_survives_the_pruning_of_old_stints | yes (+2 extra) |
| O2 | **0** | not run (anchor missing) | n/a |
| O3 | 1 | a_stint_its_spell_backdates_is_past_its_grace | yes |
| A1 | **0** | not run (anchor missing) | n/a |
| N1 | 1 | a_new_careers_incumbents_are_past_the_grace | yes |
| N2 | 1 | a_new_careers_user_has_the_grace_of_an_appointment | yes |
| R1 | 1 | the_judged_league_matches_of_a_running_stint_survive_the_rollover | yes |

No compile errors in any run. Supplement, anchor `if incumbent {` (count 1 each):
- O2' (mark_under_way body removed): board_state failed a_manager_adopted_in_post_since_before_today_is_past_the_grace, a_new_careers_incumbents_are_past_the_grace, an_incumbent_adopted_with_no_career_entry_is_past_the_grace; world::build failed a_world_built_with_an_incumbent_and_no_career_entry_has_him_past_the_grace.
- A1' (`incumbent && started_on < today`): board_state failed an_incumbent_adopted_with_no_career_entry_is_past_the_grace, a_new_careers_incumbents_are_past_the_grace (extra); world::build failed a_world_built_with_an_incumbent_and_no_career_entry_has_him_past_the_grace.

Tree restored after every check (`git checkout -- src-tauri`).
