Cloud run board-9c-r1-15dec: DONE

Setup worked: apt libs installed, Rust 1.95.0 (rust-toolchain.toml) installed, no Node needed. Workspace was a clone of the fork (start commit ae5e94e7c56fd180c0873c07b9d51d42fc54c577).

## 1. Tree
origin/feat/board-season-review = a0528439417ac53fa20f47791a56c30f95a60e2f
`git diff --stat db9c8cefe HEAD`: mandate.rs 9 +-; firing.rs 139 +; season-harness/tests/measure_season_review.rs 110 +-; 3 files changed, 251 insertions(+), 7 deletions(-)
`git log --oneline db9c8cefe..HEAD`:
a05284394 fix(harness): read whether the mandate was met after the sacking day's results
288126c07 test(harness): a sacking on the day the mandate is met counts as after meeting it
5d43b0bf7 fix(board): the guard reads only an edition in play
d1507832b test(board): a split season's next phase does not protect a manager before it begins

## 2. Red evidence
a. d1507832b, `cargo test -p ofm_core --lib a_split_seasons_next_phase`: exit 101, 0 passed 2 failed.
- firing::tests::a_split_seasons_next_phase_does_not_protect_a_manager_in_the_gap_before_it: panicked at crates/ofm_core/src/firing.rs:763:9: assertion failed: fired
- firing::tests::a_split_seasons_next_phase_does_not_protect_a_manager_on_the_first_phases_last_day: panicked at crates/ofm_core/src/firing.rs:750:9: assertion failed: fired
b. 288126c07, `cargo test -p season-harness --test measure_season_review a_sacking_on_the_day`: exit 101, 0 passed 1 failed.
- a_sacking_on_the_day_the_last_match_meets_the_mandate_counts_as_after_meeting_it: panicked at crates/season-harness/tests/measure_season_review.rs:464:5: assertion `left == right` failed; left: None; right: Some(true)
(Line 464 at that commit is the standing.met assertion; no compile error.)

## 3. Gates on a0528439 (from src-tauri/)
| Gate | Exit | Result |
|---|---|---|
| cargo fmt --all -- --check | 0 | clean |
| clippy --locked --workspace --all-targets -D warnings | 0 | clean |
| same, --features mcp | 0 | clean |
| cargo test --workspace --no-fail-fast | 0 | 119 result lines; 6168 passed, 0 failed, 79 ignored |
| cargo test --lib --features mcp --no-fail-fast | 0 | 1124 passed, 0 failed, 1 ignored |
| ofm_core --lib firing | 0 | 25 passed (incl. both a_split_seasons_next_phase tests) |
| ofm_core --lib board_judgement | 0 | 33 passed (course 3, drift 3, matches 13, review 14) |
| season-harness --test measure_season_review | 0 | 1 passed, 1 ignored (measure_season_review); passed: a_sacking_on_the_day_the_last_match_meets_the_mandate_counts_as_after_meeting_it |
No failures. (The first workspace test attempt was killed by the 30-minute background limit during compilation and re-run; the figures above are from the re-run.)

## 4. Revert checks (clean tree before/after)
- R1 (mandate.rs, anchor count 1): `cargo test -p ofm_core --lib firing` exit 101, 23 passed 2 failed: exactly the two a_split_seasons_next_phase tests (firing.rs:763 and :750). As expected.
- R2 (measure_season_review.rs, anchor count 1): exit 101, 0 passed 1 failed: a_sacking_on_the_day_the_last_match_meets_the_mandate_counts_as_after_meeting_it (panicked at measure_season_review.rs:472:5). As expected.

## 5. Measurement (release, REVIEW_SEEDS=21-24, tree restored after BEFORE)
BEFORE mutations: turn/mod.rs anchor count 1, board_objectives.rs count 1, firing.rs count 1.
| | AFTER | BEFORE |
|---|---|---|
| exit | 0 | 0 |
| REVIEW lines | 1200 | 0 |
| SACKING lines | 31 | 24 |
| DEPARTURE lines | 31 | 26 |
| SACKING met true | 0 | 0 |
| SACKING on_pace true | 9 | 6 |
| SACKING on_course true | 0 | 0 |
No SACKING line has `met true` or `on_course true` in either run.

### AFTER REVIEW_SUMMARY
```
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

### AFTER SACKING
```
SACKING seed 21 run_season 1 club 3c6a59d0-08a0-4936-97f2-189470839fe5 on 2034-04-17 decile 9 met false on_pace false on_course false
SACKING seed 21 run_season 1 club 3fa1c7ec-d282-4968-a9c4-d61f2b0a0eb3 on 2034-04-17 decile 7 met false on_pace false on_course false
SACKING seed 21 run_season 2 club e20f3cbd-5ff6-493a-8101-47ad1b6ccf12 on 2035-04-17 decile 6 met false on_pace false on_course false
SACKING seed 21 run_season 3 club 5fa0fbe1-d274-43d6-948f-460a7b8a4472 on 2036-04-16 decile 8 met false on_pace false on_course false
SACKING seed 22 run_season 1 club d23855ee-93d6-485d-86df-29c5c2ca73a6 on 2034-04-17 decile 1 met false on_pace false on_course false
SACKING seed 22 run_season 2 club 42c84d0b-d42f-474d-a0f6-12ffe9b0a77a on 2035-02-06 decile 2 met - on_pace true on_course false
SACKING seed 22 run_season 2 club 39ade40c-db1c-4460-be69-287e92898cd8 on 2035-04-10 decile 5 met - on_pace true on_course false
SACKING seed 22 run_season 2 club 16c4a645-4172-4bd3-b96d-f7a547c975a2 on 2035-04-17 decile 2 met false on_pace false on_course false
SACKING seed 22 run_season 3 club 1fbce6b5-b2e2-4ba3-9cc4-0a6a495a2e9a on 2035-09-26 decile 8 met - on_pace true on_course false
SACKING seed 22 run_season 3 club aca6505d-07d6-4d33-9d64-1ffb899d8b48 on 2036-01-02 decile 9 met - on_pace false on_course false
SACKING seed 22 run_season 3 club 367cc16c-66b8-4ae5-8a5d-2b899c3adcca on 2036-01-30 decile 1 met - on_pace false on_course false
SACKING seed 22 run_season 3 club 4c72411b-ee9e-4994-8845-ae799205afcc on 2036-02-20 decile 2 met - on_pace false on_course false
SACKING seed 23 run_season 1 club eda06068-e8ce-44e9-9c22-ffe9b2777a0b on 2034-04-17 decile 5 met false on_pace false on_course false
SACKING seed 23 run_season 2 club f4954aaa-8992-46b4-9b5d-94167e85fa3e on 2034-10-29 decile 9 met - on_pace true on_course false
SACKING seed 23 run_season 2 club 07514376-7c2b-4fe5-9393-fc37f2dce5ba on 2035-02-20 decile 7 met false on_pace true on_course false
SACKING seed 23 run_season 2 club 372ed4ed-3e30-4e2c-ba7f-48978743e6d1 on 2035-04-17 decile 3 met false on_pace false on_course false
SACKING seed 23 run_season 3 club 08adf168-80c3-40ab-afae-f1b9320dfd57 on 2035-12-12 decile 5 met - on_pace false on_course false
SACKING seed 23 run_season 3 club 7090c4ff-8d71-4dd0-bc78-9c639bfe634c on 2036-02-27 decile 10 met - on_pace true on_course false
SACKING seed 23 run_season 3 club e9c9c91c-8a1e-41ae-8197-c06d48ecaf7e on 2036-03-05 decile 4 met - on_pace true on_course false
SACKING seed 23 run_season 3 club e57efe64-88a8-4e75-bdf9-0490adf56d44 on 2036-04-16 decile 5 met false on_pace false on_course false
SACKING seed 23 run_season 3 club 61bf4d28-d2e8-4557-abee-1874b23fd59d on 2036-04-16 decile 7 met false on_pace false on_course false
SACKING seed 24 run_season 1 club 62991370-e2e7-4f1c-b7c6-3b41d5806f2f on 2034-03-17 decile 3 met false on_pace false on_course false
SACKING seed 24 run_season 1 club b713f4ad-e2fe-46c5-bec7-a15ff69fca8e on 2034-04-17 decile 4 met false on_pace false on_course false
SACKING seed 24 run_season 1 club d4bf0613-95c6-44c8-8dab-f0b5e0170904 on 2034-04-17 decile 10 met false on_pace false on_course false
SACKING seed 24 run_season 1 club d1e12e03-d952-4ce1-94c5-553e83624ba0 on 2034-04-17 decile 6 met false on_pace false on_course false
SACKING seed 24 run_season 2 club 88c8834b-3c44-4ed2-828c-6cab51aec1b6 on 2035-01-09 decile 6 met - on_pace true on_course false
SACKING seed 24 run_season 2 club c95293a9-f37d-4280-a0be-2bf746c56b2a on 2035-02-13 decile 8 met - on_pace false on_course false
SACKING seed 24 run_season 2 club cfd379e9-6d7d-4cd2-b25a-02df9c203c42 on 2035-03-13 decile 4 met - on_pace false on_course false
SACKING seed 24 run_season 2 club 55e15cf5-d652-4d14-84fe-7f829b14184c on 2035-04-17 decile 6 met false on_pace false on_course false
SACKING seed 24 run_season 3 club af35baed-c1a6-45f6-b03e-4c505a251db4 on 2036-02-13 decile 10 met - on_pace true on_course false
SACKING seed 24 run_season 3 club 7cfdd414-13c5-4185-a7ae-5d084a751e85 on 2036-04-16 decile 9 met false on_pace false on_course false
```

### BEFORE REVIEW_SUMMARY
```
REVIEW_SUMMARY decile - reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 2 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
REVIEW_SUMMARY decile 2 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 3 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
REVIEW_SUMMARY decile 3 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 1 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
REVIEW_SUMMARY decile 4 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 3 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
REVIEW_SUMMARY decile 5 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 2 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
REVIEW_SUMMARY decile 6 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 3 sacked_after_meeting 0 sacked_on_pace 1 sacked_on_course 0
REVIEW_SUMMARY decile 7 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 1 sacked_after_meeting 0 sacked_on_pace 0 sacked_on_course 0
REVIEW_SUMMARY decile 8 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 5 sacked_after_meeting 0 sacked_on_pace 2 sacked_on_course 0
REVIEW_SUMMARY decile 9 reviews 0 met 0 near_miss 0 missed 0 mean_change 0.00 sackings 4 sacked_after_meeting 0 sacked_on_pace 3 sacked_on_course 0
```

### BEFORE SACKING
```
SACKING seed 21 run_season 3 club 07c6a14b-9549-4c0a-b48e-a9163984edf8 on 2035-05-14 decile - met - on_pace - on_course false
SACKING seed 21 run_season 3 club 5fa0fbe1-d274-43d6-948f-460a7b8a4472 on 2035-10-01 decile 8 met - on_pace false on_course false
SACKING seed 21 run_season 3 club 55ff1cb9-789c-4d03-8f97-e9be64530c6b on 2035-12-26 decile 4 met - on_pace false on_course false
SACKING seed 21 run_season 3 club f568e4f8-4ac8-48f0-9256-f8f839bdf703 on 2036-04-09 decile 5 met - on_pace false on_course false
SACKING seed 22 run_season 2 club 16c4a645-4172-4bd3-b96d-f7a547c975a2 on 2035-03-13 decile 2 met - on_pace false on_course false
SACKING seed 22 run_season 2 club 42c84d0b-d42f-474d-a0f6-12ffe9b0a77a on 2035-03-27 decile 2 met - on_pace false on_course false
SACKING seed 22 run_season 3 club 39ade40c-db1c-4460-be69-287e92898cd8 on 2035-05-21 decile - met - on_pace - on_course false
SACKING seed 22 run_season 3 club 300bd428-ae67-4b94-8aa0-b55110842853 on 2035-08-08 decile 8 met - on_pace true on_course false
SACKING seed 22 run_season 3 club 1fbce6b5-b2e2-4ba3-9cc4-0a6a495a2e9a on 2035-08-15 decile 8 met - on_pace true on_course false
SACKING seed 22 run_season 3 club aca6505d-07d6-4d33-9d64-1ffb899d8b48 on 2035-10-06 decile 9 met - on_pace true on_course false
SACKING seed 22 run_season 3 club 367cc16c-66b8-4ae5-8a5d-2b899c3adcca on 2036-03-12 decile 2 met - on_pace false on_course false
SACKING seed 23 run_season 2 club 72d7d58c-86b5-4d61-ac65-1c287f4147bb on 2035-01-02 decile 3 met - on_pace false on_course false
SACKING seed 23 run_season 3 club 23452458-21f2-444a-807a-31443fdf87d3 on 2035-10-25 decile 6 met - on_pace false on_course false
SACKING seed 23 run_season 3 club 5daa07a1-215f-47af-a64d-b4310c4b5fcc on 2035-10-31 decile 9 met - on_pace true on_course false
SACKING seed 23 run_season 3 club f4954aaa-8992-46b4-9b5d-94167e85fa3e on 2036-01-09 decile 9 met - on_pace false on_course false
SACKING seed 23 run_season 3 club e9c9c91c-8a1e-41ae-8197-c06d48ecaf7e on 2036-02-06 decile 4 met - on_pace false on_course false
SACKING seed 23 run_season 3 club 61bf4d28-d2e8-4557-abee-1874b23fd59d on 2036-02-06 decile 7 met - on_pace false on_course false
SACKING seed 24 run_season 2 club 55e15cf5-d652-4d14-84fe-7f829b14184c on 2034-10-02 decile 6 met - on_pace false on_course false
SACKING seed 24 run_season 2 club e3ae573d-eea8-458c-ada7-f918a798e6f4 on 2034-10-03 decile 9 met - on_pace true on_course false
SACKING seed 24 run_season 2 club c95293a9-f37d-4280-a0be-2bf746c56b2a on 2035-02-13 decile 8 met - on_pace false on_course false
SACKING seed 24 run_season 2 club 88c8834b-3c44-4ed2-828c-6cab51aec1b6 on 2035-03-06 decile 6 met - on_pace true on_course false
SACKING seed 24 run_season 2 club cfd379e9-6d7d-4cd2-b25a-02df9c203c42 on 2035-04-03 decile 4 met - on_pace false on_course false
SACKING seed 24 run_season 3 club 7cfdd414-13c5-4185-a7ae-5d084a751e85 on 2035-12-12 decile 8 met - on_pace false on_course false
SACKING seed 24 run_season 3 club 6281997d-117d-42e9-917d-92e2774aa57c on 2036-02-20 decile 5 met - on_pace false on_course false
```
