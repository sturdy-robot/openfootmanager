Cloud run board-10b-r9-ui-30dec: DONE

Head 763ea0aefbb301662d3ba896123b69a72a504407. **It does not contain upstream develop 23954aa2c** (today's upstream develop tip), contrary to the job: merge base is 3fa5d4cfb (merge of #1670); 29 commits are missing, including e2f6b26f8 (Tauri 2.12 bump), so gates ran on pre-bump dependencies. origin wip/1512-board-r9 is still 763ea0a. Results are for 763ea0a as is.

Setup: apt exit 0; Node v22.24.0; rustc 1.95.0; `npm ci` 0; `npm run fixture:pages` 0 (real 3m7.411s).

A.
- `npm run format:check`: 0; "Checked 1278 files. No fixes applied."
- `npm run lint`: 0; "Checked 1280 files", "Found 161 infos."
- `npm run knip`: 0; 2 configuration hints (tailwindcss, .css).
- `npm run build`: 0 (22s).
- `vitest run src/i18n`: 0; 14/14 files, 101/101 tests.
- `npm test`: 0; 542/542 files, 6015/6015 tests, 296.00s.
No failures.

B. 960x640. Mouse and keyboard (focus + Enter) gave identical numbers; fresh context each.
- After Squad +1.5s: Squad tab shown; alert above the squad content (alert top 99, bottom 157; squad table top 655).
- Alert +1s: Home tab; activeElement.id `home-board-card`; card top 98.5 (bottom 460.5), inside viewport, wholly, and below the header (per screenshots).
- 2s later: card top 98.5.
- Console errors/page errors: none in either.
- Keyboard screenshot shows a focus ring on the card; mouse one does not.
- Full alert text ends "— see what it expects".

Shots: shots/alert-from-squad-{mouse,keyboard}-960x640.png (deviceScaleFactor 2).
