Cloud run w570-1-q1-30dec: DONE

050da86b. Compile fixes: none.
**MISSED: fault c** (first value box `max={Infinity}`): 576 pass; the cap test types only into Max.

**Step 1** (Node 24.24.0, Rust 1.95.0): npm ci, format:check, lint, fixture:pages (219s), knip, build, test all exit 0. 595 files, 7013 passed (423s).

**Faults** (baseline 576 passed):
- a: playersService "asks for both value bounds in the stored currency" (4 fail)
- b: viewFilters "says nothing matches when Min value (€) alone empties the list"
- d: PlayerListFilters "offers no value range unless asked"
- e: PlayerListFilters "reports a range bound as a number, and null when cleared" (19 fail)
- f: ScoutingTab "asks the backend for the scoutable players up to the value typed"
- g: PlayersListTab.value "asks the backend for the least value typed, and leaves the figure as typed" (2 fail)

**Layout**: exit 0, 92 of 92. No workflow runs it; no transfers/scouting pages.

**Shots** (transfers, scouting, youth via sidebar; no World Editor players tab). Harness can't answer transfers, scouting or typed-value queries: c/d show its error, not filtered lists. No sideways page scroll.
- Lines a/b/c/d: players 3/4/4/4, transfers 3/5/5/5, scouting 4/4/4/5.
- Transfers: filters end at 608 (b), 756 (c/d) of 640; list starts below window; value boxes wholly below on open. Page 644, 799 >640.
- Scouting: filters start below window (890, 990, 1207, 1207). c/d shots scrolled by typing, as are transfers'.
- Players: first row visible (339, 375, 466; 493 only due to the error banner). Search placeholder cut at 960. Table scrolls 739>606 (en), 962>768 (de), 1041>768 (ru).
- Squad: 3 lines, row 518, table 984>974.
- Youth: 2 lines, row 1203 of 800.
