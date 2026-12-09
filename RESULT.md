Cloud run board-pr8-final: DONE

## Setup
Worked. apt libs installed; Rust 1.95.0 (rust-toolchain.toml) installed by rustup; container Node was v22.23.5 (older than lts/*), so Node lts/* **v26.15.0** was installed to /opt/node26 and used for every frontend gate. Biome 2.5.5 (not 0.3.3).

## Step 1 — tree
`origin/feat/board-grace` = 29754f0f74db9b09fc112f71aca7a924f2e221dd (as expected), branch `pre`. `git merge --no-edit upstream/develop` did **not** say "Already up to date": it merged upstream/develop **49118f823d47405a252549edad127206364959d0** (the harness/revert tree-a base 397d6b3 is older). Merged HEAD = **628309020851f6fef56479abfb210d29d8626a0c**. Merged-in commits: PR #1582 (feat/live-player-status, #1575): 49118f823, a305f5615, 9126b9747, 9cafe9320, 34cfc3843, eb980b314, 35b5e78a1, 601711d93, 73c12a865, 010d1a24a, 14d0b5eec (13 files, live_player_status.rs, live_match command, generated types). Steps 2-4 ran on this merged tree. Step 5 ran on the exact 397d6b3 / 29754f0 trees as the job says.

## Gates (merged tree 628309020)
| gate | command | exit | counts |
|---|---|---|---|
| fmt | `cargo fmt --all -- --check` | 0 | clean |
| clippy | `cargo clippy --locked --workspace --all-targets -- -D warnings` | 0 | clean |
| clippy mcp | same `--features mcp` | 0 | clean |
| tests | `cargo test --workspace --no-fail-fast` | 0 | passed 6037, failed 0, ignored 77 (117 suites) |
| tests mcp | `cargo test --lib --features mcp --no-fail-fast` | 0 | passed 1104, failed 0, ignored 1 |
| wire_types | `cargo test --manifest-path src-tauri/Cargo.toml --test wire_types` (no var) | 0 | 9 passed, 0 failed |
| npm ci | | 0 | |
| format:check | `npm run format:check` | 0 | 1194 files |
| lint | `npm run lint` | 0 | 156 infos, no errors |
| knip | `npm run knip` | 0 | 2 config hints only |
| build | `npm run build` | 0 | |
| npm test | `npm test` | 0 | 506 files / 5484 tests passed |
| i18n | `npm exec --no -- vitest run src/i18n` | 0 | 14 files / 101 tests passed |

Failing tests: none.
`git status --short` after the frontend: tracked files unchanged; only untracked `test-mcp.txt`, `test-workspace.txt`.

Named filters (all non-zero, all passing):
- `firing`: 21 passed, incl. the_users_sacking_closes_his_board_stint, the_user_is_not_sacked_in_a_stints_first_ten_league_matches, the_user_is_sacked_once_ten_league_matches_are_judged, an_ai_manager_has_the_same_grace_as_the_user, a_spell_under_way_before_the_count_is_past_its_grace, a_pre_history_save_sacked_in_its_first_season_is_unemployed (+15 others).
- `board_state`: 16 passed (a_stint_opened_at_an_appointment_counts_from_nought, a_stint_its_spell_backdates_is_past_its_grace, a_manager_adopted_in_post_since_before_today_is_past_the_grace, the_judged_count_survives_the_rollover, + 12).
- `board_judgement`: 16 passed (incl. a_judged_league_match_counts_for_both_stints_even_when_it_moves_no_board).
- `turn_tests process_day_keeps_an_ai_manager_in_a_stints_first_ten_league_matches`: 1 passed.
- `db the_board_state_survives_a_save_and_a_fresh_load`: 1 passed.

## Revert checks (each anchor matched exactly once; tree restored after each)
| id | anchor count | failed tests | expected failed |
|---|---|---|---|
| G1 | 1 | firing: an_ai_manager_has_the_same_grace_as_the_user, the_user_is_not_sacked_in_a_stints_first_ten_league_matches; turn_tests: process_day_keeps_an_ai_manager_in_a_stints_first_ten_league_matches | yes (all 3) |
| G2 | 1 | the_user_is_sacked_once_ten_league_matches_are_judged, an_ai_manager_has_the_same_grace_as_the_user, **the_users_sacking_closes_his_board_stint (extra)** | yes (both expected + 1 extra) |
| G3 | 1 | a_spell_under_way_before_the_count_is_past_its_grace | yes |
| W1 | 1 | the_user_is_not_sacked_in_a_stints_first_ten_league_matches | yes |
| C1 | 1 | a_judged_league_match_counts_for_both_stints_even_when_it_moves_no_board | yes |
| C2 | 1 | same | yes |
| O1 | 1 | a_stint_opened_at_an_appointment_counts_from_nought, a_stint_its_spell_backdates_is_past_its_grace, **the_judged_count_survives_the_rollover (extra)** | yes (+1 extra) |
| O2 | 1 | a_manager_adopted_in_post_since_before_today_is_past_the_grace | yes |
| O3 | 1 | a_stint_its_spell_backdates_is_past_its_grace | yes |

No compile errors in any mutant.

## Step 5 — harness
Patch applied cleanly (`--3way`, no conflicts) to both trees; origin/measure/club-ovr = 7cbf785eda2adc3bb2848d6ac930f986d2af8e3a. Tree b judged-print edits: each of the 4 anchors matched 1; it compiled first time, no type fixes.

| run | exit | wall |
|---|---|---|
| a full | 0 | 5713 s (test 5474.66 s) |
| a world | 0 | 253 s |
| b full | 0 | 5266 s (test 5073.58 s) |
| b world | 0 | 240 s |

**BOARD_USER_SUMMARY, tree a and tree b are byte-identical** (b == a on every line):
```
decile 1 | runs 36 | sacked [1, 10, 10, 11, 11] | median 65 | on-course-yet-sacked 0 | vs-fit -6.5 | gap +5.08, met 30/137, change +0.8 / -2.0 / -0.3
decile 2 | runs 36 | sacked [0, 2, 4, 6, 6] | median 99 | on-course-yet-sacked 0 | vs-fit -6.5 | gap +4.37, met 48/163, change +3.6 / -2.2 / -1.5
decile 3 | runs 36 | sacked [2, 4, 4, 4, 4] | median 42 | on-course-yet-sacked 0 | vs-fit -5.9 | gap +4.26, met 53/163, change +3.7 / -2.3 / -1.7
decile 4 | runs 36 | sacked [0, 5, 6, 7, 9] | median 76 | on-course-yet-sacked 0 | vs-fit -8.1 | gap +4.95, met 33/153, change +2.8 / -1.8 / -2.0
decile 5 | runs 36 | sacked [1, 3, 4, 4, 4] | median 65 | on-course-yet-sacked 0 | vs-fit -5.3 | gap +4.82, met 42/165, change +4.8 / -1.7 / -3.6
decile 6 | runs 36 | sacked [1, 8, 10, 10, 13] | median 60 | on-course-yet-sacked 0 | vs-fit -8.1 | gap +5.18, met 28/141, change -0.4 / -3.1 / +0.4
decile 7 | runs 36 | sacked [3, 7, 8, 9, 13] | median 72 | on-course-yet-sacked 0 | vs-fit -5.9 | gap +4.73, met 35/143, change +2.2 / -3.8 / +0.0
decile 8 | runs 36 | sacked [0, 3, 5, 6, 9] | median 76 | on-course-yet-sacked 0 | vs-fit -5.4 | gap +4.18, met 41/157, change +3.7 / -2.3 / -1.0
decile 9 | runs 36 | sacked [0, 8, 12, 15, 16] | median 88 | on-course-yet-sacked 0 | vs-fit -6.3 | gap +4.99, met 25/133, change +0.1 / -3.5 / +0.6
decile 10 | runs 36 | sacked [0, 2, 4, 6, 9] | median 114 | on-course-yet-sacked 0 | vs-fit -6.1 | gap +3.96, met 36/160, change +2.9 / -3.4 / +0.3
```
(each line prefixed `BOARD_USER_SUMMARY `.)

**BOARD_SACKED_MIDSEASON** (a == b): `seasons 80 | in or above the target place when sacked 3 | mean league matches played 19.3 | mean position minus target +7.51 | mean vs-fit to date -10.3 | mean change from matches -13.5, other days -8.7`

**BOARD_AI_SUMMARY** (a-full, a-world, b-full, b-world all identical; header `scope Everything`), `decile | club-seasons | sackings, other vacancies | per club-season | satisfaction mean, share<=25 | vs-fit`:
```
1 | 360 | 25, 0 | 0.069 | 51.9, 11.2% | +0.9
2 | 360 | 27, 0 | 0.075 | 52.2, 12.9% | +1.1
3 | 360 | 41, 0 | 0.114 | 52.4, 12.4% | -0.2
4 | 360 | 48, 0 | 0.133 | 50.9, 13.5% | -0.8
5 | 360 | 35, 0 | 0.097 | 53.2, 9.6% | +0.8
6 | 360 | 52, 0 | 0.144 | 49.0, 16.7% | -1.1
7 | 360 | 54, 0 | 0.150 | 49.6, 15.0% | -0.1
8 | 360 | 33, 0 | 0.092 | 48.3, 15.4% | -0.1
9 | 360 | 47, 0 | 0.131 | 51.0, 12.8% | -0.1
10 | 360 | 43, 0 | 0.119 | 47.9, 11.9% | -0.5
```
Note: both scope runs print `scope Everything`; the AI departure sets (ignoring the judged suffix) are identical across all four runs (same md5).

**Tree b, five BOARD_USER lines with a sacking at the fewest league matches** (94 sacked user runs; 1 at 30, then 8 tied at 38, then 1 at 39, 2 at 42; the four 38s below are the first four in file order, ties not broken otherwise):
```
BOARD_USER seed 32 England Second Division decile 3 rank 6/20 049c7840-bba3-4425-baf3-f22462240858 | SACKED season 1 day 235 on 2034-02-21 after 30 league matches at satisfaction 10
BOARD_USER seed 22 England First Division decile 7 rank 14/20 367cc16c-66b8-4ae5-8a5d-2b899c3adcca | SACKED season 1 at the rollover on 2034-04-18 after 38 league matches at satisfaction 9
BOARD_USER seed 24 Portugal League decile 7 rank 14/20 e841af08-7a22-4da1-9f69-61922eff8104 | SACKED season 1 at the rollover on 2034-04-18 after 38 league matches at satisfaction 8
BOARD_USER seed 25 Portugal League decile 7 rank 14/20 a29ca1a8-67ca-465a-a55e-79640c20ef02 | SACKED season 1 at the rollover on 2034-04-18 after 38 league matches at satisfaction 8
BOARD_USER seed 26 England First Division decile 3 rank 6/20 469e0c36-8a20-440d-b2fd-d5d5183c060d | SACKED season 1 at the rollover on 2034-04-18 after 38 league matches at satisfaction 7
```

**AI departures, sacked count / judged buckets**
| run | sacked | Some(Some(n)) n<10 | n 10..14 | n>=15 | Some(None) | None |
|---|---|---|---|---|---|---|
| tree a full (no judged field) | 405 | n/a | n/a | n/a | n/a | n/a |
| tree a world | 405 | n/a | n/a | n/a | n/a | n/a |
| tree b full | 405 | 0 | 0 | 405 | 0 | 0 |
| tree b world | 405 | 0 | 0 | 405 | 0 | 0 |

(Other vacancies: 0 in tree b full.) Observation: the grace changed no number in either harness world.

## Delivery
Result branch `cloud-run/board-pr8-final` from ae5e94e: commit 1 adds test-workspace.txt, test-mcp.txt, after-{a,b}-{full,world}.txt; commit 2 adds this file.
