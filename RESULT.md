Cloud run wboard-10-q2-30dec: DONE

User's manager, wip/board-calibration 2288a340ebbbdabd76407b3e6c5026deed4b599c. Seeds 21-32, 30 careers each, 5 seasons (360 careers per lambda). Lambda 0.3 is the code's value. The result branch starts at ae5e94e, the session's starting commit.

## Steps
- apt-get install: exit 0. rustc 1.95.0. `npm ci` not run (no npm command used).
- `cargo test --release -p season-harness --test measure_board_sack --no-run` (CARGO_INCREMENTAL=0, debug=0): exit 0, 3m 28s. Unedited rebuild: exit 0. Only the season-harness test was built, not the Tauri app crate.
- Seed 21, 2 careers: switch unset = OFM_LAMBDA=0.3 (md5 74f435e8...), 0.5 differs. Unedited build = scratch build with switches off (md5 2b051389..., 15 rows).
- 24 runs, 4 at a time, all exit 0: lambda 0.3 655-925 s, lambda 0.5 852-1033 s.
- analyze10.py reproduces wboard-2's published lambda 0.3 marks from its raw rows.

Scratch switch (full diff, with the trace and weekly renewals: board-sack/scratch-edits.diff):
```
+fn lambda() -> f64 {  // cached in a OnceLock
+    std::env::var("OFM_LAMBDA").map_or(ROLLOVER_DRIFT, |v| v.parse().expect("a lambda"))
+}
-    let remaining = (1.0 - ROLLOVER_DRIFT) * (f64::from(satisfaction) - NEUTRAL);
+    let remaining = (1.0 - lambda()) * (f64::from(satisfaction) - NEUTRAL);
```

## 1. The marks (rate ± SE by seed (x/n))

"?" = the band edge is within one SE of the rate, so not settled.

| mark | target | 0.3 all | 0.3, 18+ seniors | 0.5 all | 0.5, 18+ seniors |
|---|---|---|---|---|---|
| sacked while on course | 0 | 0.0000±0.0000 (0/76) PASS | 0.0000±0.0000 (0/46) PASS | 0.0000±0.0000 (0/66) PASS | 0.0000±0.0000 (0/44) PASS |
| met every mandate, still sacked | ≤0.03 | 0.0000±0.0000 (0/62) PASS | 0.0000±0.0000 (0/2) no real evidence | 0.0000±0.0000 (0/64) PASS | 0.0000±0.0000 (0/5) no real evidence |
| same, completed seasons before the sacking only | ≤0.03 | 0.0312±0.0316 (2/64) MISS ? | 0.5000±0.3750 (2/4) MISS | 0.0725±0.0339 (5/69) MISS | 0.5000±0.1871 (5/10) MISS |
| one season ≥13 under: sacked by end of next | 0.35-0.55 | 0.3242±0.0342 (59/182) MISS ? | 0.4889±0.0357 (44/90) PASS | 0.3129±0.0337 (51/163) MISS | 0.4706±0.0314 (40/85) PASS |
| two in a row: sacked by end of second | 0.78-0.92 | 0.5769±0.0527 (15/26) MISS | 0.8333±0.1389 (5/6) PASS ? | 0.6111±0.1221 (11/18) MISS | 0.8000±0.2000 (4/5) PASS ? |
| same pairs (seasons ≤3+4), by end of the season after | 0.78-0.92 | 0.8000±0.0967 (12/15) PASS ? | 1.0000±0.0000 (5/5) MISS, tiny count | 0.8000±0.0980 (8/10) PASS ? | 1.0000±0.0000 (4/4) MISS, tiny count |

In plain words (both lambdas unless said):
- Never sacked while on course: **passed**.
- Met every mandate and still sacked: **passed** counting the sacking season (the 18+ samples, 2 and 5 careers, say nothing). Counting only seasons completed before the sacking, **missed**; this worsens at 0.5 over all seasons (2/64 to 5/69).
- One bad season: **misses low** over all seasons, **passes** with 18+ seniors.
- Two in a row, by end of the second season: **misses low** over all seasons, **passes** with 18+ seniors (5-6 careers, not settled).
- Two in a row, by end of the season after: the opposite. **Passes** over all seasons (not settled), **misses high** with 18+ seniors (4-5 careers).
- No verdict on the four one-bad or two-in-a-row rows changes between 0.3 and 0.5.

## 2. Sacked within 5 seasons

| | lambda 0.3 | lambda 0.5 |
|---|---|---|
| all | 0.2111±0.0244 (76/360) | 0.1833±0.0211 (66/360) |
| eng-d1 | 0.2250±0.0351 (27/120) | 0.2333±0.0333 (28/120) |
| eng-d2 | 0.1833±0.0366 (22/120) | 0.1083±0.0260 (13/120) |
| pt-d1 | 0.2250±0.0351 (27/120) | 0.2083±0.0358 (25/120) |

## 3. What the sackings came from

Points of satisfaction lost since last satisfied, summed over sacked careers.

| | lambda 0.3 (76) | lambda 0.5 (66) |
|---|---|---|
| results | 2436 | 2163 |
| season review | 1136 | 1051 |
| finance | 93 | 60 |
| largest cause: results / finance / review | 70 / 1 / 5 | 61 / 1 / 4 |
| sacked in April | 51 | 57 |
| drift over the same spells (net, signed) | 339 | 381 |

## Limits
- SE by seed. Two-in-a-row rests on 4-26 careers.
- As before, renewals are delegated weekly (35% raise, 3 years); no signings or tactics. Squads run down: median seniors 19, 19, 18, 16, 15 by season; share of careers under 18 in season 5: 0.949 (lambda 0.3), 0.947 (0.5). The 18+ filter may bias.
- Delegation failed 420 times per lambda (no assistant manager), in 4 careers each.
- A sacking counts in season k until the next season's first match. A sacked season's points come from playing on under a successor.
- Only England and Portugal. Cause = fall since last satisfied, not the whole spell.
- Added to wboard-2's analysis: on-course for 18+ seasons, and the largest-cause counts.

Per-season and per-decile tables, raw rows (.txt.gz, DELEGATE lines left out), test and analysis: `board-sack/`.
