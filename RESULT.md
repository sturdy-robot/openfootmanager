Cloud run w1883-12-q2-30dec: DONE

Commit efef442f9415b9546b17f578f09d5171eebf435f, fresh worktree, rustc 1.95.0. Setup (apt, toolchain) worked. No code changed, no println added. npm ci not run (no npm command used).

Run from `src-tauri`, one after the other. Differences from the workflow: `--manifest-path Cargo.toml` (not `src-tauri/Cargo.toml`); for nightly, added `--release` and the test-name filter.

1. `cargo test --release --locked --manifest-path Cargo.toml -p season-harness --test settled_distribution -- --ignored --nocapture`
   exit 0, 1726 s (incl. build). `2 passed; 0 failed; 0 ignored; 0 measured; 15 filtered out; finished in 1459.33s`
2. `cargo test --release --locked --manifest-path Cargo.toml -p season-harness --test nightly -- --ignored --nocapture ten_seasons_keep_the_world_supplied_by_the_youth_intake`
   exit 0, 308 s (incl. build). `1 passed; 0 failed; 0 ignored; 0 measured; 12 filtered out; finished in 253.73s`

Failing assertions: none.

## Settled world

"Club" = seniors with a club (the gated share); "all" = everyone, as the test prints it.

| seed | season | S club | A club | S all | A all | mean | wonderkids |
|---|---|---|---|---|---|---|---|
| 1 | 10 | 1.21% | 9.11% | 1.03% | 7.78% | 69.94 | 0.14% |
| 1 | 15 | 1.43% | 10.04% | 1.19% | 8.44% | 69.99 | 0.13% |
| 1 | 20 | 1.97% | 11.33% | 1.59% | 9.22% | 70.44 | 0.14% |
| 2 | 10 | 1.58% | 9.41% | 1.33% | 7.95% | 70.10 | 0.11% |
| 2 | 15 | 1.70% | 10.37% | 1.40% | 8.73% | 70.05 | 0.10% |
| 2 | 20 | 2.16% | 11.56% | 1.77% | 9.38% | 70.44 | 0.16% |
| avg | 10 | 1.394% | 9.261% | 1.184% | 7.866% | | |
| avg | 15 | 1.563% | 10.206% | 1.298% | 8.588% | | |
| avg | 20 | 2.065% | 11.445% | 1.678% | 9.299% | | |

Opening free agents: seed 1 3766, seed 2 3693.

Free agents after seasons 1 to 20:

- seed 1: 3185, 1716, 2038, 1856, 1782, 1713, 2048, 1850, 1645, 1275, 1723, 1615, 1356, 1128, 1573, 1570, 1404, 1332, 1923, 1913. Lowest 1128, season 14.
- seed 2: 3102, 1716, 2028, 1854, 1806, 1725, 2059, 1834, 1632, 1346, 1761, 1674, 1357, 1140, 1611, 1623, 1431, 1368, 1945, 1912. Lowest 1140, season 14.

## Ten seasons (seeds 1, 2, 3; 80 clubs)

Does not print free agents. Players with a club, start then seasons 1 to 10:

- seed 1: 1840; 2092, 2183, 2205, 2200, 2213, 2248, 2247, 2184, 2171, 2146
- seed 2: 1840; 2095, 2169, 2209, 2217, 2216, 2226, 2220, 2229, 2193, 2156
- seed 3: 1840; 2104, 2183, 2203, 2240, 2215, 2199, 2211, 2182, 2180, 2150
