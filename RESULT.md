Cloud run ofm-d23-m: DONE

Tip 26b0fcd36ba9909006eec4cccde95663485577cd, Node v22.24.0. Setup OK (apt 0, Rust 1.95.0, `npm ci` 0).

- `npm run build`: exit 2, 274s (page fixture generation: 4m 08s). Error:
  `src/components/hallOfFame/HallOfFameWorldTab.tsx(7,33): error TS6133: 'CardHeader' is declared but its value is never read.`
  `vite build` did not run.
- `npm test`: exit 0, 394s. `Test Files  527 passed (527)`, `Tests  5751 passed (5751)`. No failures.
- `npm run format:check`: exit 1, 1s. `Checked 1243 files in 530ms. No fixes applied. Found 6 errors.` Files in src/components/hallOfFame/: HallOfFameWorldTab.test.tsx, LegendCard.tsx, LegendsSection.tsx, LegendsTable.tsx, StatTile.tsx, useLegendList.ts.
  `biome check --write` on those: exit 0, `Fixed 6 files.`. Pushed 4d736d537d870f57442dbd4ba2c1f14f23b9a963 to `cloud-art/ofm-d23-m`.
- `npm run lint`: exit 1, 1s. `Found 1 warning.` `Found 158 infos.` The warning: `HallOfFameWorldTab.tsx:7:33 lint/correctness/noUnusedImports` (`CardHeader`).
- `npm run knip`: exit 0, 2s; 2 configuration hints.
- `vitest run src/i18n`: exit 0, 12s, 14 files, 101 tests passed.

Reverts (`vitest run src/components/hallOfFame`, unmutated 14/14), all caught:
- a: 2 failed | 12 passed
  - `searches the legends by name`: expected [ 'Victor Vale', 'Nico North' ] to deeply equal [ 'Nico North' ]
  - `says so when no legend passes the filters`: Unable to find an element with the text: players.noMatch.
- b: 1 failed | 13 passed
  - `narrows the legends to a position group`: expected [ 'Victor Vale', 'Nico North' ] to deeply equal [ 'Nico North' ]
- c: 1 failed | 13 passed
  - `sorts by a figure's header, best first and then reversed`: expected [ 'Nico North', 'Victor Vale' ] to deeply equal [ 'Victor Vale', 'Nico North' ]
- d: 1 failed | 13 passed
  - `pages a long list`: expect(element).not.toBeInTheDocument(); expected document not to contain element, found the button "Legend 20"

Failures: HallOfFameWorldTab.test.tsx, "legends list". Source restored.
