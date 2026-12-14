Cloud run board-9a-first-14dec: PARTIAL

Setup worked: apt libs installed; Rust 1.95.0 (rust-toolchain.toml); Node lts/* = v26.15.0 (container had v22.23.5, so I installed v26.15.0 and used it for every frontend gate); npm ci ok; Biome 2.5.5 (not 0.3.3).

## 1. Tree
- origin/feat/board-mandates = f9a4672b240e577693a677a856ceb10b1ebf869c (as expected), local branch `pre`.
- `git merge --no-edit upstream/develop` did NOT say "Already up to date": it merged 21 non-merge commits (updater pubkey #583, penalty-count fix, rejoin-live-match, money-input currency, portrait setting, settlement-model diagnostics, CI bumps …), no conflict. Merge commit 510888685c30cfd4032dda21a12bf1833b757b55; upstream/develop = 9999d4a5e59b3ab6605788939e93e3dba4e47b14.
- **BLOCKER, the branch's own bug (already at f9a4672b, not from the merge):** `src-tauri/crates/ofm_core/src/board_expectations/forecast.rs:384-385` imports `outcomes::expected_points` twice in `mod tests` → `error[E0252]: the name expected_points is defined multiple times` (+ `unused import` under -D warnings). Every `ofm_core` test target and `clippy --all-targets` (both feature sets) fails to compile (exit 101). To go on I deleted line 385 in a LOCAL commit 597ffc67fd7f01492cecf4955dfd91bf21e83f3b on `pre` (forecast-import-fix.patch). All gates below use that one-line fix. Original errors: clippy-unfixed.txt.

## 2. Generated types
`OFM_UPDATE_TS_TYPES=1 cargo test --manifest-path src-tauri/Cargo.toml --test wire_types`: exit 0 (9 passed). `git diff --stat`: `src/store/generated/ClubSquadRatings.ts | 3 ++-` (2 insertions, 1 deletion); nothing else (ObjectiveType.ts / OpeningExpectation.ts hand edits match the generator). Full diff:
```
-balance: number, colors: TeamCardColors, founded_year: number, competitions: Array<ClubCompetition>, key_players: Array<KeyPlayer>, reputation_key: string, /**
+balance: number, colors: TeamCardColors, founded_year: number, competitions: Array<ClubCompetition>, key_players: Array<KeyPlayer>, reputation_key: string, 
+/**
   * `None` for a club the board has set no mandate for.
```
Committed on `pre` as 5b30d6bbc0ca60a4280233cfad3fca711270b743 "chore(types): regenerate the wire types". It cannot be cherry-picked onto this session's start commit ae5e94e (that tree lacks `opening_expectation`: conflict), so the result branch carries it as regen-wire-types.patch only. Re-run without the variable: exit 0, 9 passed.

## 3. Gates (tree = merge + regen + local import fix)
| gate | command | exit | counts |
|---|---|---|---|
| fmt | cargo fmt --all -- --check | 0 | clean |
| clippy | --locked --workspace --all-targets -D warnings | 0 (101 before the fix) | clean |
| clippy mcp | same + --features mcp | 0 (101 before) | clean |
| tests | cargo test --workspace --no-fail-fast | 101 | 6071 passed, 3 failed, 78 ignored |
| tests mcp | cargo test --lib --features mcp --no-fail-fast | 0 | 1116 passed, 0 failed, 1 ignored |
| format:check | npm run format:check | 1 | 2 files unformatted |
| lint | npm run lint | 0 | 156 infos, no errors |
| knip | npm run knip | 0 | 2 config hints |
| build | npm run build | 0 | ok |
| npm test | npm test | 0 | 512 files, 5560 tests passed |
| i18n | vitest run src/i18n | 0 | 14 files, 101 passed |
| selection | vitest run teamSelection, backendI18n, manager | 0 | 10 files, 138 passed |

### Failures in full
1. `board_expectations::mandate::tests::the_expected_finishes_share_out_the_places_of_the_table`: panicked at crates/ofm_core/src/board_expectations/mandate.rs:681:13, message `210.0000001900001` (`assert!((total - 210.0).abs() < 1e-9, "{total}")`; the error is 1.9e-7).
2. `career::tests::a_brazilian_club_shows_its_board_mandate_before_and_after_the_career_opens`: panicked at crates/ofm_core/src/career/tests.rs:432:10, `br-a shows what its board asks` (`opening_expectation` is None).
3. `slices::team_selection::tests::opening_expectation_survives_the_real_career_bootstrap`: panicked at crates/ofm_core/src/slices/team_selection.rs:589:14, `north has a mandate` (None).
4. biome format (`npm run format:check`, 2 errors): `src/pages/TeamSelection.test.tsx:76` and `src/pages/useTeamSelection.test.ts:100`: the one-line `opening_expectation: { target_position: 10, points_floor: 47, label_key: "teamSelect.expectations.midTable" }` must be wrapped over several lines.

### Named filters (per-test lines in named-tests.txt; none matched zero)
| filter | result |
|---|---|
| ofm_core board_expectations::mandate | 16 ok, 1 FAILED (failure 1) |
| ofm_core board_expectations::ambition | 10 ok |
| ofm_core board_objectives | 24 ok |
| ofm_core slices::team_selection | 19 ok, 1 FAILED (failure 3) |
| career::tests::a_brazilian_club… | FAILED (failure 2) |
| db board_objectives_follow_a_mid_season_move_through_save_and_load | 1 ok |
| db the_board_state_survives_a_save_and_a_fresh_load | 1 ok |
| domain board | 3 ok |

`git status --short` after the frontend gates: only untracked test-mcp.txt and test-workspace.txt (my outputs); no tracked file changed.

## 5. Revert checks
Every anchor matched exactly once. Baseline failure `the_expected_finishes_share_out…` fails in all mandate runs and is excluded below; `a_brazilian…` is red at baseline too, so M4 is proved only by the other test.
| id | anchors | failed tests (besides baseline) | expected failed? |
|---|---|---|---|
| M1 | 1 | ambition_alone_never_makes_a_title_demand | yes |
| M2 | 1 | none | **NO, survived** (four_level_leaders_are_none_of_them_asked_for_the_title still passes) |
| M3 | 1 | an_edition_under_way_without_mandates_gets_none | yes |
| M4 | 1 | an_edition_under_way_at_the_worlds_opening_gets_its_mandates (+ a_brazilian…, already red) | yes |
| M5 | 1 | mandates_are_issued_once | yes |
| M6 | 1 | a_manager_in_charge_from_the_first_match_answers_for_the_whole_edition | yes |
| M7 | 1 | none | **NO, survived** (a_manager_appointed_after_the_last_match_gets_no_contract still passes) |
| B1 | 1 | a_manager_taking_over_is_set_the_contracts_points_on_top_of_the_clubs, the_clubs_points_from_before_the_takeover_do_not_meet_the_contract, a_manager_appointed_after_the_last_match_is_set_no_objectives, db board_objectives_follow_a_mid_season_move_through_save_and_load | yes (a_manager_who_collects_the_contracts_points_meets_it did not fail) |
| O1 | 1 | a_manager_taking_over_is_set_the_contracts_points_on_top_of_the_clubs, the_clubs_points_from_before_the_takeover_do_not_meet_the_contract | yes |
| P1 | 1 | a_season_that_collects_the_points_meets_the_mandate_below_its_place | yes |
| L1 | 1 | a_target_reads_as_a_fight_against_the_drop_only_within_two_places_of_it | yes |
| L2 | 1 | a_league_nobody_leaves_is_mid_table_all_the_way_down | yes |
| A1 | 1 | the_cap_holds_the_total_and_keeps_the_parts_in_proportion | yes |
| E1 | 1 | the_wins_milestone_is_not_a_demand, the_place_and_the_points_count_as_one_demand | yes |
| S1 | 1 | the_phase_still_being_played_binds_a_split_season | yes |
| H1 | 1 | a_lone_rated_club_is_asked_for_points_not_a_place | yes |
| K1 | 1 | a_split_season_counts_the_phase_with_a_table | yes |
| G1 | 1 | a_manager_taking_over_is_set_the_contracts_points_on_top_of_the_clubs | yes |
| F1 | 1 | ChosenClubCard > says the place and the points the board asks for | yes |
No compile errors. Tree restored after each; clean at the end.

## 6. Measurement
`MANDATE_SEEDS=21-24 cargo test --release -p season-harness --test measure_mandates -- --ignored --nocapture`: exit 0, 1 passed, wall 256 s (first run; test body 82.47 s). I re-ran it to rebuild mandates.txt after losing the first copy; the re-run's summary/missing lines are identical (same md5). 1040 MANDATE rows.
```
MANDATE_MISSING seed 21 run_season 1 league ar-d1-apertura season 2033 started true
MANDATE_MISSING seed 21 run_season 1 league ar-d1-clausura season 2033 started true
MANDATE_MISSING seed 22 run_season 1 league ar-d1-apertura season 2033 started true
MANDATE_MISSING seed 22 run_season 1 league ar-d1-clausura season 2033 started true
MANDATE_MISSING seed 23 run_season 1 league ar-d1-apertura season 2033 started true
MANDATE_MISSING seed 23 run_season 1 league ar-d1-clausura season 2033 started true
MANDATE_MISSING seed 24 run_season 1 league ar-d1-apertura season 2033 started true
MANDATE_MISSING seed 24 run_season 1 league ar-d1-clausura season 2033 started true
MANDATE_SUMMARY editions_without_mandates 8
MANDATE_SUMMARY editions_with_title_demands 0 count 52
MANDATE_SUMMARY run_season 1 mandates 240 met 0.721 mean_target_minus_rank 1.00
MANDATE_SUMMARY run_season 2 mandates 400 met 0.708 mean_target_minus_rank 0.97
MANDATE_SUMMARY run_season 3 mandates 400 met 0.728 mean_target_minus_rank 0.97
MANDATE_SUMMARY ovr_rank_fifth 1 mandates 208 met 0.697 mean_target_minus_rank 6.62
MANDATE_SUMMARY ovr_rank_fifth 2 mandates 208 met 0.760 mean_target_minus_rank 3.88
MANDATE_SUMMARY ovr_rank_fifth 3 mandates 208 met 0.716 mean_target_minus_rank 0.78
MANDATE_SUMMARY ovr_rank_fifth 4 mandates 208 met 0.683 mean_target_minus_rank -2.00
MANDATE_SUMMARY ovr_rank_fifth 5 mandates 208 met 0.736 mean_target_minus_rank -4.38
```
MANDATE_EDITION, seed 21, run_season 1:
```
MANDATE_EDITION seed 21 run_season 1 league eng-d1 season 2033 clubs 20 titles 0 targets_by_rank 6,7,7,9,9,11,11,10,11,12,12,12,11,12,13,13,15,15,15,19
MANDATE_EDITION seed 21 run_season 1 league eng-d2 season 2033 clubs 20 titles 0 targets_by_rank 9,9,10,10,11,10,11,11,11,11,11,11,12,12,12,12,13,13,15,15
MANDATE_EDITION seed 21 run_season 1 league pt-d1 season 2033 clubs 20 titles 0 targets_by_rank 8,9,9,9,10,11,11,11,11,12,12,12,12,12,13,12,13,13,15,14
```
(a) per league, all MANDATE rows (every league has 20 clubs):
| league | rows | met share | mean(target − rank) |
|---|---|---|---|
| ar-d1-apertura | 160 | 0.744 | 0.96 |
| ar-d1-clausura | 160 | 0.731 | 0.97 |
| eng-d1 | 240 | 0.658 | 1.00 |
| eng-d2 | 240 | 0.779 | 0.97 |
| pt-d1 | 240 | 0.692 | 0.99 |

(b) target − rank: ≤−3: 257 | −2: 105 | −1: 74 | 0: 65 | +1: 52 | +2: 79 | +3: 69 | ≥+4: 339 (total 1040).

(c) by rank fifth (ceil(rank/clubs×5)), English leagues. Both eng-d1 (top division) and eng-d2 have 20 clubs; 48 rows per fifth.
| fifth | eng-d1 met | eng-d1 mean(t−r) | eng-d2 met | eng-d2 mean(t−r) |
|---|---|---|---|---|
| 1 | 0.604 | 5.04 | 0.750 | 7.17 |
| 2 | 0.750 | 2.92 | 0.875 | 4.42 |
| 3 | 0.688 | 0.79 | 0.833 | 0.73 |
| 4 | 0.646 | −1.19 | 0.688 | −2.46 |
| 5 | 0.604 | −2.58 | 0.750 | −5.00 |
All-league fifths reproduce the MANDATE_SUMMARY lines. MANDATE_MISSING = the Argentine split editions (started, no mandates).

## Files on the result branch
RESULT.md, test-workspace.txt, test-mcp.txt (fixed tree), mandates.txt, named-tests.txt, clippy-unfixed.txt, forecast-import-fix.patch, regen-wire-types.patch. One commit from ae5e94e: the regen commit and the import fix are patches, not commits, because the start commit lacks the branch's code.
