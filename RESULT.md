Cloud run board-9c-check-14dec: PARTIAL

Setup worked: apt libs installed; Rust 1.95.0 (rust-toolchain.toml) auto-installed; Node: container default v22.23.5, lts/* = v26.15.0 installed to /opt/node26 and used for all frontend gates (npm ci re-run on it, 11.21.3); Biome 2.5.5 (not 0.3.3).

## Tree
- HEAD = `pre` = origin/feat/board-season-review = 2d73a2eff6a12841e486ad392c9e324cd2e6f0e0 (as expected)
- upstream/develop = 55fb8faf67c7dd21436e8d0a50489d63ee7b9e31; `merge-base --is-ancestor upstream/develop HEAD` exit 1 (develop is NOT an ancestor; not merged, per job)
- Wire types: OFM_UPDATE_TS_TYPES=1 run exit 0, `git diff --stat` empty, `git status --short src/store/generated` empty -> no regeneration, no commit. Re-run without variable: exit 0, 9 passed.
- Result branch is based on 2d73a2e (container started on ae5e94e, an ancestor of it) so it carries the tested tree; only commit on top is this one (test-workspace.txt, test-mcp.txt, RESULT.md).

## Gates
| gate | command | exit | counts |
|---|---|---|---|
| fmt | cargo fmt --all -- --check | 0 | clean |
| clippy | --locked --workspace --all-targets -D warnings | 0 | no diagnostics |
| clippy mcp | same + --features mcp | 0 | no diagnostics |
| tests | cargo test --workspace --no-fail-fast | 0 | 118 suites: 6159 passed, 0 failed, 78 ignored |
| tests mcp | cargo test --lib --features mcp --no-fail-fast | 0 | 1124 passed, 0 failed, 1 ignored |
| wire_types | see above | 0 | 9 passed |
| format:check | npm run format:check | **1** | 1 error (below) |
| lint | npm run lint | 0 | 157 infos, no errors |
| knip | npm run knip | 0 | 2 config hints only |
| build | npm run build | 0 | built |
| npm test | npm test | **1** | 519 files passed, 1 failed; 5631 passed, 1 failed (5632) |
| i18n | vitest run src/i18n | 0 | 14 files, 101 passed |
| home+manager | vitest run src/components/home src/components/manager | 0 | 17 files, 96 passed |
`git status --short` after frontend gates: only untracked test-mcp.txt, test-workspace.txt (no tracked changes).

## Failures in full
1. format:check: `src/components/manager/ManagerTab.test.tsx` line 55: Biome wants
   `Promise.resolve({ board: "very_pleased", fans: "behind", warning: "none", demands: { met: 0, total: 0 } })` broken over lines (object spread one key per line: board, fans, warning, demands). Only formatting; 1 file.
2. `src/dev/pageHarness/harnessPages.test.tsx > the page harness's pages > asks for no command the fixture cannot answer: home` (also fails alone, so deterministic):
   `AssertionError: expected [ 'get_manager_standing' ] to deeply equal []` at harnessPages.test.tsx:98 (`expect(window.__pageHarness?.unanswered).toEqual([])`). Console: `Failed to fetch the manager's standing Error: page harness: no answer for "get_manager_standing"`. The page-harness fixture lacks an answer for the new `get_manager_standing` command.

## Named filters (all exit 0, none matched zero)
- board_judgement::review: 13 passed (incl. a_met_mandate_lifts_the_user_and_the_ai_board_to_satisfied, a_relegated_club_did_not_nearly_meet_its_mandate, an_edition_is_reviewed_once, a_contract_is_reviewed_on_the_stints_own_matches, an_edition_still_being_played_is_not_reviewed)
- board_objectives: 29 passed (incl. the_rollover_leaves_a_mandate_season_to_the_season_review, a_season_asked_in_points_alone_gets_the_season_letter)
- manager_standing: 5 passed
- turn::tests: 8 passed (incl. the_day_an_edition_completes_the_board_reviews_it, an_edition_opening_today_gets_its_mandates_before_its_matches, beginning_the_editions_opening_day_sets_its_mandates)
- board_expectations::mandate: 28 passed
- the_manager_standing_adapter: 2 passed (counts_the_demands_as_the_board_does, answers_a_key_for_no_session_and_reads_the_board)
- measure_mandates a_reversed_seed_range_is_refused: 1 passed
- db the_board_state_survives_a_save_and_a_fresh_load: 1 passed
- domain board: 4 passed
- backend_keys: 13 passed
- Unmutated: every expected-to-fail test above passes, incl. HomeTab "counts the board's demands as the backend does, not the rows" (home+manager run).

## Reverts (each from clean tree, restored after; tree verified clean)
| id | anchor count | failed tests | expected failed |
|---|---|---|---|
| V1 | 1 | review::a_met_mandate_lifts_the_user_and_the_ai_board_to_satisfied | yes |
| V2 | 1 | review::a_relegated_club_did_not_nearly_meet_its_mandate | yes |
| V3 | 1 | review::an_edition_is_reviewed_once | yes |
| V4 | 1 | review::a_contract_is_reviewed_on_the_stints_own_matches | yes |
| V5 | 1 | review::a_contract_is_reviewed_on_the_stints_own_matches | yes |
| V6 | 1 | review::an_edition_still_being_played_is_not_reviewed | yes |
| V7 | 1 | board_objectives::the_rollover_leaves_a_mandate_season_to_the_season_review | yes |
| V8 | 1 | turn::the_day_an_edition_completes_the_board_reviews_it | yes |
| V9 | line 297 = `    set_the_boards_expectations_before_the_days_matches(game);` inside `pub fn process_day_with_capture` (confirmed). The bare line text occurs 2x (231 in begin_day, 297), so I anchored on line 297 plus its preceding `let today` line (count 1) | turn::an_edition_opening_today_gets_its_mandates_before_its_matches, turn::the_day_an_edition_completes_the_board_reviews_it | yes (+1 extra) |
| V10 | 1 | turn::beginning_the_editions_opening_day_sets_its_mandates | yes |
| V11 | 1 | board_objectives::a_season_asked_in_points_alone_gets_the_season_letter | yes |
| V12 | 1 | commands::slices::the_manager_standing_adapter_counts_the_demands_as_the_board_does | yes |
| V13 | 1 + 1 | HomeTab.test.tsx "counts the board's demands as the backend does, not the rows" | yes |
| V14 | 1 | a_reversed_seed_range_is_refused | yes |
No compile errors in any revert (all were plain test failures). 14/14 caught.

Overall: backend fully green, 14/14 mutants caught; PARTIAL because 2 frontend gates are red (Biome format of ManagerTab.test.tsx; page-harness `home` fixture missing a `get_manager_standing` answer).
