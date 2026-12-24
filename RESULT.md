Cloud run board-10b-r3-23dec: DONE

Two gates failed: `npm run build` (TS2345) and one test timeout in B4.

**Setup:** worked. apt libs, Rust 1.95.0, `npm ci` (all exit 0). Node 24.24.0 (matches the `build-check.yml` pin, not necessarily the newest LTS line; 22 and 24 were preinstalled, default 22; no .nvmrc). Preinstalled Playwright 1.63.0, chromium-1243 (159.0.8154.112).

**B1:** `7676c2bdffde5ca55bf5abfca999833e47be24a8` (as expected)
```
7676c2bdf Merge branch 'feat/board-explanation' into feat/board-explanation-ui
f6ac4fed4 fix(mcp): the board's course reads "not judged" before any match is judged
87edf5f2b docs(board): a debt line on the card is still the maintainer's call, not a ruling
bdcefb0e7 Merge remote-tracking branch 'upstream/develop' into feat/board-explanation
9b8cae048 test(harness): the board states' reasons add up to the points asked
7d4ad584a test(finances): the support-pressure test charges the manager's own stint
```

**B2**
- The first B2a run was stopped at the background time limit mid-compile. No cargo process was left; the restarted run compiled in 9m 26s, exit 0.
- a. `OFM_UPDATE_TS_TYPES=1 ... --test wire_types`: exit 0, 9 passed. Rerun: exit 0, 9 passed. **Changed (none expected):** `src/store/generated/BoardDemands.ts`, so the committed file is stale (copy in `fixups/`):
```diff
diff --git a/src/store/generated/BoardDemands.ts b/src/store/generated/BoardDemands.ts
index b4d0569bd..83e9afc75 100644
--- a/src/store/generated/BoardDemands.ts
+++ b/src/store/generated/BoardDemands.ts
@@ -11,8 +11,9 @@ export type BoardDemands = { met: number, total: number,
 /**
  * Whether the wage bill is within the wage budget today, shown beside the count and outside
  * it. It is read live all season, the wages alone: the row the board judges is only met once
- * the league is complete, and a club in debt is told so by the board's finance warnings, not
- * by this line. `None` on objectives set before the mandates, which count the wage budget as
+ * the league is complete. A club in debt is told so by the dashboard's finance alert and the
+ * board's finance warnings, not by this line; whether the card should name a debt too is
+ * still open. `None` on objectives set before the mandates, which count the wage budget as
  * one of their demands, and when the club's finances cannot be read.
  */
 wage_budget_kept: boolean | null, };
```
- b. `npm run fixture:pages`: exit 0 (666 KB).
- c. Biome 2.5.5; format:check exit 0, "Checked 1247 files", no fixes.

**B3**

| Gate | Exit | Result | Time |
|---|---|---|---|
| fmt --check | 0 | clean | 6s |
| clippy -D warnings | 0 | clean | 586s |
| clippy --features mcp | 0 | clean | 120s |
| test --workspace | 0 | 6351 passed, 0 failed, 80 ignored | 1587s |
| test --lib --features mcp | 0 | 1182 passed, 0 failed, 1 ignored | 466s |

**B4**

| Gate | Exit | Result |
|---|---|---|
| format:check | 0 | clean |
| lint | 0 | clean |
| knip | 0 | clean |
| build | **2** | tsc error; vite build never ran |
| vitest src/i18n | 0 | 14 files, 101 tests passed |
| vitest focused | **1** | 46 files passed, 1 failed; 485 tests passed, 1 failed |
| npm test | **1** | 530 files passed, 1 failed; 5777 tests passed, 1 failed |
| failing file alone | 0 | 1 file, 4 tests passed |

Build failure:
```
src/dev/pageHarness/boardCases.ts(198,63): error TS2345: Argument of type '{ board_objectives: BoardObjective[]; active_competition_ids: string[]; active_region_ids: string[]; available_staff_market_last_activity_date: string; career_token: number; ... 26 more ...; youth_scouting_assignments: never[]; }' is not assignable to parameter of type '{ active_competition_ids: string[]; active_region_ids: string[]; available_staff_market_last_activity_date: string; board_objectives: { description: string; id: string; met: false; objective_type: string; target: number; }[]; ... 27 more ...; youth_scouting_assignments: never[]; }'.
  Types of property '"board_objectives"' are incompatible.
    Type 'BoardObjective[]' is not assignable to type '{ description: string; id: string; met: false; objective_type: string; target: number; }[]'.
      Type 'BoardObjective' is not assignable to type '{ description: string; id: string; met: false; objective_type: string; target: number; }'.
        Types of property '"met"' are incompatible.
          Type 'boolean' is not assignable to type 'false'.
```
`withUserBalance` and its `typeof gameState` type come from 6551a03ad on this branch.

Test failure in focused (5260ms) and full (5569ms) runs, limit 5000ms:
```
 FAIL  src/dev/pageHarness/squadFilterNavigation.test.tsx > Squad filter navigation > retains the squad filters when returning from a player profile
Error: Test timed out in 5000ms.
 ❯ src/dev/pageHarness/squadFilterNavigation.test.tsx:115:3
```

**B5** (each anchor matched once; files restored)

| Check | Exit | Failing tests | Totals |
|---|---|---|---|
| N1 | 101 | tests::a_board_expectation_with_nothing_judged_gives_no_verdict | 2 passed, 1 failed |
| N2 | 1 | gives no verdict before its first judged match | 13 passed, 1 failed |
| H1 | 1 | gives every in-season state reasons that add up to the points asked | 7 passed, 1 failed |

**B6** (no page errors; Vite stopped afterwards). The inDebt alert shows the -1,250,000 balance rounded to one decimal (-€1.3M).

| Shot (`shots/`) | unanswered | pastEdge() | Dashboard alert | Wage line |
|---|---|---|---|---|
| inDebt-light-960x640.png, inDebt-light-960x640-card.png | [] | [] | Finances critical — balance -€1.3M, runway 0 week(s) | Wage budget kept |
| inDebt-light-1280x800.png, inDebt-light-1280x800-card.png | [] | [] | Finances critical — balance -€1.3M, runway 0 week(s) | Wage budget kept |
| inDebt-dark-960x640.png, inDebt-dark-960x640-card.png | [] | [] | Finances critical — balance -€1.3M, runway 0 week(s) | Wage budget kept |
| inDebt-dark-1280x800.png, inDebt-dark-1280x800-card.png | [] | [] | Finances critical — balance -€1.3M, runway 0 week(s) | Wage budget kept |
| offCourse-light-960x640-why.png | [] | [] | The board has warned you over your results and the club's finances — see what it expects | Wage budget overspent |
| offCourse-light-1280x800-why.png | [] | [] | The board has warned you over your results and the club's finances — see what it expects | Wage budget overspent |
| offCourse-dark-960x640-why.png | [] | [] | The board has warned you over your results and the club's finances — see what it expects | Wage budget overspent |
| offCourse-dark-1280x800-why.png | [] | [] | The board has warned you over your results and the club's finances — see what it expects | Wage budget overspent |

inDebt: no board-warning alert. offCourse reasons (all four shots; no "Held within" line):
- Squad rated 6 of 20 by Club OVR: worth 54.5 pts
- Last season's form: +1.5 pts
- Honours: +2 pts
- Resources: -1.5 pts
- Coaching staff: +1 pts

Note on shots: Home shows "Preseason", 1 July 2031, beside a mid-season card because the harness draws board states over a fresh fixture career, by design (`boardCases.ts` comment).

Note: this branch starts at 7676c2bdf, the tested commit.
