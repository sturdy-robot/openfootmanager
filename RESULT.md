Cloud run board-pr8-pre1: DONE

Setup worked: apt libs installed; Rust 1.95.0 (rust-toolchain.toml; clippy, rustfmt); Node v26.15.0 (nodejs.org's current lts/*; container default was v22.23.5), npm 11.21.3; `npm ci` exit 0; Biome 2.5.5 (not 0.3.3).
Tree: origin/feat/board-grace = 9d5b895be4918333afbcb213dea932ddd56786b4 on branch `pre`. `git merge --no-edit upstream/develop` said "Already up to date." HEAD = 9d5b895be4918333afbcb213dea932ddd56786b4; upstream/develop = 1feb220594777c9976a1700d2450bc4e6adcb55d.

## Gates
| gate | command | exit | counts |
|---|---|---|---|
| fmt | cargo fmt --all -- --check | 0 | |
| clippy | cargo clippy --locked --workspace --all-targets -- -D warnings | 0 | |
| clippy mcp | same, --features mcp | 0 | |
| test workspace | cargo test --workspace --no-fail-fast | 101 | 6019 passed / 1 failed / 77 ignored |
| test mcp | cargo test --lib --features mcp --no-fail-fast | 0 | 1098 passed / 0 failed / 1 ignored |
| wire_types | cargo test --manifest-path src-tauri/Cargo.toml --test wire_types | 0 | |
| format:check, lint, knip, build | npm run … | 0, 0, 0, 0 | |
| npm test | npm test | 0 | 503 files, 5461 tests passed |
| i18n | npm exec --no -- vitest run src/i18n | 0 | 14 files, 101 tests passed |

`git status --short` after the frontend: no tracked change (only untracked test-workspace.txt, test-mcp.txt).

## Failure (the only one)
`firing::tests::the_users_sacking_closes_his_board_stint` in src-tauri/crates/ofm_core/src/firing.rs (test at :678):
```
thread 'firing::tests::the_users_sacking_closes_his_board_stint' panicked at crates/ofm_core/src/firing.rs:691:9:
assertion `left == right` failed
  left: None
 right: Some("2026-10-15")
```
Not in the mcp run (that run is `--lib` of the app crate only).

## Named filters
- `-p ofm_core --lib firing`: 20 passed, 1 failed (the test above)
- `-p ofm_core --lib board_state`: 16 passed, 0 failed
- `-p ofm_core --lib board_judgement`: 16 passed, 0 failed
- `-p ofm_core --test turn_tests process_day_keeps_an_ai_manager_in_his_first_ten_league_matches`: 1 passed
- `-p db the_board_state_survives_a_save_and_a_fresh_load`: 1 passed

## Revert checks (each anchor matched once; all compiled)
| id | anchors | failed tests | expected failed |
|---|---|---|---|
| G1 | 1 | firing: an_ai_manager_has_the_same_grace_as_the_user, the_user_is_not_sacked_in_his_first_ten_league_matches; turn_tests: process_day_keeps_an_ai_manager_in_his_first_ten_league_matches | yes (all 3) |
| G2 | 1 | an_ai_manager_has_the_same_grace_as_the_user, the_user_is_sacked_once_ten_league_matches_are_judged, the_users_sacking_closes_his_board_stint | yes (+ the baseline-red test) |
| G3 | 1 | a_spell_under_way_before_the_count_is_past_its_grace, the_users_sacking_closes_his_board_stint | yes (+ baseline-red) |
| W1 | 1 | the_user_is_not_sacked_in_his_first_ten_league_matches, the_users_sacking_closes_his_board_stint | yes (+ baseline-red) |
| C1 | 1 | board_judgement::matches::tests::a_judged_league_match_counts_for_both_stints_even_when_it_moves_no_board | yes |
| C2 | 1 | same test | yes |
| O1 | 1 | a_stint_its_spell_backdates_is_past_its_grace, a_stint_opened_at_an_appointment_counts_from_nought, the_judged_count_survives_the_rollover | yes (+ the_judged_count_survives_the_rollover) |
| O2 | 1 | a_manager_adopted_in_post_since_before_today_is_past_his_grace | yes |
| O3 | 1 | a_stint_its_spell_backdates_is_past_its_grace | yes |

Note: the_users_sacking_closes_his_board_stint is red on the unmutated tree, so it shows up in every `firing` run except G1, where grace is off and it goes green. src-tauri was restored with `git checkout -- src-tauri` after each check. Raw output: test-workspace.txt, test-mcp.txt.
