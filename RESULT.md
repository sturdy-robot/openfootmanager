Cloud run wboard-4-q1-30dec: DONE

Base `62bff1d65705066a6f3204965c1fffbf7c17b3fa`. Setup worked (apt, Rust 1.95.0, 4 cores). The script is `src-tauri/crates/season-harness/scripts/board_fit.py` (there is no `scripts/board_fit.py`). `npm ci` was not run: no npm command was needed. Files are in `results/wboard-4-q1-30dec/`.

## Runs (release, CARGO_INCREMENTAL=0, debug=0, pinned with taskset)
| step | exit | time | result |
|---|---|---|---|
| build (`--no-run`) base / refit tree | 0 / 0 | 4m02s / 4m41s | |
| rows everything 21-32 / 33-40 | 0 / 0 | 197 s / 264 s | 1 passed each; 68400 / 45600 matches, 3600 / 2400 edition rows |
| rows followed 21-32 / 33-40 | 0 / 0 | 167 s / 227 s | 1 passed each; same counts, same scores as everything |
| mandates today / refitted | 0 / 0 | 187 s / 161 s | 1 passed each; 3360 mandates, 168 editions scored |
| `board_fit.py selftest` / `fit` | 0 / 0 | | SELFTEST PASS |
| `board_fit.py holdout` today / refitted | 1 / 1 | | G-R FAIL (pt-d1), MATCH PASS; stops before the band check |

No RUN FAILED lines. In three one-core logs (everything and followed 33-40, mandates today) libtest's `test … ... ` prefix shared a line with the first row; I stripped the prefix before parsing and in the committed `.gz`. Band tables come from `tables.py`, which calls the script's functions.

## 2. Match model (refitted on 21-32)
| | slope | home edge | draw weight | log loss 21-32 | log loss 33-40 |
|---|---|---|---|---|---|
| today | 0.0827 | 0.104 | 0.641 | 1.03523 | 1.03646 |
| refitted | 0.0971 | 0.1038 | 0.5681 | 1.03322 | 1.03464 |

On 33-40: draws actual 0.2157, today 0.2371, refitted 0.2144. Home wins actual 0.4313, today 0.4196, refitted 0.4314. Slope by division (refit): eng-d1 0.0979, eng-d2 0.0758, pt-d1 0.1171.

Held-out 33-40, mean points - xP per side, gap = own minus opponent's Club OVR at kick-off. SE clustered by match. * = outside ±0.05.

| division | gap | matches | today (SE) | refitted (SE) |
|---|---|---|---|---|
| pooled | < -4 | 6841 | -0.0784* (0.0143) | -0.0036 (0.0143) |
| pooled | -4 to -1.5 | 19793 | -0.0216 (0.0092) | +0.0148 (0.0092) |
| pooled | -1.5 to 1.5 | 18966 | +0.0077 (0.0015) | -0.0031 (0.0015) |
| pooled | 1.5 to 4 | 19803 | +0.0452 (0.0095) | -0.0138 (0.0095) |
| pooled | >= 4 | 6845 | +0.1100* (0.0153) | +0.0094 (0.0153) |
| eng-d1 | all | 15200 | +0.0110 (0.0017) | -0.0005 (0.0017) |
| eng-d1 | < -4 | 3433 | -0.0909* (0.0199) | -0.0141 (0.0199) |
| eng-d1 | -4 to -1.5 | 6363 | -0.0419 (0.0160) | -0.0046 (0.0160) |
| eng-d1 | -1.5 to 1.5 | 5404 | +0.0076 (0.0029) | -0.0031 (0.0029) |
| eng-d1 | 1.5 to 4 | 6368 | +0.0630* (0.0166) | +0.0030 (0.0166) |
| eng-d1 | >= 4 | 3435 | +0.1253* (0.0215) | +0.0224 (0.0215) |
| eng-d2 | all | 15200 | +0.0069 (0.0017) | -0.0044 (0.0017) |
| eng-d2 | < -4 | 1809 | -0.0216 (0.0283) | +0.0514* (0.0283) |
| eng-d2 | -4 to -1.5 | 6768 | +0.0552* (0.0159) | +0.0911* (0.0159) |
| eng-d2 | -1.5 to 1.5 | 6623 | +0.0018 (0.0026) | -0.0090 (0.0026) |
| eng-d2 | 1.5 to 4 | 6770 | -0.0330 (0.0163) | -0.0914* (0.0163) |
| eng-d2 | >= 4 | 1810 | +0.0405 (0.0302) | -0.0581* (0.0302) |
| pt-d1 | all | 15200 | +0.0142 (0.0017) | +0.0030 (0.0017) |
| pt-d1 | < -4 | 1599 | -0.1159* (0.0295) | -0.0435 (0.0295) |
| pt-d1 | -4 to -1.5 | 6662 | -0.0801* (0.0156) | -0.0441 (0.0156) |
| pt-d1 | -1.5 to 1.5 | 6939 | +0.0133 (0.0025) | +0.0025 (0.0025) |
| pt-d1 | 1.5 to 4 | 6665 | +0.1077* (0.0162) | +0.0490 (0.0162) |
| pt-d1 | >= 4 | 1600 | +0.1560* (0.0317) | +0.0581* (0.0317) |

**Mark (within 0.05 in every band):**
| bands failing | today 33-40 | refitted 33-40 | today 21-32 | refitted 21-32 |
|---|---|---|---|---|
| division × gap (15, the script's gate) | 8 FAIL | 5 FAIL (eng-d2 ×4, pt-d1 ≥4) | 7 FAIL | 8 FAIL (eng-d2 ×4, pt-d1 ×4) |
| pooled over divisions (5) | 2 FAIL | 0 PASS | 3 FAIL | 0 PASS |

Division means are within 0.05 for both sets on 33-40.

## 3. Settlement
Every match row is `engine`: 68400 + 45600 (everything) and 68400 + 45600 (followed). `scopes`: 2000 club-editions per division per scope, all engine; **scoreline 0, mixed 0**. So there is nothing to refit the scoreline constants on.

## 4. Season forecast
| | rho | sigma |
|---|---|---|
| today | 0.445 | 12.05 |
| refitted on 21-32 (2496 pairs, 3600 club-seasons) | 0.4918 | 13.118 |

Held-out 33-40, error = actual - forecast - carried residual (2400 club-seasons):
| div | today mean / RMSE | refitted mean / RMSE | own-fit rho / sigma on 33-40 (refitted model) |
|---|---|---|---|
| all | +0.266 / 12.928 | -0.023 / 12.948 | 0.4467 / 12.939 |
| eng-d1 | -0.841 / 12.767 | -1.185 / 12.716 | 0.4983 / 12.659 |
| eng-d2 | +1.317 / 12.828 | +1.074 / 12.961 | 0.3483 / 12.872 |
| pt-d1 | +0.323 / 13.185 | +0.041 / 13.164 | 0.4681 / 13.160 |

G-R (R², OVR+residual vs OVR+reputation, coefficients fitted on 21-32; passes if at most 0.02 lower):
| div | today | refitted | reputation |
|---|---|---|---|
| eng-d1 | 0.443 PASS | 0.440 PASS | 0.443 |
| eng-d2 | 0.185 PASS | 0.181 PASS | 0.198 |
| pt-d1 | 0.397 FAIL | 0.391 FAIL | 0.434 |

## 5. Mandates met, seeds 21-32 (%)
| OVR fifth | today s1 / s2 / s3 / all | refitted s1 / s2 / s3 / all |
|---|---|---|
| 1 (strongest) | 72.4 / 72.1 / 72.5 / 72.3 | 69.3 / 70.8 / 65.4 / 68.5 |
| 2 | 72.9 / 69.2 / 67.5 / 69.6 | 71.4 / 70.0 / 67.9 / 69.6 |
| 3 | 66.1 / 65.4 / 70.4 / 67.4 | 70.8 / 66.7 / 72.5 / 69.9 |
| 4 | 72.9 / 75.4 / 71.2 / 73.2 | 71.4 / 75.8 / 74.2 / 74.0 |
| 5 | 82.8 / 83.3 / 82.9 / 83.0 | 83.9 / 81.2 / 78.8 / 81.1 |
| all | 73.4 / 73.1 / 72.9 / 73.1 | 73.3 / 72.9 / 71.8 / 72.6 |

| mark | today | refitted |
|---|---|---|
| every fifth 55-75 (per-fifth totals) | FAIL (fifth 5: 83.0) | FAIL (fifth 5: 81.1) |
| spread between fifths ≤15 | FAIL (15.6) | PASS (12.6) |

Refit diff (`refit-constants.diff`): MATCH_ENGINE 0.0971 / 0.1038 / 0.5681, RESIDUAL_CARRY 0.4918, SEASON_POINTS_SPREAD 13.118 (in `mandate.rs`). SCORELINE and MODEL_VERSION unchanged. The tables use the unrounded `fitted.json`.

## Limits
- Match model, settlement and forecast cover eng-d1, eng-d2 and pt-d1 only; Argentina is in the mandates only, and its settlement was not counted.
- Settlement label = whether the result has a match report.
- SEs ignore correlation within a club, season or seed.
- `measure_mandates` runs 3 seasons; unfinished editions are not scored.
- The refitted constants change the run itself (different results, not only different verdicts), so the two mandate columns are not the same matches.
