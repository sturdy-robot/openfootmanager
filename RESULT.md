Cloud run board-fit-r2-v1: PARTIAL

Setup worked: apt libs installed (exit 0), Rust 1.95.0 from rust-toolchain.toml (clippy, rustfmt), numpy 2.5.3 + scipy 1.18.1 via pip. No npm. Used the existing checkout of origin (sturdy-robot fork) and added upstream.

1. `fit` = origin/cloud-src/board-fit-r2 (f1aa2b2efd099ee1ce6155f7deac026e6964a0ea). `git merge --no-edit upstream/develop`: merged cleanly. HEAD eb15b53ccd5299fa4395e394a3ca18b75a7979b9; upstream/develop 19d12cc72395de582ccf2abbe7eca403783720af.
2. `cargo fmt --all -- --check`: exit 0. clippy `-D warnings`: exit 0. clippy `--features mcp -D warnings`: exit 0. Only the 12 ts-rs "failed to parse serde attribute" warnings per run.
3. `cargo test --workspace --no-fail-fast`: exit 0, 114 result lines, 5862 passed, 0 failed, 74 ignored. `cargo test --lib --features mcp --no-fail-fast`: exit 0, 1046 passed, 0 failed, 1 ignored. Logs: test-workspace.txt, test-mcp.txt. `cargo test -p ofm_core --lib board_expectations::forecast`: 20 passed, 0 failed, incl. a_rescore_keeps_the_settlement_each_earlier_match_was_played_under (ok).
4. **`board_fit.py selftest`: exit 1, SELFTEST FAIL on the unmodified merged tree.** It ends:
   `board_fit.py line 547, in selftest: assert not calibration_gate(shipped_off, level), "a pooled pass must not stand in for the shipped set"` -> AssertionError.
   It never prints "SELFTEST PASS". The same assertion fails on the pre-merge fit branch (f1aa2b2ef), so the merge is not the cause. Before it fails, the by-mechanism band with h=1.0 prints `eng1 gap [-1.5, +1.5): 600 sides, mean points - xP -0.0443: PASS`, so the shipped_off set passes the gate and the test does not discriminate. Earlier asserts (empty, rho, season 6, divisions) pass.
5. Revert checks (tree restored with `git checkout -- src-tauri` after each):

| Mutation | Anchor count | Outcome | As expected |
|---|---|---|---|
| R1 forecast.rs `match settlement` | 1 | cargo test forecast: 19 passed, 1 failed: a_rescore_keeps_the_settlement_each_earlier_match_was_played_under (panicked at forecast.rs:569:9); no other failures | yes |
| P1 `if False:` | 1 | exit 1, line 524: "a fit with no consecutive club-editions must be refused" | yes |
| P2 `row["season"] < 2 ...` | 1 | exit 1, line 532: "G-R reads seasons 2 to 5 only, never season 6" | yes |
| P3 `return []` | 1 | exit 1, line 536: "a fitted division with no rows must fail" | yes |
| P4 `pooled_ok or ...` | 1 | exit 1, line 547: "a pooled pass must not stand in for the shipped set" | message matches, but NOT evidence: the unmutated tree fails the same line, so P4 is not shown to be caught by the mutation |

(Last 5 lines of each P run: traceback ending in the AssertionError above.)

Delivered on branch cloud-run/board-fit-r2-v1 (from ae5e94e): logs commit + this file.
