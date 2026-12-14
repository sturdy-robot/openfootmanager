Cloud run board-9c-final3-14dec: DONE

**Setup:** worked. apt libs installed (exit 0); toolchain 1.95.0 (rust-toolchain.toml, clippy+rustfmt) active. No Node used.

**Tree:** origin/feat/board-season-review = `a14f0b8cb7782e65d2114f8aa1eae139d16c3640` (matches expected; develop not merged).
`git diff --stat 0bca691026601019282fe27f70fec5369c09ef3f HEAD`:
```
 .../crates/ofm_core/src/board_judgement/course.rs   | 13 ++++---------
 src-tauri/crates/ofm_core/src/firing.rs             | 21 +++++++++++++++------
 .../season-harness/tests/measure_season_review.rs   | 14 ++++++--------
 3 files changed, 25 insertions(+), 23 deletions(-)
```

| Gate | Command (from src-tauri/) | Exit | Counts |
|---|---|---|---|
| fmt | `cargo fmt --all -- --check` | 0 | clean |
| clippy | `cargo clippy --locked --workspace --all-targets -- -D warnings` | 0 | no errors |
| clippy mcp | `... --features mcp -- -D warnings` | 0 | no errors |
| test workspace | `cargo test --workspace --no-fail-fast` (test-workspace.txt) | 0 | 6165 passed, 0 failed, 79 ignored (119 result lines; 491 s incl. build) |
| test mcp | `cargo test --lib --features mcp --no-fail-fast` (test-mcp.txt) | 0 | 1124 passed, 0 failed, 1 ignored |

**Failures:** none. (A first workspace-test attempt was killed by my own tooling's background limit while still compiling; rerun from scratch is the one reported.)

**Named filters** (`cargo test -p ofm_core --lib <filter>`):
- `firing`: exit 0, 23 passed, 0 failed (incl. a_manager_on_course_for_the_mandate_is_not_sacked ok, a_manager_off_course_for_the_mandate_is_sacked ok, the_user_is_not_sacked_in_a_stints_first_ten_league_matches ok, the_user_is_sacked_once_ten_league_matches_are_judged ok, the other 19 ok).
- `board_judgement`: exit 0, 33 passed, 0 failed (course 3, drift 3, matches 13, review 14; all ok).

**Revert check G1** (firing.rs, anchor count 1): `cargo test -p ofm_core --lib firing` exit 101, 22 passed, 1 failed:
`firing::tests::a_manager_on_course_for_the_mandate_is_not_sacked` — panicked at crates/ofm_core/src/firing.rs:598:9: `assertion failed: !check_manager_firing(&mut game)`. As expected. Tree restored.

**Measurement** (`REVIEW_SEEDS=21-24`, release, `--ignored`; each test result ok, 1 passed):
| | exit | wall | REVIEW | SACKING | met true | on_pace true | on_course true |
|---|---|---|---|---|---|---|---|
| AFTER | 0 | 269 s (test itself 92.15 s) | 1200 | 35 | 0 | 9 | 4 |
| BEFORE (3 replacements, each anchor count 1) | 0 | 253 s (test 90.73 s) | 0 | 28 | 0 | 6 | 6 |

SACKING lines carry `met -` (never `met true`) in both runs.

AFTER REVIEW_SUMMARY:
```
REVIEW_SUMMARY decile - reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 4 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 4
REVIEW_SUMMARY decile 1 reviews 120 met 80 near_miss 0 missed 40 mean_change 6.95 sackings 2 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
REVIEW_SUMMARY decile 2 reviews 120 met 92 near_miss 2 missed 26 mean_change 8.68 sackings 3 sacked_after_meeting 0 sacked_on_pace 1 sacked_on_course 0
REVIEW_SUMMARY decile 3 reviews 120 met 89 near_miss 1 missed 30 mean_change 8.77 sackings 2 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
REVIEW_SUMMARY decile 4 reviews 120 met 86 near_miss 2 missed 32 mean_change 7.90 sackings 3 sacked_after_meeting 0 sacked_on_pace 1 sacked_on_course 0
REVIEW_SUMMARY decile 5 reviews 120 met 88 near_miss 5 missed 27 mean_change 8.51 sackings 4 sacked_after_meeting 0 sacked_on_pace 1 sacked_on_course 0
REVIEW_SUMMARY decile 6 reviews 120 met 83 near_miss 7 missed 30 mean_change 7.61 sackings 4 sacked_after_meeting 0 sacked_on_pace 1 sacked_on_course 0
REVIEW_SUMMARY decile 7 reviews 120 met 89 near_miss 2 missed 29 mean_change 8.53 sackings 3 sacked_after_meeting 0 sacked_on_pace 1 sacked_on_course 0
REVIEW_SUMMARY decile 8 reviews 120 met 91 near_miss 5 missed 24 mean_change 8.49 sackings 3 sacked_after_meeting 0 sacked_on_pace 1 sacked_on_course 0
REVIEW_SUMMARY decile 9 reviews 120 met 96 near_miss 5 missed 19 mean_change 9.77 sackings 4 sacked_after_meeting 0 sacked_on_pace 1 sacked_on_course 0
REVIEW_SUMMARY decile 10 reviews 120 met 100 near_miss 2 missed 18 mean_change 10.46 sackings 3 sacked_after_meeting 0 sacked_on_pace 2 sacked_on_course 0
```
BEFORE REVIEW_SUMMARY:
```
REVIEW_SUMMARY decile - reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 6 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 6
REVIEW_SUMMARY decile 2 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 3 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
REVIEW_SUMMARY decile 3 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 1 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
REVIEW_SUMMARY decile 4 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 3 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
REVIEW_SUMMARY decile 5 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 2 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
REVIEW_SUMMARY decile 6 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 3 sacked_after_meeting 0 sacked_on_pace 1 sacked_on_course 0
REVIEW_SUMMARY decile 7 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 1 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
REVIEW_SUMMARY decile 8 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 5 sacked_after_meeting 0 sacked_on_pace 2 sacked_on_course 0
REVIEW_SUMMARY decile 9 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 4 sacked_after_meeting 0 sacked_on_pace 3 sacked_on_course 0
```
AFTER SACKING lines with `on_course true` (4):
```
SACKING seed 21 run_season 1 club 190c6618-f685-482b-945f-e00ad30926d9 on 2033-07-01 decile - met - on_pace - on_course true
SACKING seed 22 run_season 1 club b757b7d2-0f23-49fd-a783-6e351c9262f2 on 2033-07-01 decile - met - on_pace - on_course true
SACKING seed 23 run_season 1 club 02c0fff1-e674-4b05-a1bc-42396abb80fc on 2033-07-01 decile - met - on_pace - on_course true
SACKING seed 24 run_season 1 club 7276edd9-6375-4d5e-8549-86eddb4b94da on 2033-07-01 decile - met - on_pace - on_course true
```
Files: review-after.txt, review-before.txt, test-workspace.txt, test-mcp.txt at repo root. Tree restored to a14f0b8 after each mutation (`git checkout -- src-tauri`).
