Cloud run board-10ab-r1-23dec: DONE

**Both branches had moved past the expected sha (A by one commit; B by that commit plus its merge); I tested the tips.** A: `49da595befe716680dd5a205f8ecd59f70214601` (expected 6000d974…). B: `2dbe415cba042969a99753209592db4d28694339` (expected 682c99ff…). Each tip differs from its expected sha only in `src/store/generated/ExpectationBasis.ts` (2+/2-).

**Headline: 10b fails `npm run lint`** (1 error), and its committed `boardCases.test.ts` is unformatted (fixup included; the fixup does not cure the lint error). All else passed; all revert checks were caught.

Setup worked: apt 0, rustc/cargo 1.95.0, Node v22.24.0 (no .nvmrc), Python 3.13.18. Screenshots used the preinstalled Node Playwright/Chromium (deviation: the job asked for Python Playwright; I did not attempt to install it).

## Part A (10a)

| Command (src-tauri/) | exit | secs | result |
|---|---|---|---|
| test --locked --test wire_types | 0 | 615 | 9 passed |
| build --locked -p mcp-e2e --tests | 0 | 174 | built |
| test -p ofm_core --lib board_view | 0 | 178 | 9 passed |
| …--lib board_expectations::mandate | 0 | 0 | 30 passed |
| …--test finances_tests board_support | 0 | 97 | 7 passed |
| test -p domain board | 0 | 20 | 7 passed |
| test -p db the_board_state_survives | 0 | 129 | 1 passed |
| clippy --locked --workspace --all-targets -D warnings | 0 | 319 | clean |

Test names (all ok):
- wire_types: a_rust_type_without_a_file_is_reported, a_file_without_a_rust_type_is_reported, a_file_older_than_its_rust_type_is_reported, a_failed_regeneration_leaves_the_checked_in_files_alone, two_rust_types_with_one_declaration_are_not_reported, two_rust_types_with_one_name_are_reported, no_two_wire_types_share_a_typescript_name, the_checked_in_typescript_matches_the_rust_wire_types, regenerating_replaces_stale_and_orphaned_files
- board_view: a_contract_for_the_matches_left_counts_only_the_users_matches, a_takeovers_unjudged_result_still_counts_as_played, an_older_takeover_contract_without_its_basis_explains_nothing, a_takeover_contracts_basis_is_what_built_its_request, before_the_first_match_the_coming_mandate_is_shown_with_nothing_judged, the_pressure_and_its_cause_are_the_letters_own, the_basis_is_the_forecast_and_the_ambition_the_mandate_was_set_from, the_view_is_the_mandate_the_table_and_the_guards_reading, there_is_no_expectation_without_a_club_or_a_mandate
- mandate: a_leader_less_than_a_place_ahead_is_not_asked_for_the_title, a_clear_favourite_is_the_only_club_asked_for_the_title, a_favourite_the_rivals_ambition_catches_is_not_asked_for_the_title, a_leader_a_clear_place_ahead_is_asked_for_the_title, a_lone_club_tops_its_table_and_an_edition_without_matches_has_no_targets, a_manager_in_charge_from_the_first_match_answers_for_the_whole_edition, a_lone_rated_club_is_asked_for_points_not_a_place, a_manager_appointed_on_the_first_match_day_before_it_answers_for_the_edition, a_manager_appointed_after_the_last_match_gets_no_contract, a_manager_taking_over_mid_edition_gets_points_for_the_matches_left, ambition_alone_never_makes_a_title_demand, a_table_only_its_winner_survives_asks_the_others_for_points_not_the_title, an_ai_manager_appointed_after_the_days_match_answers_from_the_next_one, a_takeover_contract_keeps_what_its_request_was_built_from, an_edition_mandate_keeps_its_forecast_as_its_request_basis, four_level_leaders_are_none_of_them_asked_for_the_title, level_clubs_are_ranked_by_their_request_before_ambition_then_by_their_order, an_edition_under_way_at_the_worlds_opening_gets_its_mandates, an_edition_under_way_without_mandates_gets_none, mandates_are_issued_once, the_board_never_asks_for_a_place_in_the_drop_zone, every_rated_club_of_an_edition_not_yet_started_gets_its_mandate, targets_follow_the_clubs_ranked_by_expected_finish, the_mandate_is_met_by_the_finish_or_by_the_points, the_expected_finishes_share_out_the_places_of_the_table, the_ninth_of_twenty_is_asked_for_the_top_half, the_points_floor_sits_under_the_request_within_what_the_season_allows, the_phase_still_being_played_binds_a_split_season, the_wins_milestone_counts_the_expected_wins, the_weakest_club_is_asked_to_stay_up_not_to_finish_in_the_drop_zone
- finances: board_support_below_satisfied_is_recorded_as_finance_pressure, board_support_is_keyed_on_the_users_league_season_not_the_mirror, board_support_is_charged_inside_the_seasons_finance_envelope, board_support_in_the_grace_still_costs_its_full_charge, request_board_support_can_recover_runway_without_random_events, request_board_support_recovers_cash_crisis_and_applies_board_costs, request_board_support_rejects_second_support_package_in_same_season
- domain: a_stint_saved_before_the_pressure_record_reads_an_empty_one, a_board_state_survives_a_json_round_trip, a_forecast_saved_without_a_settlement_reads_as_unrecorded, an_empty_board_json_reads_as_the_default_state, a_mandate_saved_without_its_request_basis_reads_as_none, each_cause_adds_to_its_own_sum, an_ambition_entry_missing_its_fields_reads_as_stature_worth_nothing
- db: the_board_state_survives_a_save_and_a_fresh_load

Reverts (every anchor count 1; tree restored):

| id | exit | failing tests |
|---|---|---|
| V1 | 101 | a_takeovers_unjudged_result_still_counts_as_played (only) |
| V2 | 101 | a_takeover_contracts_basis_is_what_built_its_request (only) |
| V3 | 101 | a_takeover_contract_keeps_what_its_request_was_built_from (only) |
| V4 | 101 | an_edition_mandate_keeps_its_forecast_as_its_request_basis (only) |
| V5 (deletion compiled) | 101 | board_support_below_satisfied_is_recorded_as_finance_pressure, plus board_support_is_charged_inside_the_seasons_finance_envelope and board_support_in_the_grace_still_costs_its_full_charge |

## Part B (10b)

```
$ git log --oneline -6
2dbe415cb Merge remote-tracking branch 'origin/feat/board-explanation' into feat/board-explanation-ui
49da595be chore(board): regenerate ExpectationBasis for its reworded field docs
682c99ff0 test(harness): the board's in-season states answer objective rows that match their target
858888ae9 feat(board): Home counts the season target alone, with the wage budget apart
6145717d3 Merge remote-tracking branch 'origin/feat/board-explanation' into feat/board-explanation-ui
f0ff5af30 fix(i18n): the board's warning alerts no longer assume a male manager
$ git diff --stat origin/feat/board-explanation HEAD
 42 files changed, 1766 insertions(+), 157 deletions(-)
```
<details><summary>Full stat</summary>

```
 docs/ARCHITECTURE.md                               |   2 +-
 src-tauri/crates/ofm_core/examples/page_fixture.rs |   9 +-
 src-tauri/crates/ofm_core/src/board_objectives.rs  |  97 ++++++++-----
 src-tauri/crates/ofm_core/src/firing.rs            |   4 +-
 src-tauri/crates/ofm_core/src/manager_standing.rs  |  62 ++++++++-
 src-tauri/src/commands/slices.rs                   |  14 +-
 src/components/dashboard/boardWarningAlert.test.ts |  48 +++++++
 src/components/dashboard/boardWarningAlert.ts      |  40 ++++++
 src/components/home/HomeBoardCard.test.tsx         | 299 +++++++++++++++++++++++++++++++++++++++++
 src/components/home/HomeBoardCard.tsx              | 250 ++++++++++++++++++++++++++++++++++
 src/components/home/HomeTab.test.tsx               |  50 ++++++-
 src/components/home/HomeTab.tsx                    |  66 ++-------
 src/components/home/useBoardExpectation.ts         |  30 +++++
 src/components/manager/ManagerTab.test.tsx         |  15 ++-
 src/components/manager/useManagerStanding.ts       |   8 +-
 src/dev/pageHarness/boardCases.test.ts             |  90 +++++++++++++
 src/dev/pageHarness/boardCases.ts                  | 158 ++++++++++++++++++++++
 src/dev/pageHarness/fixtureAnswers.test.ts         |  11 ++
 src/dev/pageHarness/fixtureAnswers.ts              |   2 +
 src/dev/pageHarness/harnessPage.test.ts            |  18 +++
 src/dev/pageHarness/harnessPage.ts                 |  14 ++
 src/dev/pageHarness/mount.tsx                      |  12 +-
 src/dev/styleGuide/main.tsx                        |   2 +
 src/i18n/INTENTIONAL_SAME.json                     |   9 +-
 src/i18n/locales/cs.json                           |  40 +++++-
 src/i18n/locales/de.json                           |  40 +++++-
 src/i18n/locales/en.json                           |  40 +++++-
 src/i18n/locales/es.json                           |  40 +++++-
 src/i18n/locales/fr.json                           |  40 +++++-
 src/i18n/locales/id.json                           |  40 +++++-
 src/i18n/locales/it.json                           |  40 +++++-
 src/i18n/locales/pt-BR.json                        |  40 +++++-
 src/i18n/locales/pt.json                           |  40 +++++-
 src/i18n/locales/ru.json                           |  40 +++++-
 src/i18n/locales/tr.json                           |  40 +++++-
 src/i18n/locales/zh-CN.json                        |  40 +++++-
 src/pages/Dashboard.test.tsx                       |  38 ++++++
 src/pages/Dashboard.tsx                            |  26 ++--
 src/services/boardService.test.ts                  |  36 +++++
 src/services/boardService.ts                       |  12 ++
 src/store/generated/BoardDemands.ts                |  15 ++-
 src/store/generated/ManagerStanding.ts             |   6 +
 42 files changed, 1766 insertions(+), 157 deletions(-)
```
</details>

### B2
a. Regenerate exit 0 (134s), verify exit 0 (9 passed). **No file changed**: the committed BoardDemands.ts and ManagerStanding.ts already match (contrary to the job's expectation that BoardDemands.ts would change).
b. npm ci 0; fixture:pages 0 (205s). `boardExpectation` is an **object** (pre-season):
```ts
export const boardExpectation = {
  "basis": {
    "ambition": [{"factor":"recent_finishes","points":0.0},{"factor":"honours","points":0.28},{"factor":"resources","points":0.18},{"factor":"staff","points":0.14},{"factor":"reputation","points":0.14}],
    "clubs": 8,
    "last_season_points": 0.0,
    "ovr_rank": 2,
    "squad_points": 23.715029483639373,
  },
  "competition_id": "sco-d1",
  "competition_name": "Scotland League",
  "expected_wins": 6,
  "games": 14,
  "in_play": false,
  "pace": {
    "earned": 0,
    "expected": 0.0,
    "judged": 0,
    "line": 0.0,
    "on_course": true,
  },
  "points_floor": 21,
  "position_target": 3,
  "pressure": {
    "cause": "results",
    "drift": 0,
    "finance": 0,
    "results": 0,
    "review": 0,
  },
  "progress": {
    "clubs": 8,
    "place": 1,
    "played": 0,
    "points": 0,
    "remaining": 14,
  },
  "requested_points": 24.455029483639372,
  "scope": "full_edition",
  "season": 2031,
} satisfies BoardExpectationView | null;
```
c. Biome Version: 2.5.5. "Formatted 22 files. Fixed 1 file." → fixups/src/dev/pageHarness/boardCases.test.ts
```diff
diff --git a/src/dev/pageHarness/boardCases.test.ts b/src/dev/pageHarness/boardCases.test.ts
index c5de75295..5ef0e7ec7 100644
--- a/src/dev/pageHarness/boardCases.test.ts
+++ b/src/dev/pageHarness/boardCases.test.ts
@@ -55,10 +55,17 @@ describe("boardCases", () => {
   it("answers in-season objective rows that match the board's target", () => {
     const rowsOf = (board: Parameters<typeof boardHandlers>[0]) =>
       (
-        boardHandlers(board).get_active_game?.({}) as { board_objectives: { objective_type: string }[] }
+        boardHandlers(board).get_active_game?.({}) as {
+          board_objectives: { objective_type: string }[];
+        }
       ).board_objectives.map((objective) => objective.objective_type);
 
-    expect(rowsOf("offCourse")).toEqual(["LeaguePosition", "LeaguePoints", "Wins", "FinancialStability"]);
+    expect(rowsOf("offCourse")).toEqual([
+      "LeaguePosition",
+      "LeaguePoints",
+      "Wins",
+      "FinancialStability",
+    ]);
     expect(rowsOf("takeover")).toEqual(["LeaguePoints", "Wins", "FinancialStability"]);
     expect(boardHandlers("fixture").get_active_game).toBeUndefined();
   });
```

### B3

| Gate | exit | secs | result |
|---|---|---|---|
| fmt --check | 0 | 3 | clean |
| clippy -D warnings | 0 | 19 | clean |
| clippy --features mcp | 0 | 76 | clean |
| test --workspace --no-fail-fast | 0 | 841 | 120 result lines: 6304 passed, 0 failed, 80 ignored |
| test --lib --features mcp | 0 | 287 | 1153 passed, 0 failed, 1 ignored |
| test -p ofm_core --lib manager_standing | 0 | 93 | 6 passed |

manager_standing (all ok): the_boards_other_bands_start_at_fifty_and_eighty, a_standing_carries_the_boards_warning, the_board_is_under_threat_exactly_where_it_warns, the_fans_bands_start_at_eighty_sixty_forty_and_twenty, a_standing_serializes_as_two_words, the_users_standing_blames_what_the_letters_blame

### B4 (step-2 tree)

| Gate | exit | secs | result |
|---|---|---|---|
| format:check | 0 | 1 | 1245 files, no fixes |
| **lint** | **1** | 2 | 1247 files, 1 error, 157 infos |
| knip | 0 | 2 | 2 configuration hints |
| build | 0 | 23 | built |
| vitest src/i18n | 0 | 12 | 14 files, 101 tests passed |
| vitest scoped | 0 | 45 | 51 files, 505 tests passed |
| npm test | 0 | 379 | 530 files, 5736 tests passed |

Lint error (also reproduces on the unformatted committed file, exit 1):
```
src/dev/pageHarness/boardCases.test.ts:58:45 lint/correctness/noUnsafeOptionalChaining ━━━━━━━━━━━━━

  × Unsafe usage of optional chaining.
  
    56 │     const rowsOf = (board: Parameters<typeof boardHandlers>[0]) =>
    57 │       (
  > 58 │         boardHandlers(board).get_active_game?.({}) as {
       │                                             ^^
    59 │           board_objectives: { objective_type: string }[];
    60 │         }
  
  i If it short-circuits with 'undefined' the evaluation will throw TypeError here:
  
    59 │           board_objectives: { objective_type: string }[];
    60 │         }
  > 61 │       ).board_objectives.map((objective) => objective.objective_type);
       │         ^^^^^^^^^^^^^^^^
    62 │ 
    63 │     expect(rowsOf("offCourse")).toEqual([
```

### B5 (every anchor count 1; tree restored to step-2 state)

| id | exit | failing tests |
|---|---|---|
| F1 | 1 | gives no verdict before the season starts (1 of 12) |
| F2 | 1 | says on course when the guard does (1 of 12) |
| F3 | 1 | names what a warning blames and opens the board's card; says final warning and names both causes (2 of 3) |
| F4 (first form) | 1 | leads the alerts with the board's warning from the backend's standing (1 of 65) |
| R1 | 101 | the_users_standing_blames_what_the_letters_blame (1 of 6) |
| W1 lib | 101 | a_met_mandate_counts_as_met_whatever_the_wage_budget, the_wins_milestone_is_not_a_demand (2 of 30) |
| W1 adapter | 101 | the_manager_standing_adapter_counts_the_demands_as_the_board_does |
| W2 | 1 | shows the wage budget apart from the season target's count; says when the wage budget is kept; counts the board's demands as the backend does, not the rows (3 of 87) |
| W3 | 1 | shows the wage budget apart from the season target's count (1 of 12) |

### B6
`unanswered=[]` and `pastEdge=[]` on all 16 shots; no console errors. Files in shots/, each `<board>-<theme>-<size>.png` + `-card.png`:

| shot | unanswered | pastEdge |
|---|---|---|
| fixture-light-960x640 | [] | [] |
| fixture-light-1280x800 | [] | [] |
| fixture-dark-960x640 | [] | [] |
| fixture-dark-1280x800 | [] | [] |
| offCourse-light-960x640 | [] | [] |
| offCourse-light-1280x800 | [] | [] |
| offCourse-dark-960x640 | [] | [] |
| offCourse-dark-1280x800 | [] | [] |
| onCourse-light-960x640 | [] | [] |
| onCourse-light-1280x800 | [] | [] |
| onCourse-dark-960x640 | [] | [] |
| onCourse-dark-1280x800 | [] | [] |
| takeover-light-960x640 | [] | [] |
| takeover-light-1280x800 | [] | [] |
| takeover-dark-960x640 | [] | [] |
| takeover-dark-1280x800 | [] | [] |

Also offCourse `-why.png` (4) and `-960x640-alerts.png` (2).

- The harness does mount the dashboard shell: the alert "The board has warned you over your results and the club's finances — see what it expects" is visible on offCourse (both themes), absent elsewhere.
- offCourse shows "Wage budget overspent"; onCourse "Wage budget kept"; takeover "Wage budget kept".
- In-season rows match: "Finish in the top 5" (no "top 3"); takeover has no place row.
- Noticed: the fixture (pre-season) card also says "Wage budget overspent". In-season states sit on a 1 July pre-season shell (harness data). onCourse shows "Finish in the top 5 · MET" mid-season and "1/1 objectives met" (the canned row).
- **Wins rows render differently from their harness data:** the in-season cards show "Win at least 15 matches" / "Win at least 6 matches", while boardCases.ts answers "Milestone: 15 league wins" / "Milestone: 6 league wins"; the fixture card shows "Milestone: 6 league wins". Cause not investigated.
- The fixture card's "Finish in the top 3" matches its own 3rd-place target.

## Failures verbatim (all from the intentional reverts; testing-library DOM dumps and Rust backtrace notes omitted)

#### V1
```
thread 'board_view::tests::a_takeovers_unjudged_result_still_counts_as_played' (790) panicked at crates/ofm_core/src/board_view.rs:497:9:
assertion `left == right` failed
  left: (3, 0, 3)
 right: (3, 1, 2)
```

#### V2
```
thread 'board_view::tests::a_takeover_contracts_basis_is_what_built_its_request' (1098) panicked at crates/ofm_core/src/board_view.rs:560:61:
a forecast
```

#### V3
```
thread 'board_expectations::mandate::tests::a_takeover_contract_keeps_what_its_request_was_built_from' (1430) panicked at crates/ofm_core/src/board_expectations/mandate.rs:1017:14:
the contract keeps its basis
```

#### V4
```
thread 'board_expectations::mandate::tests::an_edition_mandate_keeps_its_forecast_as_its_request_basis' (1769) panicked at crates/ofm_core/src/board_expectations/mandate.rs:1051:13:
assertion `left == right` failed: a
  left: None
 right: Some(RequestBasis { squad_points: 25.656760767354648, form_points: 0.0 })
```

#### V5
```
thread 'board_support_below_satisfied_is_recorded_as_finance_pressure' (2186) panicked at crates/ofm_core/tests/finances_tests.rs:461:5:
assertion `left == right` failed
  left: (0, 0)
 right: (-12, 0)
thread 'board_support_is_charged_inside_the_seasons_finance_envelope' (2188) panicked at crates/ofm_core/tests/finances_tests.rs:1424:5:
assertion `left == right` failed
  left: (5, 5, 65, 10)
 right: (5, 5, 65, 15)
thread 'board_support_in_the_grace_still_costs_its_full_charge' (2187) panicked at crates/ofm_core/tests/finances_tests.rs:1448:5:
assertion `left == right` failed
  left: (12, 58, 0)
 right: (12, 58, 12)
```

#### F1
```
 FAIL  src/components/home/HomeBoardCard.test.tsx > HomeBoardCard > gives no verdict before the season starts
TestingLibraryElementError: Unable to find an element with the text: The season has not started yet: nothing is judged before the first match.. This could be because the text is broken up by multiple elements. In this case, you can provide a function for your text matcher to make your matcher more flexible.
```

#### F2
```
 FAIL  src/components/home/HomeBoardCard.test.tsx > HomeBoardCard > says on course when the guard does
TestingLibraryElementError: Unable to find an element with the text: On course. This could be because the text is broken up by multiple elements. In this case, you can provide a function for your text matcher to make your matcher more flexible.
```

#### F3
```
 FAIL  src/components/dashboard/boardWarningAlert.test.ts > boardWarningAlert > names what a warning blames and opens the board's card
AssertionError: expected { id: 'board_warning', …(3) } to deeply equal { id: 'board_warning', …(3) }
- Expected
+ Received
  {
    "id": "board_warning",
    "severity": "warn",
    "tab": "Home",
-   "text": "The board has warned you over the club's finances — see what it expects",
+   "text": "The board has warned you over your results — see what it expects",
  }
 FAIL  src/components/dashboard/boardWarningAlert.test.ts > boardWarningAlert > says final warning and names both causes
AssertionError: expected 'Final warning from the board over you…' to be 'Final warning from the board over you…' // Object.is equality
Expected: "Final warning from the board over your results and the club's finances — see what it expects"
Received: "Final warning from the board over your results — see what it expects"
```

#### F4
```
 FAIL  src/pages/Dashboard.test.tsx > Dashboard > leads the alerts with the board's warning from the backend's standing
TestingLibraryElementError: Unable to find an element with the text: board_warning. This could be because the text is broken up by multiple elements. In this case, you can provide a function for your text matcher to make your matcher more flexible.
```

#### W2
```
 FAIL  src/components/home/HomeBoardCard.test.tsx > HomeBoardCard > shows the wage budget apart from the season target's count
TestingLibraryElementError: Unable to find an element with the text: Wage budget overspent. This could be because the text is broken up by multiple elements. In this case, you can provide a function for your text matcher to make your matcher more flexible.
 FAIL  src/components/home/HomeBoardCard.test.tsx > HomeBoardCard > says when the wage budget is kept
TestingLibraryElementError: Unable to find an element with the text: Wage budget kept. This could be because the text is broken up by multiple elements. In this case, you can provide a function for your text matcher to make your matcher more flexible.
 FAIL  src/components/home/HomeTab.test.tsx > HomeTab > counts the board's demands as the backend does, not the rows
TestingLibraryElementError: Unable to find an element with the text: home.board.wageBudgetOverspent. This could be because the text is broken up by multiple elements. In this case, you can provide a function for your text matcher to make your matcher more flexible.
```

#### W3
```
 FAIL  src/components/home/HomeBoardCard.test.tsx > HomeBoardCard > shows the wage budget apart from the season target's count
Error: expect(element).not.toBeInTheDocument()

expected document not to contain element, found <span
  class="text-body text-fg"
>
  obj_finance
</span> instead
```

#### R1
```
thread 'manager_standing::tests::the_users_standing_blames_what_the_letters_blame' (3030) panicked at crates/ofm_core/src/manager_standing.rs:230:9:
assertion `left == right` failed
  left: Results
 right: Finances
```

#### W1a
```
thread 'board_objectives::tests::a_met_mandate_counts_as_met_whatever_the_wage_budget' (3411) panicked at crates/ofm_core/src/board_objectives.rs:1892:9:
assertion `left == right` failed
  left: BoardDemands { met: 3, total: 4, wage_budget_kept: Some(false) }
 right: BoardDemands { met: 1, total: 1, wage_budget_kept: Some(false) }
thread 'board_objectives::tests::the_wins_milestone_is_not_a_demand' (3427) panicked at crates/ofm_core/src/board_objectives.rs:1868:9:
assertion `left == right` failed
  left: BoardDemands { met: 3, total: 4, wage_budget_kept: Some(true) }
 right: BoardDemands { met: 1, total: 1, wage_budget_kept: Some(true) }
```

#### W1b
```
thread 'commands::slices::tests::the_manager_standing_adapter_counts_the_demands_as_the_board_does' (4761) panicked at src/commands/slices.rs:1260:9:
assertion `left == right` failed
  left: Ok(BoardDemands { met: 2, total: 4, wage_budget_kept: Some(true) })
 right: Ok(BoardDemands { met: 1, total: 1, wage_budget_kept: Some(true) })
```
