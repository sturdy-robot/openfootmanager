Cloud run board-9c-final-14dec: PARTIAL

Branch fails to compile `season-harness` test `measure_season_review` (E0106), so clippy x2, `cargo test --workspace` and the measurement as specified all fail. Everything else is green.

## Tree
- pre = origin/feat/board-season-review = 800340848d2f2c2486e8e7680490b06aac069958 (as expected); upstream/develop = 999c6a6439fdc9cb8185c7eec3c702f96e581300; container started on ae5e94e7c56fd180c0873c07b9d51d42fc54c577. develop not merged.
- Step 2 regeneration: none (no change under src/store/generated, so no regeneration commit).
- Result branch is based on `pre` (not the start commit) so the data commits sit on the reviewed code.
- Setup worked: apt libs, Rust 1.95.0 (+clippy, rustfmt), Node v22.23.5 (already lts/*), biome 2.5.5.

## Gates
| gate | command | exit | counts |
|---|---|---|---|
| wire types regen | OFM_UPDATE_TS_TYPES=1 ... --test wire_types | 0 | 9 passed |
| wire types | ... --test wire_types | 0 | 9 passed |
| fmt | cargo fmt --all -- --check | 0 | |
| clippy | --locked --workspace --all-targets -D warnings | 101 | compile error below |
| clippy mcp | same + --features mcp | 101 | same error |
| workspace tests | cargo test --workspace --no-fail-fast | 101 | none ran (same error) |
| workspace excl. season-harness (supplement) | --workspace --exclude season-harness | 0 | 6008 passed, 0 failed, 38 ignored |
| mcp lib tests | cargo test --lib --features mcp | 0 | 1124 passed, 0 failed, 1 ignored |
| npm ci / format:check / lint / knip / build | | 0 each | |
| npm test | | 0 | 520 files, 5633 tests passed |
| vitest src/i18n | | 0 | 14 files, 101 passed |
| vitest home, manager, pageHarness | | 0 | 29 files, 225 passed |

`git status --short` after frontend: no tracked changes (only untracked output files).

## Failure in full
```
error[E0106]: missing lifetime specifier
   --> crates/season-harness/tests/measure_season_review.rs:128:61
128 | fn place_in(league: &League, club_id: &str) -> Option<(u32, &StandingEntry)> {
    |                     -------           ----                  ^ expected named lifetime parameter
error: could not compile `season-harness` (test "measure_season_review") due to 1 previous error
```
No failing tests anywhere else.

## Named filters (all exit 0, none empty)
- board_judgement: 33 passed. firing: 23 passed. turn::tests: 8 passed. board_objectives: 29 passed. the_manager_standing_adapter: 2 passed (counts_the_demands_as_the_board_does, answers_a_key_for_no_session_and_reads_the_board). a_reversed_seed_range_is_refused: 1 passed.
- Full per-test lists: run output in test-workspace*.txt; filter logs not committed.

## Revert checks (unmutated tree: all expected tests pass)
| id | anchor count | failed tests | expected failed |
|---|---|---|---|
| S1 | 1 | a_mandate_carries_its_matches_over_a_double_round_robin, a_contract_is_reviewed_on_the_stints_own_matches | yes |
| G1 | 1 | a_manager_on_course_for_the_mandate_is_not_sacked | yes |
| G2 | 1 | course: a_stint_is_on_course_down_to_its_expected_points_less_the_tolerance_pro_rata, a_hard_opening_run_is_measured_on_its_expected_points; firing: a_manager_on_course_for_the_mandate_is_not_sacked | yes |

## Measurement (REVIEW_SEEDS=21-24, release)
The job's AFTER command exits 101 (compile error above). Supplementary runs used a TEMPORARY test-file patch: `place_in<'a>(league: &'a League, club_id: &str) -> Option<(u32, &'a StandingEntry)>`; reverted afterwards, not committed. BEFORE anchors: turn/mod.rs 1, board_objectives.rs 1, firing.rs 1.

| | exit | wall | REVIEW lines | SACKING lines | SACKING met true | SACKING on_course true |
|---|---|---|---|---|---|---|
| AFTER (patched) | 0 | 136s | 1200 | 35 | 0 | 9 |
| BEFORE (patched + 3 replacements) | 0 | 262s | 0 | 28 | 0 | 6 |

AFTER REVIEW_SUMMARY:
```
REVIEW_SUMMARY decile - reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 4 sacked_after_meeting 0 sacked_on_course 0
REVIEW_SUMMARY decile 1 reviews 120 met 80 near_miss 0 missed 40 mean_change 6.95 sackings 2 sacked_after_meeting 0 sacked_on_course 0
REVIEW_SUMMARY decile 2 reviews 120 met 92 near_miss 2 missed 26 mean_change 8.68 sackings 3 sacked_after_meeting 0 sacked_on_course 1
REVIEW_SUMMARY decile 3 reviews 120 met 89 near_miss 1 missed 30 mean_change 8.77 sackings 2 sacked_after_meeting 0 sacked_on_course 0
REVIEW_SUMMARY decile 4 reviews 120 met 86 near_miss 2 missed 32 mean_change 7.90 sackings 3 sacked_after_meeting 0 sacked_on_course 1
REVIEW_SUMMARY decile 5 reviews 120 met 88 near_miss 5 missed 27 mean_change 8.51 sackings 4 sacked_after_meeting 0 sacked_on_course 1
REVIEW_SUMMARY decile 6 reviews 120 met 83 near_miss 7 missed 30 mean_change 7.61 sackings 4 sacked_after_meeting 0 sacked_on_course 1
REVIEW_SUMMARY decile 7 reviews 120 met 89 near_miss 2 missed 29 mean_change 8.53 sackings 3 sacked_after_meeting 0 sacked_on_course 1
REVIEW_SUMMARY decile 8 reviews 120 met 91 near_miss 5 missed 24 mean_change 8.49 sackings 3 sacked_after_meeting 0 sacked_on_course 1
REVIEW_SUMMARY decile 9 reviews 120 met 96 near_miss 5 missed 19 mean_change 9.77 sackings 4 sacked_after_meeting 0 sacked_on_course 1
REVIEW_SUMMARY decile 10 reviews 120 met 100 near_miss 2 missed 18 mean_change 10.46 sackings 3 sacked_after_meeting 0 sacked_on_course 2
```
BEFORE REVIEW_SUMMARY:
```
REVIEW_SUMMARY decile - reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 6 sacked_after_meeting 0 sacked_on_course 0
REVIEW_SUMMARY decile 2 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 3 sacked_after_meeting 0 sacked_on_course 0
REVIEW_SUMMARY decile 3 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 1 sacked_after_meeting 0 sacked_on_course 0
REVIEW_SUMMARY decile 4 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 3 sacked_after_meeting 0 sacked_on_course 0
REVIEW_SUMMARY decile 5 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 2 sacked_after_meeting 0 sacked_on_course 0
REVIEW_SUMMARY decile 6 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 3 sacked_after_meeting 0 sacked_on_course 1
REVIEW_SUMMARY decile 7 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 1 sacked_after_meeting 0 sacked_on_course 0
REVIEW_SUMMARY decile 8 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 5 sacked_after_meeting 0 sacked_on_course 2
REVIEW_SUMMARY decile 9 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 4 sacked_after_meeting 0 sacked_on_course 3
```
