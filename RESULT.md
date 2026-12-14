Cloud run board-9a-second-14dec: PARTIAL

One baseline test fails (`a_brazilian_club_shows_its_board_mandate_before_and_after_the_career_opens`); everything else is green.

## Setup
Worked. apt libs installed; Rust 1.95.0 from rust-toolchain.toml (cargo/rustc 1.95.0); Node: container default v22.23.5, lts/* is v26.15.0, so I used v26.15.0 (tarball from nodejs.org) for all frontend gates. Biome 2.5.5 (not 0.3.3). `npm ci` exit 0.

## 1. Branch
- origin/feat/board-mandates = 3ea12b325d3e04d0ced4b08fb50e53e34fa2b451 (as expected), local branch `pre`.
- `git merge --no-edit upstream/develop`: NOT "Already up to date"; it merged 21 non-merge commits (7841d0a3f … a915f6115: updater signing key, board settlement-model diagnostics, match rejoin, transfers currency inputs, portrait toggle, engine penalty-kick fix, etc.), no conflict. Merge HEAD = 0a2dfa1a384b02df034b2cca44ff8b84d9a579e8; upstream/develop = 9999d4a5e59b3ab6605788939e93e3dba4e47b14. All gates below ran on the merged tree.
- The result branch starts from the commit this session started on (ae5e94e7c), not from `pre`.

## 2. Generated types
`OFM_UPDATE_TS_TYPES=1 cargo test --test wire_types`: exit 0, 9 passed. `git diff --stat` empty, `git diff -- src/store/generated` empty: the generator changed nothing, so no regeneration commit. Without the variable: exit 0, 9 passed.

## Gate table
| gate | command | exit | counts |
|---|---|---|---|
| fmt | cargo fmt --all -- --check | 0 | clean |
| clippy | --locked --workspace --all-targets -D warnings | 0 | no errors |
| clippy mcp | same + --features mcp | 0 | no errors |
| workspace tests | cargo test --workspace --no-fail-fast | 101 | passed 6077, failed 1, ignored 78 (summed over all "test result" lines); 12m35s |
| mcp tests | cargo test --lib --features mcp --no-fail-fast | 0 | passed 1116, failed 0, ignored 1; 4m37s |
| format:check / lint / knip / build | npm run … | 0 / 0 / 0 / 0 | |
| npm test | npm test | 0 | 512 files, 5560 tests passed |
| i18n | vitest run src/i18n | 0 | 14 files, 101 tests passed |
| selection | vitest run src/components/teamSelection src/utils/backendI18n.test.ts src/components/manager | 0 | 10 files, 138 tests passed |

Named filters (all matched >0 tests): board_expectations::mandate 20 passed; board_expectations::ambition 10 passed; board_objectives 24 passed; slices::team_selection 20 passed; career::tests::a_career_opening_sets_the_boards_mandates 1 passed; db board_objectives_follow_a_mid_season_move_through_save_and_load 1 passed; db the_board_state_survives_a_save_and_a_fresh_load 1 passed; domain board 3 passed; career::tests::a_brazilian_club_shows_its_board_mandate_before_and_after_the_career_opens **FAILED (0 passed, 1 failed)**.

## Failure (full)
File crates/ofm_core/src/career/tests.rs:459 (assert at the first "staged" step):
```
---- career::tests::a_brazilian_club_shows_its_board_mandate_before_and_after_the_career_opens stdout ----
thread 'career::tests::a_brazilian_club_shows_its_board_mandate_before_and_after_the_career_opens' panicked at crates/ofm_core/src/career/tests.rs:459:5:
br-a has a forecast
```
## 7b Diagnosis (temporary eprintln, restored; nothing committed)
Output verbatim (filtered to DIAG lines and the panic):
```
DIAG comp id=br-d1 season=2032 kind=League format=LeagueTable participants=2 has_full_schedule=true season_has_started=true is_league_complete=true
DIAG   fixture 2032-01-28 Completed
DIAG   fixture 2032-02-04 Completed
DIAG comp id=br-cup season=2032 kind=Cup format=Knockout participants=2 has_full_schedule=false season_has_started=false is_league_complete=false
DIAG   fixture 2032-02-05 Completed
DIAG date=2032-07-01T00:00:00Z leagues=6

thread 'career::tests::a_brazilian_club_shows_its_board_mandate_before_and_after_the_career_opens' (2753) panicked at crates/ofm_core/src/career/tests.rs:478:5:
br-a has a forecast
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
--
error: test failed, to rerun pass `-p ofm_core --lib`
```
Reading: the world is built on 2032-07-01 and br-d1's 2032 edition is already complete (2 fixtures, Completed; has_full_schedule, season_has_started, is_league_complete all true), the cup has no full schedule. After issue_missing_forecasts + issue_opening_mandates there is NO forecast and NO mandate with club_id starting "br-" (no DIAG forecast/mandate lines). The first assert (forecast for br-a) fails, so the board never forecasts a completed Brazilian edition at the world's opening; the test's doc comment expects it to.

## Revert checks (each from a clean tree, restored after; 20 checks, all anchors matched exactly once)
| id | anchor count | failed tests | expected failed |
|---|---|---|---|
| M1 | 1 | ambition_alone_never_makes_a_title_demand | yes |
| M2 | 1 | a_favourite_the_rivals_ambition_catches_is_not_asked_for_the_title | yes |
| M3 | 1 | an_edition_under_way_without_mandates_gets_none | yes |
| M4 | 1 | a_brazilian_club_shows_its_board_mandate_before_and_after_the_career_opens, an_edition_under_way_at_the_worlds_opening_gets_its_mandates | yes |
| M5 | 1 | mandates_are_issued_once | yes |
| M6 | 1 | a_manager_in_charge_from_the_first_match_answers_for_the_whole_edition | yes |
| B1 | 1 | a_manager_appointed_after_the_last_match_is_set_no_objectives, a_manager_taking_over_is_set_the_contracts_points_on_top_of_the_clubs, board_objectives_follow_a_mid_season_move_through_save_and_load, the_clubs_points_from_before_the_takeover_do_not_meet_the_contract | yes |
| O1 | 1 | a_manager_taking_over_is_set_the_contracts_points_on_top_of_the_clubs, the_clubs_points_from_before_the_takeover_do_not_meet_the_contract | yes |
| P1 | 1 | a_season_that_collects_the_points_meets_the_mandate_below_its_place | yes |
| L1 | 1 | a_target_reads_as_a_fight_against_the_drop_only_within_two_places_of_it | yes |
| L2 | 1 | a_league_nobody_leaves_is_mid_table_all_the_way_down | yes |
| A1 | 1 | the_cap_holds_the_total_and_keeps_the_parts_in_proportion | yes |
| E1 | 1 | the_place_and_the_points_count_as_one_demand, the_wins_milestone_is_not_a_demand | yes |
| S1 | 1 | the_phase_still_being_played_binds_a_split_season | yes |
| H1 | 1 | a_lone_rated_club_is_asked_for_points_not_a_place | yes |
| K1 | 1 | a_split_season_counts_the_phase_with_a_table | yes |
| G1 | 1 | a_manager_taking_over_is_set_the_contracts_points_on_top_of_the_clubs | yes |
| D1 | 1 | the_weakest_club_is_asked_to_stay_up_not_to_finish_in_the_drop_zone | yes |
| C1 | 1 | a_brazilian_club_shows_its_board_mandate_before_and_after_the_career_opens, a_career_opening_sets_the_boards_mandates | yes |
| F1 | 1 | says the place and the points the board asks for | yes |

Compile errors: none. M1–M6 etc. all failed their expected tests. Note: M4's and C1's career::tests runs list the Brazilian test as failed, but it already fails unmutated, so it carries no information; the other expected tests (M4: an_edition_under_way_at_the_worlds_opening_gets_its_mandates; C1: a_career_opening_sets_the_boards_mandates) did fail. B1 also failed the db test as expected.

## Frontend git status
After all frontend gates `git status --short` showed no tracked-file change (only untracked test-mcp.txt, test-workspace.txt).

## 6. Measurement
`MANDATE_SEEDS=21-24 cargo test --release -p season-harness --test measure_mandates -- --ignored --nocapture`: exit 0, test 90.10s, wall (incl. build) real 4m36.252s. 1200 MANDATE rows, 60 MANDATE_EDITION lines. No MANDATE_MISSING lines.
```
MANDATE_SUMMARY editions_without_mandates 0
MANDATE_SUMMARY editions_with_title_demands 0 count 60
MANDATE_SUMMARY run_season 1 mandates 400 met 0.740 mean_target_minus_rank 0.96
MANDATE_SUMMARY run_season 2 mandates 400 met 0.708 mean_target_minus_rank 0.98
MANDATE_SUMMARY run_season 3 mandates 400 met 0.725 mean_target_minus_rank 0.95
MANDATE_SUMMARY ovr_rank_fifth 1 mandates 240 met 0.708 mean_target_minus_rank 6.55
MANDATE_SUMMARY ovr_rank_fifth 2 mandates 240 met 0.729 mean_target_minus_rank 3.90
MANDATE_SUMMARY ovr_rank_fifth 3 mandates 240 met 0.729 mean_target_minus_rank 0.83
MANDATE_SUMMARY ovr_rank_fifth 4 mandates 240 met 0.692 mean_target_minus_rank -1.95
MANDATE_SUMMARY ovr_rank_fifth 5 mandates 240 met 0.762 mean_target_minus_rank -4.53
```
MANDATE_EDITION, seed 21, run_season 1:
```
MANDATE_EDITION seed 21 run_season 1 league ar-d1-apertura season 2033 clubs 20 titles 0 targets_by_rank 7,9,9,9,10,10,11,11,11,12,12,12,12,13,13,13,13,14,14,15
MANDATE_EDITION seed 21 run_season 1 league ar-d1-clausura season 2033 clubs 20 titles 0 targets_by_rank 7,9,9,9,10,10,11,11,11,12,12,12,12,13,13,13,13,14,14,15
MANDATE_EDITION seed 21 run_season 1 league eng-d1 season 2033 clubs 20 titles 0 targets_by_rank 6,7,7,9,9,11,11,10,11,12,12,12,11,12,13,13,15,15,15,16
MANDATE_EDITION seed 21 run_season 1 league eng-d2 season 2033 clubs 20 titles 0 targets_by_rank 9,9,10,10,11,10,11,11,11,11,11,11,12,12,12,12,13,13,15,15
MANDATE_EDITION seed 21 run_season 1 league pt-d1 season 2033 clubs 20 titles 0 targets_by_rank 8,9,9,9,10,11,11,11,11,12,12,12,12,12,13,12,13,13,15,14
```
(a)/(b)/(c) over all 1200 MANDATE rows (rank fifth = ceil(rank/clubs*5); all five leagues have 20 clubs, so "the English top division" is **eng-d1**; eng-d2 is the second tier):
```
(a) league | rows | clubs(max) | share met | mean target-rank
ar-d1-apertura 240 20 0.746 0.96
ar-d1-clausura 240 20 0.754 1.00
eng-d1 240 20 0.650 0.88
eng-d2 240 20 0.779 0.97
pt-d1 240 20 0.692 0.99
(b) target-rank
<=-3 311
-2 106
-1 81
+0 74
+1 61
+2 95
+3 82
>=+4 390
(c) fifth by league
ar-d1-apertura {1: (48, '0.729'), 2: (48, '0.667'), 3: (48, '0.708'), 4: (48, '0.771'), 5: (48, '0.854')}
ar-d1-clausura {1: (48, '0.750'), 2: (48, '0.604'), 3: (48, '0.771'), 4: (48, '0.750'), 5: (48, '0.896')}
eng-d1 {1: (48, '0.604'), 2: (48, '0.750'), 3: (48, '0.688'), 4: (48, '0.625'), 5: (48, '0.583')}
eng-d2 {1: (48, '0.750'), 2: (48, '0.875'), 3: (48, '0.833'), 4: (48, '0.688'), 5: (48, '0.750')}
pt-d1 {1: (48, '0.708'), 2: (48, '0.750'), 3: (48, '0.646'), 4: (48, '0.625'), 5: (48, '0.729')}
```
## Editions: clubs and largest place target (60 editions, all 20 clubs)
Largest target in any edition is 17 (ar-d1-apertura, seed 22 run 3); no edition has a target above 17, so none sits in the bottom three (places 18–20) of a 20-club table (I assumed three relegation places; I did not check each league's relegation count). Per edition:
```
seed run league clubs maxtarget
21 1 ar-d1-apertura 20 maxtarget 15 
21 1 ar-d1-clausura 20 maxtarget 15 
21 1 eng-d1 20 maxtarget 16 
21 1 eng-d2 20 maxtarget 15 
21 1 pt-d1 20 maxtarget 15 
21 2 ar-d1-apertura 20 maxtarget 14 
21 2 ar-d1-clausura 20 maxtarget 14 
21 2 eng-d1 20 maxtarget 16 
21 2 eng-d2 20 maxtarget 16 
21 2 pt-d1 20 maxtarget 14 
21 3 ar-d1-apertura 20 maxtarget 16 
21 3 ar-d1-clausura 20 maxtarget 15 
21 3 eng-d1 20 maxtarget 16 
21 3 eng-d2 20 maxtarget 15 
21 3 pt-d1 20 maxtarget 15 
22 1 ar-d1-apertura 20 maxtarget 15 
22 1 ar-d1-clausura 20 maxtarget 15 
22 1 eng-d1 20 maxtarget 16 
22 1 eng-d2 20 maxtarget 15 
22 1 pt-d1 20 maxtarget 15 
22 2 ar-d1-apertura 20 maxtarget 14 
22 2 ar-d1-clausura 20 maxtarget 16 
22 2 eng-d1 20 maxtarget 16 
22 2 eng-d2 20 maxtarget 14 
22 2 pt-d1 20 maxtarget 16 
22 3 ar-d1-apertura 20 maxtarget 17 
22 3 ar-d1-clausura 20 maxtarget 16 
22 3 eng-d1 20 maxtarget 16 
22 3 eng-d2 20 maxtarget 14 
22 3 pt-d1 20 maxtarget 15 
23 1 ar-d1-apertura 20 maxtarget 16 
23 1 ar-d1-clausura 20 maxtarget 16 
23 1 eng-d1 20 maxtarget 16 
23 1 eng-d2 20 maxtarget 14 
23 1 pt-d1 20 maxtarget 15 
23 2 ar-d1-apertura 20 maxtarget 15 
23 2 ar-d1-clausura 20 maxtarget 15 
23 2 eng-d1 20 maxtarget 16 
23 2 eng-d2 20 maxtarget 16 
23 2 pt-d1 20 maxtarget 17 
23 3 ar-d1-apertura 20 maxtarget 15 
23 3 ar-d1-clausura 20 maxtarget 15 
23 3 eng-d1 20 maxtarget 16 
23 3 eng-d2 20 maxtarget 15 
23 3 pt-d1 20 maxtarget 15 
24 1 ar-d1-apertura 20 maxtarget 15 
24 1 ar-d1-clausura 20 maxtarget 15 
24 1 eng-d1 20 maxtarget 16 
24 1 eng-d2 20 maxtarget 16 
24 1 pt-d1 20 maxtarget 16 
24 2 ar-d1-apertura 20 maxtarget 15 
24 2 ar-d1-clausura 20 maxtarget 16 
24 2 eng-d1 20 maxtarget 16 
24 2 eng-d2 20 maxtarget 16 
24 2 pt-d1 20 maxtarget 17 
24 3 ar-d1-apertura 20 maxtarget 16 
24 3 ar-d1-clausura 20 maxtarget 15 
24 3 eng-d1 20 maxtarget 16 
24 3 eng-d2 20 maxtarget 15 
24 3 pt-d1 20 maxtarget 17 
```
Files: mandates.txt, test-workspace.txt, test-mcp.txt at repo root.
