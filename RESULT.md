Cloud run worldgen-1524-titles-24dec: BLOCKED

The 2-season check found Brazil DIVISION_SEASON rows, and the job requires none. Steps 2c, 2d and 3 were not run.

**Setup (worked)**
- apt install: exit 0. Rust 1.95.0 auto-installed. numpy 2.5.3, scipy 1.18.1.
- fetch: exit 0. AFTER = 461bb6f02e81c1a2adeeef4de10f5b7284326f22.
- Two worktrees of AFTER, separate CARGO_TARGET_DIR. BEFORE had the one `of_division` edit, never committed (now removed).

**Builds**
- AFTER clippy (`-p season-harness --all-targets -- -D warnings`): exit 0, 53s.
- release `--no-run`: AFTER exit 0, 219s; BEFORE exit 0, 201s.

**Check** (AFTER, P with SPREAD_SEASONS=2 SPREAD_SEEDS=71-71 SPREAD_WORLDS=shipped): exit 0, 140s.
`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 139.53s`
`DIVISION_DONE world=shipped seed=71`; 820 DIVISION_SEASON rows.

**Blocking:** BR season 2 has 20 rows in tier 1 and 20 in tier 2 (games=38, ovr present); season 1 has 0. England, Spain, Germany, Italy and France have both tiers in both seasons, as required. (AR tier 1 also has 20 rows in season 2, 0 in season 1.)

DIVISION_SEASON rows (absent combinations had none):

| nation | tier | season | rows |
|---|---|---|---|
| AR | 1 | 2 | 20 |
| BE | 1 | 1 | 20 |
| BE | 1 | 2 | 20 |
| BR | 1 | 2 | 20 |
| BR | 2 | 2 | 20 |
| DE | 1 | 1 | 20 |
| DE | 1 | 2 | 20 |
| DE | 2 | 1 | 20 |
| DE | 2 | 2 | 20 |
| ENG | 1 | 1 | 20 |
| ENG | 1 | 2 | 20 |
| ENG | 2 | 1 | 20 |
| ENG | 2 | 2 | 20 |
| ES | 1 | 1 | 20 |
| ES | 1 | 2 | 20 |
| ES | 2 | 1 | 20 |
| ES | 2 | 2 | 20 |
| FR | 1 | 1 | 20 |
| FR | 1 | 2 | 20 |
| FR | 2 | 1 | 20 |
| FR | 2 | 2 | 20 |
| HR | 1 | 1 | 20 |
| HR | 1 | 2 | 20 |
| IE | 1 | 1 | 20 |
| IE | 1 | 2 | 20 |
| IT | 1 | 1 | 20 |
| IT | 1 | 2 | 20 |
| IT | 2 | 1 | 20 |
| IT | 2 | 2 | 20 |
| NIR | 1 | 1 | 20 |
| NIR | 1 | 2 | 20 |
| NL | 1 | 1 | 20 |
| NL | 1 | 2 | 20 |
| PT | 1 | 1 | 20 |
| PT | 1 | 2 | 20 |
| SCO | 1 | 1 | 20 |
| SCO | 1 | 2 | 20 |
| SE | 1 | 1 | 20 |
| SE | 1 | 2 | 20 |
| WAL | 1 | 1 | 20 |
| WAL | 1 | 2 | 20 |
