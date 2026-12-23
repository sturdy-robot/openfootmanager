Cloud run board-10ab-r2-23dec: DONE

All steps ran. One Rust test fails on both branches. 10b's committed `BoardDemands.ts` is stale, and its `HomeBoardCard.test.tsx` needs a Biome format (frontend gates passed with both fixed).

Deviation: the job asks for current LTS Node when there is no pin. nodejs.org lists v26.15.1 as the newest LTS; I did **not** use it. build-check.yml pins Node 24 because Node 26's global Storage breaks a test (#1153). Frontend gates and S1/F1 ran on preinstalled 22.24.0 and again on 24.24.0.

Setup: worked. apt libs exit 0; rustc/cargo 1.95.0; Node v22.24.0 (preinstalled default) and v24.24.0 (/opt/node24); no .nvmrc or engines; Playwright Chromium preinstalled (/opt/pw-browsers/chromium-1243, 159.0.8154.112).

# Part A: 10a at 2a502a88f5f0dae66963aac98fe044c5cec220f8 (as expected)

| command | exit | time | result |
|---|---|---|---|
| cargo test --locked --test wire_types | 0 | 655s | 9 passed (no regeneration needed) |
| -p ofm_core --lib board_view | 0 | 214s | 12 passed |
| -p ofm_core --lib board_expectations::mandate | 0 | 1s | 34 passed |
| -p ofm_core --test finances_tests board_support | **101** | 98s | 6 passed, **1 failed** |
| -p ofm_core --test end_of_season_tests legacy | 0 | 6s | 1 passed |
| -p domain board | 0 | 25s | 7 passed |
| -p db the_board_state_survives | 0 | 163s | 1 passed |
| -p mcp-results board_expectation | 0 | 21s | 2 passed |
| --lib --features mcp the_agent_reads | 0 | 318s | 2 passed |
| --lib board_expectation_adapter | 0 | 88s | 2 passed |
| fmt --check | 0 | 4s | clean |
| clippy -D warnings | 0 | 315s | clean |
| clippy --features mcp | 0 | 62s | clean |

Failure, verbatim:
```
---- board_support_below_satisfied_is_recorded_as_finance_pressure stdout ----

thread 'board_support_below_satisfied_is_recorded_as_finance_pressure' (18885) panicked at crates/ofm_core/tests/finances_tests.rs:467:5:
assertion `left == right` failed
  left: (-12, 0)
 right: (-12, -4)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

```

Test names and results:
```
test board_view::tests::a_takeovers_unjudged_result_still_counts_as_played ... ok
test board_view::tests::a_takeover_contracts_basis_is_what_built_its_request ... ok
test board_view::tests::a_rescored_forecast_leaves_the_basis_as_issued ... ok
test board_view::tests::a_contract_for_the_matches_left_counts_only_the_users_matches ... ok
test board_view::tests::an_older_edition_mandate_without_its_basis_explains_nothing ... ok
test board_view::tests::the_basis_is_what_the_mandate_kept_at_issue ... ok
test board_view::tests::an_older_takeover_contract_without_its_basis_explains_nothing ... ok
test board_view::tests::before_the_first_match_the_coming_mandate_is_shown_with_nothing_judged ... ok
test board_view::tests::the_pressure_and_its_cause_are_the_letters_own ... ok
test board_view::tests::the_view_is_the_mandate_the_table_and_the_guards_reading ... ok
test board_view::tests::there_is_no_expectation_without_a_club ... ok
test board_view::tests::there_is_no_expectation_without_a_mandate ... ok
test board_expectations::mandate::tests::a_clear_favourite_is_the_only_club_asked_for_the_title ... ok
test board_expectations::mandate::tests::a_leader_a_clear_place_ahead_is_asked_for_the_title ... ok
test board_expectations::mandate::tests::a_favourite_the_rivals_ambition_catches_is_not_asked_for_the_title ... ok
test board_expectations::mandate::tests::a_leader_less_than_a_place_ahead_is_not_asked_for_the_title ... ok
test board_expectations::mandate::tests::a_lone_club_tops_its_table_and_an_edition_without_matches_has_no_targets ... ok
test board_expectations::mandate::tests::a_lone_rated_club_is_asked_for_points_not_a_place ... ok
test board_expectations::mandate::tests::a_manager_appointed_after_the_last_match_gets_no_contract ... ok
test board_expectations::mandate::tests::a_manager_in_charge_from_the_first_match_answers_for_the_whole_edition ... ok
test board_expectations::mandate::tests::a_table_only_its_winner_survives_asks_the_others_for_points_not_the_title ... ok
test board_expectations::mandate::tests::a_manager_appointed_on_the_first_match_day_before_it_answers_for_the_edition ... ok
test board_expectations::mandate::tests::a_manager_taking_over_mid_edition_gets_points_for_the_matches_left ... ok
test board_expectations::mandate::tests::a_takeover_request_held_at_the_matches_points_keeps_the_cut_as_a_part ... ok
test board_expectations::mandate::tests::a_takeover_contract_keeps_what_its_request_was_built_from ... ok
test board_expectations::mandate::tests::ambition_alone_never_makes_a_title_demand ... ok
test board_expectations::mandate::tests::a_takeover_request_held_at_zero_keeps_the_lift_as_a_part ... ok
test board_expectations::mandate::tests::an_ai_manager_appointed_after_the_days_match_answers_from_the_next_one ... ok
test board_expectations::mandate::tests::an_edition_request_held_at_the_matches_points_keeps_the_cut_as_a_part ... ok
test board_expectations::mandate::tests::an_edition_mandate_keeps_its_forecast_as_its_request_basis ... ok
test board_expectations::mandate::tests::an_edition_request_held_at_zero_keeps_the_lift_as_a_part ... ok
test board_expectations::mandate::tests::four_level_leaders_are_none_of_them_asked_for_the_title ... ok
test board_expectations::mandate::tests::an_edition_under_way_at_the_worlds_opening_gets_its_mandates ... ok
test board_expectations::mandate::tests::an_edition_under_way_without_mandates_gets_none ... ok
test board_expectations::mandate::tests::level_clubs_are_ranked_by_their_request_before_ambition_then_by_their_order ... ok
test board_expectations::mandate::tests::the_board_never_asks_for_a_place_in_the_drop_zone ... ok
test board_expectations::mandate::tests::the_expected_finishes_share_out_the_places_of_the_table ... ok
test board_expectations::mandate::tests::the_mandate_is_met_by_the_finish_or_by_the_points ... ok
test board_expectations::mandate::tests::every_rated_club_of_an_edition_not_yet_started_gets_its_mandate ... ok
test board_expectations::mandate::tests::targets_follow_the_clubs_ranked_by_expected_finish ... ok
test board_expectations::mandate::tests::mandates_are_issued_once ... ok
test board_expectations::mandate::tests::the_ninth_of_twenty_is_asked_for_the_top_half ... ok
test board_expectations::mandate::tests::the_points_floor_sits_under_the_request_within_what_the_season_allows ... ok
test board_expectations::mandate::tests::the_phase_still_being_played_binds_a_split_season ... ok
test board_expectations::mandate::tests::the_weakest_club_is_asked_to_stay_up_not_to_finish_in_the_drop_zone ... ok
test board_expectations::mandate::tests::the_wins_milestone_counts_the_expected_wins ... ok
test board_support_in_the_grace_still_costs_its_full_charge ... ok
test board_support_below_satisfied_is_recorded_as_finance_pressure ... FAILED
test board_support_is_charged_inside_the_seasons_finance_envelope ... ok
test board_support_is_keyed_on_the_users_league_season_not_the_mirror ... ok
test request_board_support_can_recover_runway_without_random_events ... ok
test request_board_support_recovers_cash_crisis_and_applies_board_costs ... ok
test request_board_support_rejects_second_support_package_in_same_season ... ok
test a_legacy_seasons_objectives_are_recorded_as_review_pressure ... ok
test board::tests::a_stint_saved_before_the_pressure_record_reads_an_empty_one ... ok
test board::tests::a_board_state_survives_a_json_round_trip ... ok
test board::tests::a_forecast_saved_without_a_settlement_reads_as_unrecorded ... ok
test board::tests::a_mandate_saved_without_its_request_basis_reads_as_none ... ok
test board::tests::an_empty_board_json_reads_as_the_default_state ... ok
test board::tests::an_ambition_entry_missing_its_fields_reads_as_stature_worth_nothing ... ok
test board::tests::each_cause_adds_to_its_own_sum ... ok
test save_manager::tests::the_board_state_survives_a_save_and_a_fresh_load ... ok
test tests::a_board_expectation_without_a_target_says_so ... ok
test tests::a_board_expectation_reads_its_target_and_course ... ok
test mcp_server::tools_impl::season::tests::the_agent_reads_no_target_without_a_board_view ... ok
test mcp_server::tools_impl::season::tests::the_agent_reads_the_boards_own_view ... ok
test commands::slices::tests::the_board_expectation_adapter_answers_a_key_without_a_session ... ok
test commands::slices::tests::the_board_expectation_adapter_answers_none_without_a_club ... ok
test a_file_without_a_rust_type_is_reported ... ok
test a_rust_type_without_a_file_is_reported ... ok
test a_file_older_than_its_rust_type_is_reported ... ok
test a_failed_regeneration_leaves_the_checked_in_files_alone ... ok
test two_rust_types_with_one_declaration_are_not_reported ... ok
test two_rust_types_with_one_name_are_reported ... ok
test no_two_wire_types_share_a_typescript_name ... ok
test the_checked_in_typescript_matches_the_rust_wire_types ... ok
test regenerating_replaces_stale_and_orphaned_files ... ok
```

Revert checks (each anchor matched 1 time; files restored):

| id | exit | totals | failing tests |
|---|---|---|---|
| V6 | 101 | 10 passed, 2 failed | an_older_edition_mandate_without_its_basis_explains_nothing, an_older_takeover_contract_without_its_basis_explains_nothing |
| V7 | 101 | 30 passed, 4 failed | a_takeover_request_held_at_the_matches_points_keeps_the_cut_as_a_part, an_edition_request_held_at_the_matches_points_keeps_the_cut_as_a_part, a_takeover_request_held_at_zero_keeps_the_lift_as_a_part, an_edition_request_held_at_zero_keeps_the_lift_as_a_part (a_takeover_contract_keeps_what_its_request_was_built_from passed) |
| V8 | 101 | 33 passed, 1 failed | an_edition_mandate_keeps_its_forecast_as_its_request_basis |
| V9 | 101 | 0 passed, 1 failed | a_legacy_seasons_objectives_are_recorded_as_review_pressure |

# Part B: 10b at 22882abebfb1455634a949519c20fb4ca88faaa3 (as expected)

`git log --oneline -8`:
```
22882abeb feat(board): the reasons name what holding the request within its matches took off or added
d169d54fe Merge branch 'feat/board-explanation' into feat/board-explanation-ui
2a502a88f fix(board): the reasons are what the mandate kept, and add up to its request
a303168b1 fix(board): Home's wage-budget line reads today's wages, not the season's end
9d5a0f225 test(harness): read the board state's game answer without an unsafe optional chain
2dbe415cb Merge remote-tracking branch 'origin/feat/board-explanation' into feat/board-explanation-ui
49da595be chore(board): regenerate ExpectationBasis for its reworded field docs
682c99ff0 test(harness): the board's in-season states answer objective rows that match their target
```

`git diff --stat origin/feat/board-explanation HEAD`:
```
 docs/ARCHITECTURE.md                               |   2 +-
 src-tauri/crates/ofm_core/examples/page_fixture.rs |   9 +-
 src-tauri/crates/ofm_core/src/board_objectives.rs  | 239 ++++++++++++++++++++++++++++++++++++++--------
 src-tauri/crates/ofm_core/src/firing.rs            |   4 +-
 src-tauri/crates/ofm_core/src/manager_standing.rs  | 121 +++++++++++++++++++++--
 src-tauri/src/commands/slices.rs                   |  30 ++++--
 src/components/dashboard/boardWarningAlert.test.ts |  48 ++++++++++
 src/components/dashboard/boardWarningAlert.ts      |  40 ++++++++
 src/components/home/HomeBoardCard.test.tsx         | 318 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 src/components/home/HomeBoardCard.tsx              | 256 +++++++++++++++++++++++++++++++++++++++++++++++++
 src/components/home/HomeTab.test.tsx               |  50 ++++++++--
 src/components/home/HomeTab.tsx                    |  66 +++----------
 src/components/home/useBoardExpectation.ts         |  30 ++++++
 src/components/manager/ManagerTab.test.tsx         |  15 ++-
 src/components/manager/useManagerStanding.ts       |   8 +-
 src/dev/pageHarness/boardCases.test.ts             |  97 +++++++++++++++++++
 src/dev/pageHarness/boardCases.ts                  | 175 ++++++++++++++++++++++++++++++++++
 src/dev/pageHarness/fixtureAnswers.test.ts         |  11 +++
 src/dev/pageHarness/fixtureAnswers.ts              |   2 +
 src/dev/pageHarness/harnessPage.test.ts            |  18 ++++
 src/dev/pageHarness/harnessPage.ts                 |  14 +++
 src/dev/pageHarness/mount.tsx                      |  12 ++-
 src/dev/styleGuide/main.tsx                        |   2 +
 src/i18n/INTENTIONAL_SAME.json                     |   9 +-
 src/i18n/locales/cs.json                           |  41 +++++++-
 src/i18n/locales/de.json                           |  41 +++++++-
 src/i18n/locales/en.json                           |  41 +++++++-
 src/i18n/locales/es.json                           |  41 +++++++-
 src/i18n/locales/fr.json                           |  41 +++++++-
 src/i18n/locales/id.json                           |  41 +++++++-
 src/i18n/locales/it.json                           |  41 +++++++-
 src/i18n/locales/pt-BR.json                        |  41 +++++++-
 src/i18n/locales/pt.json                           |  41 +++++++-
 src/i18n/locales/ru.json                           |  41 +++++++-
 src/i18n/locales/tr.json                           |  41 +++++++-
 src/i18n/locales/zh-CN.json                        |  41 +++++++-
 src/pages/Dashboard.test.tsx                       |  38 ++++++++
 src/pages/Dashboard.tsx                            |  26 +++--
 src/services/boardService.test.ts                  |  36 +++++++
 src/services/boardService.ts                       |  12 +++
 src/store/generated/BoardDemands.ts                |  15 ++-
 src/store/generated/ManagerStanding.ts             |   6 ++
 42 files changed, 2031 insertions(+), 170 deletions(-)
```

## Step 2 (kept in tree for all later steps)

a. Regeneration exit 0 (170s), check exit 0. **Changed `BoardDemands.ts`**, not ExpectationBasis.ts. Confirmed separately: with the committed file, the_checked_in_typescript_matches_the_rust_wire_types FAILS ("out of date: BoardDemands.ts", 8 passed, 1 failed). Copy `fixups/src/store/generated/BoardDemands.ts`.
b. npm ci exit 0; fixture:pages exit 0 (241s). `boardExpectation` is an **object**.
```ts
export const managerStanding = {
  "board": "satisfied",
  "demands": {
    "met": 0,
    "total": 1,
    "wage_budget_kept": true,
  },
  "fans": "mixed",
  "warning": "none",
  "warning_cause": "results",
} satisfies ManagerStanding;
```
c. Biome Version: 2.5.5; format --write exit 0, "Formatted 11 files in 24ms. Fixed 1 file." (of 12 named).

Diff of a + c:
```diff
diff --git a/src/components/home/HomeBoardCard.test.tsx b/src/components/home/HomeBoardCard.test.tsx
index 7569a235d..de624567e 100644
--- a/src/components/home/HomeBoardCard.test.tsx
+++ b/src/components/home/HomeBoardCard.test.tsx
@@ -191,9 +191,7 @@ describe("HomeBoardCard", () => {
 
     fireEvent.click(screen.getByRole("button", { name: "Why the board expects this" }));
 
-    expect(
-      screen.getByText("Held within what the matches can give: -1.2 pts"),
-    ).toBeInTheDocument();
+    expect(screen.getByText("Held within what the matches can give: -1.2 pts")).toBeInTheDocument();
   });
 
   /**
diff --git a/src/store/generated/BoardDemands.ts b/src/store/generated/BoardDemands.ts
index 90f504cf1..b4d0569bd 100644
--- a/src/store/generated/BoardDemands.ts
+++ b/src/store/generated/BoardDemands.ts
@@ -9,7 +9,10 @@
  */
 export type BoardDemands = { met: number, total: number, 
 /**
- * Whether the wage budget is kept, shown beside the count and outside it; `None` on objectives
- * set before the mandates, which count it as one of their demands.
+ * Whether the wage bill is within the wage budget today, shown beside the count and outside
+ * it. It is read live all season, the wages alone: the row the board judges is only met once
+ * the league is complete, and a club in debt is told so by the board's finance warnings, not
+ * by this line. `None` on objectives set before the mandates, which count the wage budget as
+ * one of their demands, and when the club's finances cannot be read.
  */
 wage_budget_kept: boolean | null, };
```

## Rust gates

| command | exit | time | result |
|---|---|---|---|
| fmt --check | 0 | 4s | clean |
| clippy -D warnings | 0 | 17s (cached) | clean |
| clippy --features mcp | 0 | 9s (cached) | clean |
| test --workspace --no-fail-fast | **101** | 882s | 120 binaries: 6320 passed, **1 failed**, 80 ignored |
| test --lib --features mcp | 0 | 82s | 1155 passed, 0 failed, 1 ignored |
| -p ofm_core --lib manager_standing | 0 | 85s | 8 passed |
| board_objectives::tests::a_ | 0 | 0s | 16 passed |
| board_objectives::tests::the_wage | 0 | 1s | 1 passed |
| board_objectives::tests::without | 0 | 0s | 1 passed |

Workspace failure, verbatim (same as part A):
```
---- board_support_below_satisfied_is_recorded_as_finance_pressure stdout ----

thread 'board_support_below_satisfied_is_recorded_as_finance_pressure' (23077) panicked at crates/ofm_core/tests/finances_tests.rs:467:5:
assertion `left == right` failed
  left: (-12, 0)
 right: (-12, -4)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
error: test failed, to rerun pass `-p ofm_core --test finances_tests`
```

```
test manager_standing::tests::a_standing_carries_the_boards_warning ... ok
test manager_standing::tests::the_boards_other_bands_start_at_fifty_and_eighty ... ok
test manager_standing::tests::the_board_is_under_threat_exactly_where_it_warns ... ok
test manager_standing::tests::a_standing_serializes_as_two_words ... ok
test manager_standing::tests::the_fans_bands_start_at_eighty_sixty_forty_and_twenty ... ok
test manager_standing::tests::the_users_standing_reads_a_wage_bill_over_budget_as_overspent ... ok
test manager_standing::tests::the_users_standing_reads_the_wage_budget_from_todays_finances ... ok
test manager_standing::tests::the_users_standing_blames_what_the_letters_blame ... ok
test board_objectives::tests::a_club_the_board_set_no_mandate_for_gets_no_objectives ... ok
test board_objectives::tests::a_club_in_debt_within_its_wage_budget_reads_kept ... ok
test board_objectives::tests::a_club_in_debt_still_misses_the_financial_stability_row ... ok
test board_objectives::tests::a_contract_is_measured_on_the_phase_that_issued_it ... ok
test board_objectives::tests::a_league_nobody_leaves_is_mid_table_all_the_way_down ... ok
test board_objectives::tests::a_manager_appointed_after_the_last_match_is_set_no_objectives ... ok
test board_objectives::tests::a_manager_who_collects_the_contracts_points_meets_it ... ok
test board_objectives::tests::a_mandate_for_the_whole_edition_is_not_added_to_the_points_already_won ... ok
test board_objectives::tests::a_manager_taking_over_is_set_the_contracts_points_on_top_of_the_clubs ... ok
test board_objectives::tests::a_met_mandate_counts_as_met_whatever_the_wage_budget ... ok
test board_objectives::tests::a_season_asked_in_points_alone_gets_the_season_letter ... ok
test board_objectives::tests::a_season_short_of_the_place_and_the_points_misses_the_mandate ... ok
test board_objectives::tests::a_season_on_older_objectives_counts_every_row ... ok
test board_objectives::tests::a_target_reads_as_a_fight_against_the_drop_only_within_two_places_of_it ... ok
test board_objectives::tests::a_wage_bill_over_budget_reads_overspent_mid_season ... ok
test board_objectives::tests::a_season_that_collects_the_points_meets_the_mandate_below_its_place ... ok
test board_objectives::tests::the_wage_budget_line_reads_the_wages_today_not_the_seasons_end ... ok
test board_objectives::tests::without_finances_the_wage_budget_is_not_claimed ... ok
```

## Frontend gates (one at a time)

| command | exit | time | result |
|---|---|---|---|
| format:check | 0 | 1s | 1245 files |
| lint | 0 | 2s | 1247 files |
| knip | 0 | 2s | clean |
| build | 0 | 27s | ok |
| vitest src/i18n | 0 | 14s | 14 files, 101 tests passed |
| vitest scoped | 0 | 44s | 51 files, 506 tests passed |
| npm test | 0 | 357s | 530 files, 5737 tests passed |

Rerun under Node v24.24.0 (npm 11.21.3), one at a time: npm ci 0 (8s); format:check 0 (1s); lint 0 (1s); knip 0 (2s); build 0 (21s); vitest src/i18n 0 (12s, 14 files, 101 tests); vitest scoped 0 (42s, 51 files, 506 tests); npm test 0 (371s, 530 files, 5737 tests). S1 and F1 gave the same single failures, 12 passed, 1 failed.

## Revert checks (each anchor matched 1 time; restored to the step-2 tree)

| id | exit | totals | failing tests |
|---|---|---|---|
| W4 board_objectives | 101 | 33 passed, 2 failed | a_club_in_debt_within_its_wage_budget_reads_kept, the_wage_budget_line_reads_the_wages_today_not_the_seasons_end |
| W4 manager_standing | 101 | 7 passed, 1 failed | the_users_standing_reads_the_wage_budget_from_todays_finances |
| W5 | 101 | 34 passed, 1 failed | a_club_in_debt_within_its_wage_budget_reads_kept |
| W6 | 101 | 34 passed, 1 failed | a_club_in_debt_still_misses_the_financial_stability_row |
| S1 | 1 | 12 passed, 1 failed | names the points the matches held the request to |
| F1 | 1 | 12 passed, 1 failed | gives no verdict before the season starts |

(S1/F1 first crashed in my revert script before vitest ran, because of its argument splitting; both were rerun as specified.)

## Screenshots (`shots/`, 42 PNGs)

No page errors. unanswered and pastEdge include the after-"Why" probe where clicked.

| shot | unanswered | pastEdge | wage line | count line | MET rows |
|---|---|---|---|---|---|
| fixture-light-960x640 | [] | [] | Wage budget kept | 0/1 objectives met — Board satisfaction: 50% | none |
| fixture-light-1280x800 | [] | [] | Wage budget kept | 0/1 objectives met — Board satisfaction: 50% | none |
| fixture-dark-960x640 | [] | [] | Wage budget kept | 0/1 objectives met — Board satisfaction: 50% | none |
| fixture-dark-1280x800 | [] | [] | Wage budget kept | 0/1 objectives met — Board satisfaction: 50% | none |
| offCourse-light-960x640 | [] | [] | Wage budget overspent | 0/1 objectives met — Board satisfaction: 50% | none |
| offCourse-light-1280x800 | [] | [] | Wage budget overspent | 0/1 objectives met — Board satisfaction: 50% | none |
| offCourse-dark-960x640 | [] | [] | Wage budget overspent | 0/1 objectives met — Board satisfaction: 50% | none |
| offCourse-dark-1280x800 | [] | [] | Wage budget overspent | 0/1 objectives met — Board satisfaction: 50% | none |
| onCourse-light-960x640 | [] | [] | Wage budget kept | 0/1 objectives met — Board satisfaction: 50% | none |
| onCourse-light-1280x800 | [] | [] | Wage budget kept | 0/1 objectives met — Board satisfaction: 50% | none |
| onCourse-dark-960x640 | [] | [] | Wage budget kept | 0/1 objectives met — Board satisfaction: 50% | none |
| onCourse-dark-1280x800 | [] | [] | Wage budget kept | 0/1 objectives met — Board satisfaction: 50% | none |
| takeover-light-960x640 | [] | [] | Wage budget kept | 0/1 objectives met — Board satisfaction: 50% | none |
| takeover-light-1280x800 | [] | [] | Wage budget kept | 0/1 objectives met — Board satisfaction: 50% | none |
| takeover-dark-960x640 | [] | [] | Wage budget kept | 0/1 objectives met — Board satisfaction: 50% | none |
| takeover-dark-1280x800 | [] | [] | Wage budget kept | 0/1 objectives met — Board satisfaction: 50% | none |

- Board alert visible at the top of offCourse at 960x640 in both themes: "The board has warned you over your results and the club's finances — see what it expects".
- fixture reads "Wage budget kept". Takeover has no place row. No in-season MET row.
- Observation, harness data only: in boardCases.ts the offCourse/onCourse `BASIS` parts add to 58.5 (54.5+1.5+2-0.5+1+0), but `requested_points` is 57.5. The card's reasons therefore don't add up there. Takeover (24) and the generated fixture do.
- Observation: the three harness cases' cards read "Win at least 15/6 matches", while boardCases.ts supplies "Milestone: 15/6 league wins" (the generated fixture card shows the Milestone wording). Not investigated.
