Cloud run wboard-1-q1-30dec: DONE

Base 5b93e5bc9ad93c67350c6bd35ef83556348bf944. Setup worked (apt, Rust 1.95.0). Rows and outputs: `results/wboard-1/`.

## Runs (release, CARGO_INCREMENTAL=0, debug=0), all exit 0
Build 4m25s. `board_fit.py selftest`: SELFTEST PASS. `fit`: exit 0. `holdout`: exit 1 for both constant sets. Today stops at G-R eng-d2, so its bands below come from `tables.py` (same script functions). Refitted passes G-R and MATCH, and fails BAND eng-d2.

**Harness gap.** A finished league is archived before both harnesses read it. Unpatched, `measure_board_fit` gave no pt-d1 matches (seeds 21-32: 45600 matches, 141 s; 33-40: 30400, 96 s), and `measure_mandates` scored 72 of 192 issued editions (England only). A scratch, uncommitted patch made both also read `game.edition_archive`. England rows are identical before and after. Tables below use the patched runs unless marked (unpatched files are `asis-*`). Patch (`scratch-harness.diff`) and drivers are in `results/wboard-1/`; the drivers run from a folder holding `rows/` and the JSON files.

| patched run | matches | time |
|---|---|---|
| everything 21-32 / 33-40 | 68400 / 45600 | 276 s / 98 s |
| followed 21-32 / 33-40 | 68400 / 45600 | 146 s / 99 s |
| mandates 21-32 | 3360 mandates, 168 editions scored | 306 s |

## 2. Match model (match engine)
| | slope | home edge | draw weight | log loss 21-32 | log loss 33-40 |
|---|---|---|---|---|---|
| today | 0.0827 | 0.104 | 0.641 | 1.05243 | 1.05188 |
| refitted | 0.0697 | 0.1001 | 0.5918 | 1.05149 | 1.05060 |

Draws on 33-40: actual 0.2211, today 0.2368, refitted 0.2241. The followed-scope fit gives an identical constants file.

The forecast recomputed with today's constants matches the stored `ovr_points` to within 0.0003 on every edition row, so "today" is the game's own forecast.

`FIT_PART` slope, eng-d1 / eng-d2 / pt-d1: 0.0683 / 0.0595 / 0.0825. Rho: 0.4524 / 0.3950 / 0.4809.

Held-out 33-40, mean points - xP (SE clustered by match). Gap = own Club OVR minus opponent's, at kick-off. * = outside ±0.05.

| div | gap | matches | today | refitted |
|---|---|---|---|---|
| pooled | < -4 | 7251 | +0.0859* (0.0146) | +0.0187 (0.0146) |
| pooled | -4 to -1.5 | 20038 | +0.0432 (0.0092) | +0.0038 (0.0092) |
| pooled | -1.5 to 1.5 | 18311 | +0.0064 (0.0016) | -0.0007 (0.0016) |
| pooled | 1.5 to 4 | 20038 | -0.0253 (0.0094) | +0.0012 (0.0094) |
| pooled | ≥ 4 | 7256 | -0.0686* (0.0154) | -0.0102 (0.0154) |
| eng-d1 | all | 15200 | +0.0106 (0.0017) | +0.0045 (0.0017) |
| eng-d1 | < -4 | 3636 | +0.0591* (0.0204) | -0.0101 (0.0204) |
| eng-d1 | -4 to -1.5 | 6344 | +0.0172 (0.0164) | -0.0228 (0.0164) |
| eng-d1 | -1.5 to 1.5 | 5220 | +0.0070 (0.0029) | -0.0001 (0.0029) |
| eng-d1 | 1.5 to 4 | 6343 | +0.0125 (0.0169) | +0.0397 (0.0169) |
| eng-d1 | ≥ 4 | 3638 | -0.0421 (0.0216) | +0.0186 (0.0216) |
| eng-d2 | all | 15200 | +0.0052 (0.0017) | -0.0013 (0.0017) |
| eng-d2 | < -4 | 1943 | +0.1545* (0.0287) | +0.0882* (0.0287) |
| eng-d2 | -4 to -1.5 | 6687 | +0.0852* (0.0160) | +0.0461 (0.0160) |
| eng-d2 | -1.5 to 1.5 | 6570 | +0.0061 (0.0026) | -0.0010 (0.0026) |
| eng-d2 | 1.5 to 4 | 6685 | -0.0758* (0.0163) | -0.0496 (0.0163) |
| eng-d2 | ≥ 4 | 1945 | -0.1471* (0.0299) | -0.0898* (0.0299) |
| pt-d1 | all | 15200 | +0.0078 (0.0017) | +0.0013 (0.0017) |
| pt-d1 | < -4 | 1672 | +0.0647* (0.0307) | +0.0003 (0.0307) |
| pt-d1 | -4 to -1.5 | 7007 | +0.0267 (0.0155) | -0.0124 (0.0155) |
| pt-d1 | -1.5 to 1.5 | 6521 | +0.0062 (0.0026) | -0.0009 (0.0026) |
| pt-d1 | 1.5 to 4 | 7010 | -0.0113 (0.0159) | +0.0148 (0.0159) |
| pt-d1 | ≥ 4 | 1673 | -0.0351 (0.0322) | +0.0196 (0.0322) |

**Mark (±0.05 in every band), by division × gap (the script's own gate): today FAILS (6 bands), refitted FAILS (2 bands, eng-d2).** By gap band pooled over divisions: today FAILS (2), refitted PASSES. Division means pass for both. In sample (21-32), refitted fails pt-d1 < -4 (-0.0821) and ≥ 4 (+0.0725).

## 3. Settlement
Every match row in both scopes is `engine` (68400 + 45600 each), and every edition forecast is `MatchEngine` (3600 + 2400 each). **Scoreline: 0 in England and Portugal's leagues in the gate world; Argentina was not counted.** The scoreline constants therefore have no rows to check or refit.

## 4. Season forecast
| | rho | sigma |
|---|---|---|
| today | 0.445 | 12.05 |
| refitted on 21-32 | 0.4510 (2496 pairs) | 12.360 (3600) |

Held-out 33-40 (2400 club-seasons; error = actual - forecast - carried residual):

| div | today mean / RMSE / spread | refitted mean / RMSE / spread | own rho / sigma on 33-40, refitted model |
|---|---|---|---|
| all | +0.192 / 12.340 / 12.338 | +0.022 / 12.287 / 12.287 | 0.4602 / 12.287 |
| eng-d1 | -0.804 / 12.469 / 12.443 | -1.035 / 12.459 / 12.416 | 0.4677 / 12.412 |
| eng-d2 | +1.196 / 12.559 / 12.502 | +1.073 / 12.437 / 12.390 | 0.3533 / 12.376 |
| pt-d1 | +0.186 / 11.984 / 11.982 | +0.027 / 11.959 / 11.959 | 0.5179 / 11.932 |

Gate G-R (R², OVR+residual vs OVR+reputation; passes if not more than 0.02 lower):

| div | today | refitted | reputation |
|---|---|---|---|
| eng-d1 | 0.335 pass | 0.338 pass | 0.322 |
| eng-d2 | 0.132 FAIL | 0.137 pass (marginal) | 0.157 |
| pt-d1 | 0.353 pass | 0.358 pass | 0.371 |

The G-R coefficients are not in the game code; both columns fit them on 21-32.

## 5. Mandates met (all leagues, 3 seasons, followed scope)
| OVR fifth | season 1 | season 2 | season 3 | all | England only (unpatched) |
|---|---|---|---|---|---|
| 1 (strongest) | 68.2 | 69.2 | 64.2 | 67.1 | 64.9 |
| 2 | 65.6 | 70.4 | 68.3 | 68.3 | 65.3 |
| 3 | 66.7 | 67.5 | 73.3 | 69.3 | 71.9 |
| 4 | 71.9 | 70.0 | 74.2 | 72.0 | 72.6 |
| 5 | 87.0 | 81.2 | 80.8 | 82.7 | 76.7 |
| all | 71.9 | 71.7 | 72.2 | 71.9 | 70.3 |

Values are %. Mandates per cell: 192 (season 1), 240 (seasons 2 and 3), 672 per fifth (288 England only). Fifth 5 is over 75 in every season; all other cells are within 55-75. **Mark FAILS:** fifth 5 is 82.7 (limit 75), and the spread between fifths is 15.6 points (limit 15). England only: fifth 5 is 76.7 (fails), spread 11.8 (passes).

## Limits
- Match model, settlement and forecast cover eng-d1, eng-d2 and pt-d1 only. Argentina is in the mandates only.
- Settlement label = whether the result has a match report.
- Standard errors ignore correlation within a club, season or seed.
- `measure_mandates` fixes 3 seasons; its season is the one in which the result was read. 24 editions still unfinished at the end are not scored.
- The old constants were fitted on a different build and mix of settlements.
