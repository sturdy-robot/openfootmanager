Cloud run board-10b-check-23dec: DONE

All gates exit 0; all five revert checks caught. One substitution: screenshots used the pre-installed Chromium.

## Setup
- apt libs: exit 0. Rust 1.95.0 (rust-toolchain.toml). 
- Node v26.15.1 (no .nvmrc or engines; newest LTS, CI uses `lts/*`), SHA256 OK. `npm ci` exit 0.
- Python 3.13.18, `pip install playwright` (1.66.1) worked; `python -m playwright install --with-deps chromium` exit 1: proxy `cdn.playwright.dev:443 — connect_rejected, HTTP 403`. Used the pre-installed Node Playwright (/opt/node22), Chromium 159.0.8154.112.
- The first 2a attempt was stopped at the 10-minute background limit while still compiling; rerun to completion (results below).

## 1. Tree
HEAD d69d88f614d56088cefe4a4d873dd75fb409d34e (matches expected). Base origin/feat/board-explanation 5156de23e2bc222c9011408c933552cab906ccde.
```
d69d88f61 test(harness): the board's card in four states for layout checks and screenshots
6ece6d1bf feat(ui): the board's card on Home and its warning on the dashboard
2f05d8411 feat(i18n): words for the board's card and its warning alert, in every locale
57b697c5b feat(board): the manager's standing names what the board blames
21014b262 Merge remote-tracking branch 'upstream/develop' into feat/board-explanation-ui
5156de23e chore(board): generated types for the board expectation; drop an unused re-export
```
```
 docs/ARCHITECTURE.md                               |   2 +
 docs/SAVE_SYSTEM_DESIGN.md                         |  52 ++
 scripts/page-layout-check.mjs                      |  18 +-
 scripts/page-layout-check.test.mjs                 |  13 +
 src-tauri/crates/db/src/lib.rs                     |   1 +
 src-tauri/crates/db/src/played_on_there.rs         | 771 +++++++++++++++++++++
 src-tauri/crates/db/src/save_copy.rs               |  39 +-
 src-tauri/crates/db/src/save_manager.rs            |   4 +-
 src-tauri/crates/ofm_core/examples/page_fixture.rs |   9 +-
 src-tauri/crates/ofm_core/src/firing.rs            |   4 +-
 src-tauri/crates/ofm_core/src/manager_standing.rs  |  60 +-
 src-tauri/src/commands/channel_save_copy.rs        |  22 +-
 src-tauri/src/commands/channel_save_delete.rs      | 728 +++++++++++++++++++
 src-tauri/src/commands/mod.rs                      |   1 +
 src-tauri/src/commands/slices.rs                   |   4 +-
 src-tauri/src/lib.rs                               |   3 +
 src-tauri/tests/wire_types.rs                      |   3 +
 src/components/dashboard/boardWarningAlert.test.ts |  48 ++
 src/components/dashboard/boardWarningAlert.ts      |  40 ++
 src/components/home/HomeBoardCard.test.tsx         | 232 +++++++
 src/components/home/HomeBoardCard.tsx              | 230 ++++++
 src/components/home/HomeTab.test.tsx               |  35 +
 src/components/home/HomeTab.tsx                    |  55 +-
 src/components/home/useBoardExpectation.ts         |  30 +
 src/components/manager/ManagerTab.test.tsx         |   5 +
 src/components/manager/useManagerStanding.ts       |   8 +-
 src/components/tactics/TacticsPlayerTable.tsx      |   2 +-
 src/dev/pageHarness/boardCases.test.ts             |  58 ++
 src/dev/pageHarness/boardCases.ts                  | 105 +++
 src/dev/pageHarness/fixtureAnswers.test.ts         |  11 +
 src/dev/pageHarness/fixtureAnswers.ts              |   2 +
 src/dev/pageHarness/harnessPage.test.ts            |  18 +
 src/dev/pageHarness/harnessPage.ts                 |  14 +
 src/dev/pageHarness/mount.tsx                      |  11 +-
 src/dev/styleGuide/main.tsx                        |   2 +
 src/i18n/INTENTIONAL_SAME.json                     |   9 +-
 src/i18n/locales/cs.json                           |  52 +-
 src/i18n/locales/de.json                           |  52 +-
 src/i18n/locales/en.json                           |  52 +-
 src/i18n/locales/es.json                           |  52 +-
 src/i18n/locales/fr.json                           |  52 +-
 src/i18n/locales/id.json                           |  52 +-
 src/i18n/locales/it.json                           |  52 +-
 src/i18n/locales/pt-BR.json                        |  52 +-
 src/i18n/locales/pt.json                           |  52 +-
 src/i18n/locales/ru.json                           |  52 +-
 src/i18n/locales/tr.json                           |  52 +-
 src/i18n/locales/zh-CN.json                        |  52 +-
 src/pages/Dashboard.test.tsx                       |  38 +
 src/pages/Dashboard.tsx                            |  26 +-
 src/pages/Settings.channelSaveDelete.test.tsx      | 202 ++++++
 src/pages/Settings.channelSaveDelete.tsx           | 155 +++++
 src/pages/Settings.tsx                             |   2 +
 src/services/boardService.test.ts                  |  36 +
 src/services/boardService.ts                       |  12 +
 src/services/channelSaveDeleteService.test.ts      |  65 ++
 src/services/channelSaveDeleteService.ts           |  20 +
 src/store/generated/CareersPlayedOnThere.ts        |   8 +
 src/store/generated/DeleteHereOutcome.ts           |   6 +
 src/store/generated/PlayedOnThere.ts               |   6 +
 60 files changed, 3736 insertions(+), 113 deletions(-)
```

## 2. Generated and formatted (fixups/ has the 4 changed files)
2a: regenerate exit 0 (9 passed), verify exit 0 (9 passed).
```diff
diff --git a/src/store/generated/ManagerStanding.ts b/src/store/generated/ManagerStanding.ts
index eecbca969..55f5e53e6 100644
--- a/src/store/generated/ManagerStanding.ts
+++ b/src/store/generated/ManagerStanding.ts
@@ -3,6 +3,7 @@ import type { BoardDemands } from "./BoardDemands";
 import type { BoardMood } from "./BoardMood";
 import type { BoardWarning } from "./BoardWarning";
 import type { FansMood } from "./FansMood";
+import type { WarningCause } from "./WarningCause";
 
 /**
  * The board's and the fans' view of a manager, as the Manager tab shows them.
@@ -12,6 +13,11 @@ export type ManagerStanding = { board: BoardMood, fans: FansMood,
  * The board's warning on record: none, a warning, or a final warning.
  */
 warning: BoardWarning, 
+/**
+ * What the board blames for its fall since it was last satisfied, as its warning letters name
+ * it (#1512). Results when nothing has fallen.
+ */
+warning_cause: WarningCause, 
 /**
  * The board's demands of the season so far, as the board counts them (#1514).
  */
```
2b: `npm ci` 0, `npm run fixture:pages` 0. `boardExpectation` is an object:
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
2c: biome Version: 2.5.5; `Formatted 22 files in 30ms. Fixed 3 files.`, exit 0.
```diff
diff --git a/src/components/home/HomeBoardCard.tsx b/src/components/home/HomeBoardCard.tsx
index 058b6a9f5..076e8e85c 100644
--- a/src/components/home/HomeBoardCard.tsx
+++ b/src/components/home/HomeBoardCard.tsx
@@ -176,9 +176,7 @@ function ObjectiveRows({ objectives }: { objectives: BoardObjective[] }) {
           ) : (
             <Circle aria-hidden="true" className="h-4 w-4 shrink-0 text-fg-subtle" />
           )}
-          <span
-            className={`text-body ${objective.met ? "text-positive line-through" : "text-fg"}`}
-          >
+          <span className={`text-body ${objective.met ? "text-positive line-through" : "text-fg"}`}>
             {objective.description}
           </span>
           <Badge variant={objective.met ? "success" : "neutral"} size="sm" className="ml-auto">
diff --git a/src/components/home/HomeTab.test.tsx b/src/components/home/HomeTab.test.tsx
index 8793086c9..92ccd7128 100644
--- a/src/components/home/HomeTab.test.tsx
+++ b/src/components/home/HomeTab.test.tsx
@@ -413,7 +413,7 @@ describe("HomeTab", (): void => {
       board: "satisfied",
       fans: "behind",
       warning: "none",
-    warning_cause: "results",
+      warning_cause: "results",
       demands: { met: 1, total: 2 },
     });
     const row = (id: string, objective_type: string, met: boolean) => ({
diff --git a/src/components/home/HomeTab.tsx b/src/components/home/HomeTab.tsx
index e3b2f72cd..7f0ad69a6 100644
--- a/src/components/home/HomeTab.tsx
+++ b/src/components/home/HomeTab.tsx
@@ -26,16 +26,7 @@ import HomeSquadOverviewCard from "./HomeSquadOverviewCard";
 import HomeSeasonStatusCard from "./HomeSeasonStatusCard";
 import HomeUnavailablePlayersCard from "./HomeUnavailablePlayersCard";
 import { isMessageVisible } from "../../utils/newsVisibility";
-import {
-  Dumbbell,
-  Mail,
-  Flame,
-  Scale,
-  Feather,
-  Users,
-  Crosshair,
-  UserCog,
-} from "lucide-react";
+import { Dumbbell, Mail, Flame, Scale, Feather, Users, Crosshair, UserCog } from "lucide-react";
 import { useTranslation } from "react-i18next";
 import HomeOnboardingChecklistCard from "./HomeOnboardingChecklistCard";
 import JobOpportunitiesCard from "./JobOpportunitiesCard";
```

## 3. Rust gates
| command | exit | s | result |
|---|---|---|---|
| fmt --check | 0 | 4 | clean |
| clippy -D warnings | 0 | 377 | clean |
| clippy --features mcp | 0 | 70 | clean |
| test --workspace | 0 | 932 | 6296 passed, 0 failed, 80 ignored (120 result lines) |
| test --lib --features mcp | 0 | 304 | 1153 passed, 0 failed, 1 ignored |
| test -p ofm_core --lib manager_standing | 0 | 189 | 6 passed |
```
test manager_standing::tests::the_board_is_under_threat_exactly_where_it_warns ... ok
test manager_standing::tests::the_boards_other_bands_start_at_fifty_and_eighty ... ok
test manager_standing::tests::a_standing_carries_the_boards_warning ... ok
test manager_standing::tests::a_standing_serializes_as_two_words ... ok
test manager_standing::tests::the_fans_bands_start_at_eighty_sixty_forty_and_twenty ... ok
test manager_standing::tests::the_users_standing_blames_what_the_letters_blame ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 2657 filtered out; finished in 0.00s
```

## 4. Frontend gates
| command | exit | s | result |
|---|---|---|---|
| format:check | 0 | 1 | 1245 files, no fixes |
| lint | 0 | 2 | 1247 files, no fixes |
| knip | 0 | 3 | no findings |
| build | 0 | 26 | built |
| vitest src/i18n | 0 | 17 | 14 files, 101 tests passed |
| vitest focused | 0 | 51 | 51 files, 500 tests passed |
| npm test | 0 | 430 | 530 files, 5731 tests passed |

## 5. Revert checks (each anchor matched 1; tree byte-identical to step 2 after each restore)

**F1**: exit 1, caught: gives no verdict before the season starts
```
     × gives no verdict before the season starts 22ms
 FAIL  src/components/home/HomeBoardCard.test.tsx > HomeBoardCard > gives no verdict before the season starts
TestingLibraryElementError: Unable to find an element with the text: The season has not started yet: nothing is judged before the first match.. This could be because the text is broken up by multiple elements. In this case, you can provide a function for your text matcher to make your matcher more flexible.
 Test Files  1 failed (1)
      Tests  1 failed | 8 passed (9)
```

**F2**: exit 1, caught: says on course when the guard does (only failure)
```
     × says on course when the guard does 17ms
 FAIL  src/components/home/HomeBoardCard.test.tsx > HomeBoardCard > says on course when the guard does
TestingLibraryElementError: Unable to find an element with the text: On course. This could be because the text is broken up by multiple elements. In this case, you can provide a function for your text matcher to make your matcher more flexible.
 Test Files  1 failed (1)
      Tests  1 failed | 8 passed (9)
```

**F3**: exit 1, caught: both of the first two tests
```
     × names what a warning blames and opens the board's card 12ms
     × says final warning and names both causes 2ms
 FAIL  src/components/dashboard/boardWarningAlert.test.ts > boardWarningAlert > names what a warning blames and opens the board's card
AssertionError: expected { id: 'board_warning', …(3) } to deeply equal { id: 'board_warning', …(3) }
- Expected
+ Received
-   "text": "The board has warned you over the club's finances — see what it expects",
+   "text": "The board has warned you over your results — see what it expects",
 FAIL  src/components/dashboard/boardWarningAlert.test.ts > boardWarningAlert > says final warning and names both causes
AssertionError: expected 'Final warning from the board over you…' to be 'Final warning from the board over you…' // Object.is equality
Expected: "Final warning from the board over your results and the club's finances — see what it expects"
Received: "Final warning from the board over your results — see what it expects"
 Test Files  1 failed (1)
      Tests  2 failed | 1 passed (3)
```

**F4**: exit 1, caught: first replacement used (vitest does not type-check)
```
     × leads the alerts with the board's warning from the backend's standing 1006ms
 FAIL  src/pages/Dashboard.test.tsx > Dashboard > leads the alerts with the board's warning from the backend's standing
TestingLibraryElementError: Unable to find an element with the text: board_warning. This could be because the text is broken up by multiple elements. In this case, you can provide a function for your text matcher to make your matcher more flexible.
 Test Files  1 failed (1)
      Tests  1 failed | 64 passed (65)
```

**R1**: exit 101, caught (plus unused variable `team_id` warning); 5 passed, 1 failed.
```
---- manager_standing::tests::the_users_standing_blames_what_the_letters_blame stdout ----

thread 'manager_standing::tests::the_users_standing_blames_what_the_letters_blame' (27177) panicked at crates/ofm_core/src/manager_standing.rs:230:9:
assertion `left == right` failed
  left: Results
 right: Finances
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    manager_standing::tests::the_users_standing_blames_what_the_letters_blame

test result: FAILED. 5 passed; 1 failed; 0 ignored; 0 measured; 2657 filtered out; finished in 0.00s
```

## 6. Screenshots (38 PNGs in shots/)
Per row: `<name>.png` and `<name>-card.png`. Also `offCourse-<theme>-<size>-why.png` (4) and `offCourse-<theme>-960x640-alerts.png` (2). No page errors; also empty after opening "why".

| shot | unanswered | pastEdge | board alert |
|---|---|---|---|
| fixture-light-960x640 | [] | [] | absent |
| fixture-light-1280x800 | [] | [] | absent |
| fixture-dark-960x640 | [] | [] | absent |
| fixture-dark-1280x800 | [] | [] | absent |
| offCourse-light-960x640 | [] | [] | visible |
| offCourse-light-1280x800 | [] | [] | visible |
| offCourse-dark-960x640 | [] | [] | visible |
| offCourse-dark-1280x800 | [] | [] | visible |
| onCourse-light-960x640 | [] | [] | absent |
| onCourse-light-1280x800 | [] | [] | absent |
| onCourse-dark-960x640 | [] | [] | absent |
| onCourse-dark-1280x800 | [] | [] | absent |
| takeover-light-960x640 | [] | [] | absent |
| takeover-light-1280x800 | [] | [] | absent |
| takeover-dark-960x640 | [] | [] | absent |
| takeover-dark-1280x800 | [] | [] | absent |

The harness does mount the dashboard shell: the alert "The board has warned you over your results and the club's finances — see what it expects" is visible on offCourse.

Observation: in the mocked boards, the objective rows and footer still come from the fixture career ("Finish in the top 3" under "Target: 5th or better"; "0/2 objectives met — Board satisfaction: 50%" when warned).
