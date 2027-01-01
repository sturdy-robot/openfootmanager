Cloud run w809-10-q1-30dec: DONE

Corrected second push. Tested 412dbf968.

**Failure:** `tsc` and `npm run build` exit 2: `fixture.generated.ts(482,5): TS2353 ... '"first_played_season"' does not exist in type`. Code looks wrong: hand-written type lags serde. Scratch fix, then both exit 0:
```diff
--- a/src/store/types.ts
+++ b/src/store/types.ts
@@ -941,6 +941,7 @@ export interface GameStateData {
     rivalries?: unknown[];
     season_awards?: unknown[];
     departed_contenders?: unknown[];
+    first_played_season?: number | null;
   };
   active_region_ids?: string[];
   active_competition_ids?: string[];
```
**MISSED: none.**

1. wire_types: exit 0, 10 passed, 455s; generated diff empty.
2. fixture:pages exit 0, 204s. format:check, lint (162 infos), knip exit 0. npm test exit 0, 315s, 586 files, 6890 passed.
3. Failing tests (start=startProgress, table=CareerTable):
- a: start "keeps the count while the world screen is closed", "shows how many days of the past are played"
- b: start "takes the bar away once the world is built"
- c: start "takes the bar away when the world cannot be built"
- d: start "keeps the count…"; loadProgress "shows the days played when the list is closed and opened again"
- e: both a tests; careerService "reports each day of the past until the world is built"
- f: table "does not call an unrecorded career a first season"
- g, h: table "says that a veteran's earlier seasons are not recorded"
- i: table "says nothing of earlier seasons when none is missing", "says so when there is no career"

4. shots/ (real MainMenu, mocked IPC):
- Bar makes it jump. 1280x800: button 701→739, page starts scrolling.
- 960x640: de button 555→627, almost off screen; ru scrolls 232→304. Label wraps (de, ru), fine.
- History hint squeezed by the badge; very tall in ru.
- ru "6/12 СЕЗОНА" should be сезонов (pre-existing).
- Career card: nothing cut off. Chart card (717px) exceeds 640.
