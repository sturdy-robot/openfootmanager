Cloud run ofm-d23-j: DONE

Tested 3561a24ff. Setup OK (apt 0; Rust 1.95.0; Node v22.24.0; `npm ci` 0). Format commit 5e64a6037 pushed to `cloud-art/ofm-d23-j`; other checks predate it.

Backend:
- fmt --check: 0.
- clippy (mcp, -D warnings): 0, 396s.
- cargo test --workspace: 0, 1503s; 6302 passed, 0 failed, 80 ignored.
- src/store/generated: clean, no diff; `the_checked_in_typescript_matches_the_rust_wire_types ... ok`.

Frontend:
- build: **2**, 271s. `src/components/youthAcademy/YouthAcademyTab.tsx(40,14): error TS6133: 'i18n' is declared but its value is never read.`
- npm test: **1**, 409s. Files 1 failed | 526 passed (527); tests 2 failed | 5747 passed (5749). Both in YouthAcademyTab.test.tsx:
  1. "shows youth prospects only and routes row selection" (:516): `expect(element).not.toBeInTheDocument()`; found "Senior Pro" button.
  2. "prospects list > shows the prospects as cards, with the row's actions on each" (:811): `TestingLibraryElementError: Found multiple elements with the role "button" and name "common.playerActions"`
- format:check: **1** (YouthAcademyTab.test.tsx, YouthProspects.tsx, YouthProspectsTable.tsx, playerSquad.test.ts). Fixed by `biome format --write src`; recheck 0.
- lint: **1**. 1 warning (YouthAcademyTab.tsx:40:14 noUnusedVariables `i18n`), 158 infos.
- knip: 0.
- vitest src/i18n: 0; 14 files, 101 tests.

Reverts (all caught, restored; "base" = the two failures above):
- a: 5 failed/32 passed: "only offers the academy to a senior player the backend says is young enough"; "does not offer the academy when the backend says he is too old"; "does not offer a senior the backend says is too old"; both base.
- b: 1/15: "delegates eligible under-21 players to the youth academy".
- c: 1/2: only "keeps the newer answer when an older search resolves after it".
- d: 4/13: "keeps the prospects the backend says match the search"; "says so when no prospect passes the filters"; both base.
- e: 1/17: "keeps the academy age verdict through a mutation".
- f: exit 101: `a_squad_row_says_whether_he_is_young_enough_for_the_academy` FAILED (slices/squad.rs:226).
