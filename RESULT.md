Cloud run board-1569-pre: DONE

Setup worked: apt libs installed; Rust 1.95.0 (rust-toolchain.toml); Node v26.14.0 (current `lts/*`, npm 11.21.3; container default was v22.23.5, replaced before the frontend gates, `npm ci` rerun under 26); Biome 2.5.5 (not 0.3.3).

## Source
Checked out origin/fix/scope-follows-the-appointment = bad1e929de9341a74e7a848f03d293dc8c226122 as `pre`. `git merge --no-edit upstream/develop`: "Already up to date." (no commits brought in). HEAD = bad1e929de9341a74e7a848f03d293dc8c226122; upstream/develop = 73e0a0a883ff2fdf0ab1d9f0628c7836d81eea04.

## Gates
| gate | command | exit | counts |
|---|---|---|---|
| fmt | cargo fmt --all -- --check | 0 | clean |
| clippy | cargo clippy --locked --workspace --all-targets -- -D warnings | 0 | clean |
| clippy mcp | same, --features mcp | 0 | clean |
| backend tests | cargo test --workspace --no-fail-fast | 0 | 5909 passed, 0 failed, 76 ignored (115 suites) |
| mcp tests | cargo test --lib --features mcp --no-fail-fast | 0 | 1047 passed, 0 failed, 1 ignored |
| wire_types | cargo test --manifest-path src-tauri/Cargo.toml --test wire_types | 0 | 9 passed, 0 failed, 0 ignored |
| world_tests | cargo test -p ofm_core --test world_tests | 0 | 4 passed: a_job_leaves_a_scope_that_filters_nothing_as_it_was ok; a_job_in_another_region_brings_the_new_clubs_league_into_scope ok; a_generated_world_promotes_and_relegates_for_three_seasons_running ok; a_brazilian_career_promotes_and_relegates_every_season ok |
| format:check | npm run format:check | 0 | |
| lint | npm run lint | 0 | |
| knip | npm run knip | 0 | |
| build | npm run build | 0 | |
| npm test | npm test | 0 | 498 files passed, 5433 tests passed |
| i18n | npm exec --no -- vitest run src/i18n | 0 | 13 files, 99 tests passed |

Failures: none. (Clippy prints ts-rs "failed to parse serde attribute" warnings for `alias`; not errors.)

`git status --short` after the frontend: only `?? test-mcp.txt` and `?? test-workspace.txt` (the logs being committed); no tracked file changed.

## Revert checks
Anchors in src-tauri/crates/ofm_core/src/end_of_season/mod.rs; tree restored with `git checkout -- src-tauri` before and after (status clean afterwards).
| id | anchor count | failed tests | expected failed |
|---|---|---|---|
| S1 (`let _ = regions;`) | 1 | none (4 passed, exit 0, ofm_core recompiled) | **NO** - a_job_in_another_region_brings_the_new_clubs_league_into_scope still passed: the mutant SURVIVED |
| S2 (unconditional extend) | 1 | a_job_leaves_a_scope_that_filters_nothing_as_it_was | yes. panic at crates/ofm_core/tests/world_tests.rs:311:5: `assertion failed: game.active_region_ids.is_empty() && game.active_competition_ids.is_empty()` |

S1 finding: removing the region extension is not caught by world_tests, so that test does not pin the region-adding line.
