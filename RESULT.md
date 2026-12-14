Cloud run board-9a-fixes2-14dec: DONE

Setup worked: apt libs installed; Rust 1.95.0 (rust-toolchain.toml); Node lts/* = v26.15.0 (container default was v22.23.5, so v26.15.0 installed from nodejs.org, `npm ci` rerun under it); Biome 2.5.5 (not 0.3.3).

## Tree
- origin/feat/board-mandates = 3ced22830b8fe8294ba94c51c6f5a6b8ec81c7d6 (as expected), branch `pre`.
- `git merge --no-edit upstream/develop`: "Already up to date". upstream/develop = 76b37aad47f2a06a2ea031ec5e3a603e8a78b362. HEAD = 3ced22830b8fe8294ba94c51c6f5a6b8ec81c7d6.
- Step 2 regeneration: exit 0, `git diff --stat` empty, no diff in src/store/generated, NO regeneration commit. Result branch = 3ced228 + RESULT.md + the two test logs.

## Gates
| gate | command | exit | counts |
|---|---|---|---|
| wire types (regen) | OFM_UPDATE_TS_TYPES=1 cargo test --test wire_types | 0 | 9 passed, no diff |
| wire types (check) | same, no variable | 0 | 9 passed |
| fmt | cargo fmt --all -- --check | 0 | |
| clippy | --locked --workspace --all-targets -D warnings | 0 | no errors |
| clippy mcp | same + --features mcp | 0 | no errors |
| workspace tests | cargo test --workspace --no-fail-fast | 0 | 6138 passed, 0 failed, 78 ignored |
| mcp tests | cargo test --lib --features mcp --no-fail-fast | 0 | 1123 passed, 0 failed, 1 ignored |
| format:check / lint / knip / build | npm run ... | 0 / 0 / 0 / 0 | |
| npm test | npm test | 0 | 520 files, 5631 tests passed |
| i18n | vitest run src/i18n | 0 | 14 files, 101 tests |
| selection/manager | vitest run src/components/teamSelection src/utils/backendI18n.test.ts src/components/manager | 0 | 10 files, 141 tests |

No failures anywhere. `git status --short` after the frontend gates: only the untracked test-workspace.txt and test-mcp.txt (no tracked changes).

## Named filters (all exit 0, none matched zero)
- board_expectations::mandate 28 passed
- board_expectations::ambition 10
- board_objectives 26
- slices::team_selection 21
- career::tests 42
- ai_hiring 24
- ai_manager_appointments 9
- board_state 19
- db board_objectives_follow_a_mid_season_move_through_save_and_load 1
- db the_board_state_survives_a_save_and_a_fresh_load 1
- domain board 4

## Reverts
Unmutated baseline: `a_contract_is_measured_on_the_phase_that_issued_it` passes; "says the points alone when the board asks for no place" passes (9/9 in ChosenClubCard.test.tsx).

| id | anchor count | failed tests | expected failed |
|---|---|---|---|
| A1 | 1 | board_objectives::tests::a_contract_is_measured_on_the_phase_that_issued_it (25 passed, 1 failed) | yes |
| A2 | 1 | board_objectives::tests::a_contract_is_measured_on_the_phase_that_issued_it (25 passed, 1 failed) | yes |
| A3 | 1 | objectives filter: a_contract_is_measured_on_the_phase_that_issued_it (25 passed, 1 failed); mandate filter: none (28 passed) | yes |
| C2 | 1 | "ChosenClubCard > says the points alone when the board asks for no place" (1 failed, 8 passed) | yes |

All mutations restored (`git checkout -- src-tauri src`); tree clean afterwards.
