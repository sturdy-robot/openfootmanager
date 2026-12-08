Cloud run board-1569-pre3: DONE

Setup worked: apt libs installed, Rust 1.95.0 (rust-toolchain.toml), Node v22.23.5, biome 2.5.5 (not 0.3.3).
Tree: `pre` = origin/fix/scope-follows-the-appointment 9a98e64fc1e5be8c950ec025bfefd087c2792b2c; `git merge --no-edit upstream/develop` said "Already up to date". HEAD = 9a98e64fc1e5be8c950ec025bfefd087c2792b2c; upstream/develop = 73e0a0a883ff2fdf0ab1d9f0628c7836d81eea04.

| gate | command | exit | counts |
|---|---|---|---|
| fmt | cargo fmt --all -- --check | 0 | |
| clippy | --locked --workspace --all-targets -D warnings | 0 | |
| clippy mcp | same + --features mcp | 0 | |
| test workspace | cargo test --workspace --no-fail-fast | 0 | 5910 passed, 0 failed, 76 ignored |
| test mcp | cargo test --lib --features mcp --no-fail-fast | 0 | 1047 passed, 0 failed, 1 ignored |
| wire_types | cargo test --manifest-path src-tauri/Cargo.toml --test wire_types | 0 | 9 passed, 0 failed, 0 ignored |
| world_tests | cargo test -p ofm_core --test world_tests | 0 | 5 passed (below) |
| npm ci | | 0 | |
| format:check / lint / knip / build | npm run | 0 / 0 / 0 / 0 | |
| npm test | | 0 | 498 files, 5433 tests passed |
| vitest src/i18n | npm exec --no -- | 0 | 13 files, 99 tests passed |

Failures: none.
world_tests (all ok): a_brazilian_career_promotes_and_relegates_every_season, a_generated_world_promotes_and_relegates_for_three_seasons_running, a_job_brings_in_a_league_that_lists_the_club_only_in_its_table, a_job_in_another_region_brings_the_new_clubs_league_into_scope, a_job_leaves_a_scope_that_filters_nothing_as_it_was.

Revert checks (end_of_season/mod.rs):
| id | anchor count | FAILED tests | expected failed |
|---|---|---|---|
| S1 | 1 | a_job_in_another_region_brings_the_new_clubs_league_into_scope; a_job_brings_in_a_league_that_lists_the_club_only_in_its_table (extra, not expected) | yes |
| S2 | 1 | a_job_leaves_a_scope_that_filters_nothing_as_it_was | yes |
| S3 | 1 | a_job_brings_in_a_league_that_lists_the_club_only_in_its_table | yes |
src-tauri restored after each (git checkout).

git status --short after the frontend: only untracked test-mcp.txt and test-workspace.txt; no tracked changes.
