Cloud run board-9a-fixes-14dec: PARTIAL

Setup worked: apt libs installed; Rust 1.95.0 from rust-toolchain.toml; container Node was v22.23.5, so I installed lts/* = v26.15.0 (npm 11.21.3) for the frontend gates and revert checks. Biome 2.5.5 (not 0.3.3).

## Tree
- origin/feat/board-mandates = 1264f502de9378d581a18003630361daf5148432 (as expected), local branch `pre`.
- `git merge --no-edit upstream/develop` merged (NOT "Already up to date"), no conflict. upstream/develop = 2e822edb6994a664c3f44a49aab83ca116a5c744; merge commit HEAD = 7e71fe48e6bd62c2414a0f3b42568f7332bfd42d. Merged in: develop's commits (substitutions pitch #1585, updater switch-saves #1611 / ChannelSaveCopy rename, ...).
- Step 2 regeneration: generator changed nothing (`git diff --stat` and `git diff -- src/store/generated` empty), so NO regeneration commit. Result branch = 7e71fe48e + RESULT.md/logs commit.

## Gates
| gate | command | exit | counts |
|---|---|---|---|
| wire types (regen) | OFM_UPDATE_TS_TYPES=1 cargo test --test wire_types | 0 | 9 passed |
| wire types (plain) | cargo test --test wire_types | 0 | ok |
| fmt | cargo fmt --all -- --check | 0 | |
| clippy | --locked --workspace --all-targets -D warnings | 0 | |
| clippy mcp | same + --features mcp | 0 | |
| workspace tests | cargo test --workspace --no-fail-fast | 101 | 6119 passed, 1 failed, 78 ignored |
| mcp tests | cargo test --lib --features mcp --no-fail-fast | 0 | 1123 passed, 0 failed, 1 ignored |
| npm ci | | 0 | |
| format:check | | 0 | 1229 files |
| lint | | 0 | 159 infos, no errors |
| knip | | 0 | 2 config hints only |
| build | | 0 | |
| npm test | | 1 | 5668 passed, 1 failed (5669), 521/522 files |
| vitest src/i18n | | 0 | 101 passed |
| vitest teamSelection+backendI18n+manager | | 1 | 140 passed, 1 failed (141) |
`git status --short` after frontend gates: no tracked-file changes (only the two untracked logs).

## Failures (unmutated tree)
1. ofm_core lib: `board_objectives::tests::a_contract_is_measured_on_the_phase_that_issued_it` panicked at crates/ofm_core/src/board_objectives.rs:912:9: `assertion failed: crate::end_of_season::is_league_complete(&game.competitions[1])`. Fails in workspace run and in the objectives filter.
2. vitest: `src/components/teamSelection/ChosenClubCard.test.tsx > ChosenClubCard > says the points alone when the board asks for no place` (ChosenClubCard.test.tsx:229): expected text content `teamSelect.card.boardExpectsPointsDetail:44`, received `teamSelect.expectations.pointsteamSelect.card.boardExpectsPointsDetail:undefined:44`.

## Named filters (all passed except the one noted)
- board_expectations::mandate: 28 passed
- board_expectations::ambition: 10 passed
- board_objectives: 25 passed, 1 FAILED (failure 1)
- slices::team_selection: 21 passed
- career::tests: 42 passed
- ai_hiring: 24 passed
- ai_manager_appointments: 9 passed
- board_state: 19 passed
- db board_objectives_follow_a_mid_season_move_through_save_and_load: 1 passed
- db the_board_state_survives_a_save_and_a_fresh_load: 1 passed
- domain board: 4 passed

## Revert checks (every anchor count = 1; tree restored after each)
| id | anchors | failed tests | expected failed |
|---|---|---|---|
| S1 | 1 | mandate::an_ai_manager_appointed_after_the_days_match_answers_from_the_next_one | yes |
| S2 | 1 | ai_manager_appointments::a_permanent_appointment_hands_the_board_stint_on | yes |
| S3 | 1 | ai_hiring::process_vacant_ai_clubs_hires_replacement_after_delay | yes |
| A1 | 1 | board_objectives::a_contract_is_measured_on_the_phase_that_issued_it | yes, but NOT discriminating: fails unmutated |
| A2 | 1 | same | yes, NOT discriminating |
| A3 | 1 | objectives filter: same; mandate filter: none | yes, NOT discriminating |
| I1 | 1 | objectives filter: a_contract_is_measured... (baseline) + a_mandate_for_the_whole_edition_is_not_added_to_the_points_already_won; team_selection: none | yes |
| G1 | 1 | mandate::a_table_only_its_winner_survives_asks_the_others_for_points_not_the_title | yes |
| G2 | 1 | mandate::the_weakest_club_is_asked_to_stay_up_not_to_finish_in_the_drop_zone | yes |
| D1 | 1 | slices::team_selection::a_points_only_mandate_previews_its_points | yes |
| F1 | 1 | mandate::the_wins_milestone_counts_the_expected_wins | yes |
| F2 | 1 | same | yes |
| E1 | 1 | domain board::an_ambition_entry_missing_its_fields_reads_as_stature_worth_nothing | yes |
| E2 | 1 | same | yes |
| C1 | 1 | "reads a mandate's wins as a milestone" | yes |
| C2 | 1 | "says the points alone when the board asks for no place" | yes, but NOT discriminating: fails unmutated |

Note: A1-A3 and C2 can't be judged, because their expected test already fails without any mutation. No compile errors in any mutant.
test-workspace.txt and test-mcp.txt are committed at the repo root.
