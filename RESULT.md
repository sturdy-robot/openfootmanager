Cloud run slot2l: PARTIAL

Setup: worked (apt libs OK, Node v22.23.5, rust 1.95.0 auto-installed, `npm ci` exit 0, ensure-page-fixture generated fixture, exit 0).
Start: job = cd0cce35 (fetch gave the expected tip; 2f8c88cb is its parent). develop was 23 ahead; merged cleanly (193efdca, local only, not in result branch). All runs below are on the merged tree.

1. `vitest run src/components/tactics/TacticsTab.busy.test.tsx`: exit 1. Tests 1 failed | 3 passed (4).
 - ✓ turns the controls off while a saved tactic is being applied
 - ✓ turns the controls off while a delete is waiting for the save
 - ✓ turns the controls off while a preset's lookup is out
 - × holds a slot move made while a tactic is being applied until it has landed: `TestingLibraryElementError: Found multiple elements with the role "combobox" and name /^Slot position: /` (at TacticsTab.busy.test.tsx:179, the `findByRole`). The lookup now matches several slot selects, so it throws; it never reaches the assertions.

2. MUTANT (a) applied (`void handleSlotPositionChange(slotIndex, position)`), `vitest run src/components/tactics`: Test Files 1 failed | 36 passed (37); Tests 1 failed | 333 passed (334). The only failure is the same new test, with the same "Found multiple elements" message. It did NOT fail on `not.toContain("set_slot_position")`, so this run does not prove the test red for that reason. Restored with `git checkout HEAD -- src`.

3. tsc --noEmit: exit 0, no output.
 npm run lint: exit 0, "Checked 1149 files... Found 156 infos" (infos only).
 npm run format:check: exit 0, "Checked 1147 files".
 npm run knip: exit 0 (2 configuration hints: tailwindcss in ignoreDependencies; .css excluded).
 vitest run src/components src/pages src/hooks: exit 1. Test Files 1 failed | 374 passed (375); Tests 1 failed | 3535 passed (3536); Duration 269.88s. Only failure is the same busy test, same message.
 git status --short: clean.

Nothing fixed, as instructed.
