Cloud run board-fit-r2-v2: DONE

Setup: python3 + `pip install numpy scipy` worked. No Rust/npm needed.

1. `git fetch origin cloud-src/board-fit-r2`; checked out detached. HEAD = 85d5b2413ef8073e6d584921e4735caa68b7cd3b (matches expected).

2. `python3 src-tauri/crates/season-harness/scripts/board_fit.py selftest` → exit code 0, ends with "SELFTEST PASS".
Full output:
```
SELFTEST match model: b 0.0674 (0.07) h 0.1240 (0.12) nu 0.5979 (0.6)
SELFTEST rho: 0.4524 (0.45)
BAND empty: no league match with both kick-off ratings to check, FAIL
BAND empty: FAIL
SELFTEST empty input fails the calibration
SELFTEST rho with no consecutive club-editions is refused
SELFTEST G-R leaves out season 6
SELFTEST a fitted division missing from the held-out rows fails G-R
BAND pooled eng1 engine gap [-inf, -4.0): 1000 sides, mean points - xP +0.0011: PASS
BAND pooled eng1 engine gap [+4.0, +inf): 1000 sides, mean points - xP -0.0010: PASS
BAND pooled: PASS
BAND pooled eng1 engine gap [-inf, -4.0): 1000 sides, mean points - xP +0.0011: PASS
BAND pooled eng1 engine gap [+4.0, +inf): 1000 sides, mean points - xP -0.0010: PASS
BAND pooled: PASS
BAND by-mechanism eng1 engine gap [-inf, -4.0): 1000 sides, mean points - xP +0.9040: FAIL
BAND by-mechanism eng1 engine gap [+4.0, +inf): 1000 sides, mean points - xP -1.1487: FAIL
BAND by-mechanism: FAIL
DECISION by-mechanism, the sets the game ships: FAIL (pooled, diagnostic: PASS)
SELFTEST the calibration gate reads the shipped sets
SELFTEST a missing seed is refused
SELFTEST a log with a failed seed is refused
SELFTEST PASS
```
(The BAND/DECISION FAIL lines are the selftest's deliberate negative cases.)

3. Revert checks (clean tree before/after each; tree clean at end):

| Mutant | Anchor count | Outcome (exit) | Expected? |
|---|---|---|---|
| P4 | 1 | exit 1, AssertionError "a pooled pass must not stand in for the shipped set" (line 550) | yes |
| P1 | 1 | exit 1, AssertionError "a fit with no consecutive club-editions must be refused" (line 524) | yes |
| P2 | 1 | exit 1, AssertionError "G-R reads seasons 2 to 5 only, never season 6" (line 532) | yes |
| P3 | 1 | exit 1, AssertionError "a fitted division with no rows must fail" (line 536) | yes |

All four mutants caught.
