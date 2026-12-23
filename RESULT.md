Cloud run ofm-d23-f: DONE

**Verdict:** squadFilterNavigation: 0 failures in 30 runs. squadListSortCareer "keeps the squad sort when returning from a player profile": 0 of 15 failed idle, 3 of 15 under load (still flaky).

Commit 50663a2a8c4a8e913a84fe638c209bfa841b6bb0, Node v22.24.0, 4 cores. Setup worked (apt exit 0, rustc 1.95.0).

- `npm ci`: exit 0, "added 236 packages".
- `npm run build`: exit 0, fixture generated, "built in 1.21s".

`vitest run` of squadFilterNavigation + squadListSortCareer:

**Idle, 15 runs:** all exit 0, each "Test Files 2 passed (2); Tests 6 passed (6)". Durations 8.51s–10.40s.

**Under `npm test`, 15 runs:** runs 1–3 and 5–13 exit 0, 2 passed (2) / 6 passed (6). Runs 4, 14, 15 exit 1, "Test Files 1 failed | 1 passed (2); Tests 1 failed | 5 passed (6)" (11.34s, 11.30s, 10.98s). Durations overall 10.29s–12.55s.

All three failures are identical (DOM dump omitted):

```
FAIL  src/dev/pageHarness/squadListSortCareer.test.tsx > Squad sort across profiles and careers > keeps the squad sort when returning from a player profile
TestingLibraryElementError: Unable to find role="button" and name "All positions"
❯ openSquad src/dev/pageHarness/squadListSortCareer.test.tsx:41:14
❯ src/dev/pageHarness/squadListSortCareer.test.tsx:72:19
```

The failing test took 1277ms, 1260ms, 1303ms.

Observation: the last two commits (a90794dfa, 50663a2a8) change only squadFilterNavigation.test.tsx. squadListSortCareer.test.tsx:41 still calls `findByRole` with no timeout. squadFilterNavigation did not fail.

Background `npm test` (one run, spanning all 15): exit 0, "Test Files 526 passed (526); Tests 5709 passed (5709)", 386.79s.

- `npm run format:check`: exit 0, "Checked 1237 files in 484ms. No fixes applied."

Nothing was fixed.
