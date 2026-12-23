Cloud run ofm-d23-e: DONE

**Finding: `squadFilterNavigation.test.tsx` is still flaky on tip1.** "retains the squad filters when returning from a player profile": `TestingLibraryElementError: Unable to find role="button" and name "Goalkeepers"` at `openSquad squadFilterNavigation.test.tsx:51:14`, the `await view.findByRole(...)` wait itself (all 9 logged unmodified-code failures; always the first test, ~1.4s).

Setup OK: apt exit 0, rustc 1.95.0, Node v22.24.0, 4 cores.

PART 1, tip1 a90794dfa; `npm ci` exit 0
- vitest (two files) x3 as ordered: each exit 1, `Test Files 2 failed (2)`, `Tests no tests`: `Failed to resolve import "./fixture.generated" from "src/dev/pageHarness/mount.tsx"`. Only pre* scripts generate it.
- `npm run build`: exit 0, 195s (generated the fixture)
- same x3 again: exit 0 `6 passed (6)` 8.01s; exit 1 `1 failed | 5 passed (6)` 7.63s; exit 0 `6 passed (6)` 8.92s
- extra, same x10: 4 pass, 6 fail (same message)
- extra, filter file alone x10: 8 pass, 2 fail (same)
- `npm test`: exit 0, `Test Files 526 passed (526)`, `Tests 5709 passed (5709)`, 370.18s
- `npm run format:check`: exit 0, `Checked 1237 files in 521ms. No fixes applied.`

REVERT CHECK (x3, each exit 1, `2 failed | 2 passed (4)`, restored). Failing: the "retains the squad filters…" and "starts with default filters…" tests.
- runs 1, 2: both `AssertionError: expected [ …(12) ] to have a length of 2 but got 12`
- run 3: first hit the flaky "Goalkeepers" error; second the row count

PART 2, tip2 6a2d07aae (package files same as tip1)
- `npm run build`: exit 0, 200s, fixture regenerated from tip2 (first 27s run reused tip1's)
- `useStagedConfirm.test.ts`: exit 0, `Test Files 1 passed (1)`, `Tests 10 passed (10)`
- `npm run format:check`: exit 0, `Checked 1236 files in 550ms. No fixes applied.`

No format commits or `cloud-art` pushes.
