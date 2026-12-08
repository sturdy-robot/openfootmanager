Cloud run board-1569-pre2: DONE

Setup worked: apt libs installed; Rust 1.95.0 (rust-toolchain.toml); Node v22.23.5 (installed one, not verified as lts/*); `npm ci` ok; biome 2.5.5 (not 0.3.3).
Used the existing checkout (origin = fork). Start commit ae5e94e7c56fd180c0873c07b9d51d42fc54c577.

## Source
- `pre` = origin/fix/scope-follows-the-appointment = 477f77a9e4a0aafc0c84d056ccb868ff5bc17dbd
- `git merge --no-edit upstream/develop`: "Already up to date." Nothing merged.
- HEAD 477f77a9e4a0aafc0c84d056ccb868ff5bc17dbd; upstream/develop 73e0a0a883ff2fdf0ab1d9f0628c7836d81eea04 (ancestor of HEAD).

## Gates
| gate | command | exit | counts |
|---|---|---|---|
| fmt | cargo fmt --all -- --check | 0 | clean |
| clippy | clippy --locked --workspace --all-targets -D warnings | 0 | clean |
| clippy mcp | same, --features mcp | 0 | clean |
| tests | cargo test --workspace --no-fail-fast | 0 | 5909 passed, 0 failed, 76 ignored (115 result lines) |
| tests mcp | cargo test --lib --features mcp --no-fail-fast | 0 | 1047 passed, 0 failed, 1 ignored |
| wire_types | cargo test --manifest-path src-tauri/Cargo.toml --test wire_types | 0 | 9 passed, 0 failed, 0 ignored |
| world_tests | cargo test -p ofm_core --test world_tests | 0 | 4 passed: a_job_leaves_a_scope_that_filters_nothing_as_it_was, a_job_in_another_region_brings_the_new_clubs_league_into_scope, a_generated_world_promotes_and_relegates_for_three_seasons_running, a_brazilian_career_promotes_and_relegates_every_season |
| format:check | npm run format:check | 0 | 1180 files |
| lint | npm run lint | 0 | 156 infos, no errors |
| knip | npm run knip | 0 | 2 config hints only |
| build | npm run build | 0 | built in 1.67s |
| npm test | npm test | 0 | 498 files, 5433 tests passed |
| i18n | npm exec --no -- vitest run src/i18n | 0 | 13 files, 99 tests passed |

Failures: none.

## Revert checks (clean tree before/after)
| id | anchor count | failed tests | expected failed |
|---|---|---|---|
| S1 | 1 | a_job_in_another_region_brings_the_new_clubs_league_into_scope (3 passed, 1 failed, exit 101) | yes |
| S2 | 1 | a_job_leaves_a_scope_that_filters_nothing_as_it_was (3 passed, 1 failed, exit 101) | yes |

Only the expected test failed in each; src-tauri restored afterwards.

## git status --short after frontend (and after reverts)
Tracked files unchanged. Only untracked: test-mcp.txt, test-workspace.txt (committed on result branch with this file in one commit).
