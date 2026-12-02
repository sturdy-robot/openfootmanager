Cloud run board-followed-1509b: DONE

**Setup:** apt libs installed (exit 0); Rust 1.95.0 per rust-toolchain.toml. The fork was already the workspace; fetched `feat/board-expected-points` and `upstream/develop`. No npm commands were needed, so no `npm ci`.

**Step 1 merge:** checked out 07a04868c40e724a8c20dfc82ba6170f072d9ab6, `git merge --no-edit upstream/develop` was clean (no conflicts, no rebase). Merged HEAD (not pushed): c0f69459683821079897c6071b0d381818ffc1b4.

**Compile gate:** `cargo clippy -p season-harness --all-targets -- -D warnings` exit 0 (48.7 s).

**Step 2:** `BOARD_SEEDS=2 BOARD_AI_SCOPE=followed cargo test --release -p season-harness --test measure_board -- --ignored --nocapture`. Exit code 0; wall time 463 s (includes release build). `test result: ok. 1 passed; 0 failed; finished in 284.68s`. No "RUN FAILED" lines.

**BOARD_AI_SUMMARY lines (verbatim):**
```
BOARD_AI_SUMMARY scope Followed
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 60 | 27, 0 | 0.450 | 49.9, 1.8% | -0.1
BOARD_AI_SUMMARY decile 2 | 60 | 31, 1 | 0.517 | 50.6, 0.0% | +1.2
BOARD_AI_SUMMARY decile 3 | 60 | 17, 1 | 0.283 | 51.5, 1.8% | -0.3
BOARD_AI_SUMMARY decile 4 | 60 | 20, 0 | 0.333 | 50.5, 6.7% | +0.3
BOARD_AI_SUMMARY decile 5 | 60 | 26, 1 | 0.433 | 50.1, 5.0% | +2.1
BOARD_AI_SUMMARY decile 6 | 60 | 33, 1 | 0.550 | 47.5, 6.7% | +0.1
BOARD_AI_SUMMARY decile 7 | 60 | 30, 1 | 0.500 | 51.2, 5.1% | -1.0
BOARD_AI_SUMMARY decile 8 | 60 | 24, 1 | 0.400 | 49.9, 5.0% | +0.2
BOARD_AI_SUMMARY decile 9 | 60 | 23, 3 | 0.383 | 48.3, 3.4% | -1.7
BOARD_AI_SUMMARY decile 10 | 60 | 31, 3 | 0.517 | 48.3, 7.0% | -0.8
```

**Per league (computed from board-followed.txt):**

| League | BOARD_AI_DEPARTURE | ending "sacked" | SEASON_END count | mean sat. | min | max |
|---|---|---|---|---|---|---|
| England First Division | 182 | 171 | 188 | 50.888297872340424 | 0 | 90 |
| England Second Division | 92 | 91 | 197 | 48.4263959390863 | 0 | 83 |
| Portugal League | 0 | 0 | 200 | 50.0 | 50 | 50 |

Total departures 274 = 262 sacked + 12 vacancy. In scope `followed`, Portugal League AI managers show no departures, and their satisfaction stays at exactly 50 in all 200 season-ends.

Raw output: board-followed.txt (untrimmed, repo root).
