Cloud run board-9c-measure4-14dec: DONE

Setup worked: apt libs installed; Rust 1.95.0 (rust-toolchain.toml) installed. No Node used.
Note: this branch is cut from the starting commit ae5e94e7c56fd180c0873c07b9d51d42fc54c577 plus this file only; measured tree was detached at origin/feat/board-season-review.

## Tree
- HEAD: 4fe2f9bb18ced9e3f437efebc903a0b36488baef (matches expected)
- `git diff --stat a14f0b8c… HEAD`: `.../season-harness/tests/measure_season_review.rs | 46 +++++++++++++++-------` — 1 file changed, 32 insertions(+), 14 deletions(-)

## Gates
| Step | Exit |
|---|---|
| `cargo fmt --all -- --check` | 0 |
| `cargo clippy --locked -p season-harness --all-targets -- -D warnings` | 0 (only ts-rs "failed to parse serde attribute" warnings) |
| AFTER measure test (REVIEW_SEEDS=21-24, release) | 0, 1 passed, 104.74s |
| BEFORE measure test (3 replacements, each anchor count 1) | 0, 1 passed, 103.21s |
Mutation restored with `git checkout -- src-tauri` (tree clean afterwards).

## Measurement
| | AFTER | BEFORE |
|---|---|---|
| REVIEW lines | 1200 | 0 |
| SACKING lines | 35 | 28 |
| DEPARTURE lines | 27 | 22 |
| SACKING met true / on_pace true / on_course true | 0 / 9 / 4 | 0 / 6 / 6 |
| SACKING with met, on_pace and on_course all true | 0 | 0 |
| DEPARTURE dated 1 July | 0 | 0 |

AFTER: no DEPARTURE dated 1 July exists, so there are no surrounding console lines to show.

DEPARTURE per `on` date, AFTER: 2034-04-22 1; 2034-05-23 7; 2034-12-04 1; 2035-02-14 1; 2035-03-14 1; 2035-03-21 1; 2035-03-28 1; 2035-04-18 1; 2035-05-16 1; 2035-05-23 4; 2035-11-01 1; 2036-01-17 1; 2036-02-07 1; 2036-03-06 1; 2036-03-20 1; 2036-03-27 1; 2036-04-03 1; 2036-04-10 1.
DEPARTURE per `on` date, BEFORE: 2034-11-07 1; 2034-11-08 1; 2035-02-07 1; 2035-03-21 1; 2035-04-11 1; 2035-04-18 1; 2035-05-02 1; 2035-05-09 1; 2035-06-19 1; 2035-06-26 1; 2035-09-13 1; 2035-09-20 1; 2035-11-06 1; 2035-11-11 1; 2035-11-30 1; 2035-12-06 1; 2036-01-17 1; 2036-01-31 1; 2036-02-14 1; 2036-03-13 2; 2036-03-27 1.

## SACKING with on_course true
AFTER:
SACKING seed 21 run_season 1 club 190c6618-f685-482b-945f-e00ad30926d9 on 2033-07-01 decile - met - on_pace - on_course true
SACKING seed 22 run_season 1 club b757b7d2-0f23-49fd-a783-6e351c9262f2 on 2033-07-01 decile - met - on_pace - on_course true
SACKING seed 23 run_season 1 club 02c0fff1-e674-4b05-a1bc-42396abb80fc on 2033-07-01 decile - met - on_pace - on_course true
SACKING seed 24 run_season 1 club 7276edd9-6375-4d5e-8549-86eddb4b94da on 2033-07-01 decile - met - on_pace - on_course true

BEFORE:
SACKING seed 21 run_season 1 club 190c6618-f685-482b-945f-e00ad30926d9 on 2033-07-01 decile - met - on_pace - on_course true
SACKING seed 21 run_season 3 club 07c6a14b-9549-4c0a-b48e-a9163984edf8 on 2035-05-14 decile - met - on_pace - on_course true
SACKING seed 22 run_season 1 club b757b7d2-0f23-49fd-a783-6e351c9262f2 on 2033-07-01 decile - met - on_pace - on_course true
SACKING seed 22 run_season 3 club 39ade40c-db1c-4460-be69-287e92898cd8 on 2035-05-21 decile - met - on_pace - on_course true
SACKING seed 23 run_season 1 club 02c0fff1-e674-4b05-a1bc-42396abb80fc on 2033-07-01 decile - met - on_pace - on_course true
SACKING seed 24 run_season 1 club 7276edd9-6375-4d5e-8549-86eddb4b94da on 2033-07-01 decile - met - on_pace - on_course true

## Raw lines: AFTER (REVIEW_SUMMARY, SACKING, DEPARTURE)
```
SACKING seed 21 run_season 1 club 190c6618-f685-482b-945f-e00ad30926d9 on 2033-07-01 decile - met - on_pace - on_course true
SACKING seed 21 run_season 1 club 3c6a59d0-08a0-4936-97f2-189470839fe5 on 2034-04-17 decile 9 met - on_pace false on_course false
SACKING seed 21 run_season 1 club 3fa1c7ec-d282-4968-a9c4-d61f2b0a0eb3 on 2034-04-17 decile 7 met - on_pace false on_course false
DEPARTURE seed 21 run_season 2 club 3c6a59d0-08a0-4936-97f2-189470839fe5 on 2034-05-23 decile - on_course true
DEPARTURE seed 21 run_season 2 club 3fa1c7ec-d282-4968-a9c4-d61f2b0a0eb3 on 2034-05-23 decile - on_course true
SACKING seed 21 run_season 2 club e20f3cbd-5ff6-493a-8101-47ad1b6ccf12 on 2035-04-17 decile 6 met - on_pace false on_course false
DEPARTURE seed 21 run_season 3 club e20f3cbd-5ff6-493a-8101-47ad1b6ccf12 on 2035-05-23 decile - on_course true
SACKING seed 21 run_season 3 club 5fa0fbe1-d274-43d6-948f-460a7b8a4472 on 2036-04-16 decile 8 met - on_pace false on_course false
SACKING seed 22 run_season 1 club b757b7d2-0f23-49fd-a783-6e351c9262f2 on 2033-07-01 decile - met - on_pace - on_course true
SACKING seed 22 run_season 1 club d23855ee-93d6-485d-86df-29c5c2ca73a6 on 2034-04-17 decile 1 met - on_pace false on_course false
DEPARTURE seed 22 run_season 2 club d23855ee-93d6-485d-86df-29c5c2ca73a6 on 2034-05-23 decile - on_course true
SACKING seed 22 run_season 2 club 42c84d0b-d42f-474d-a0f6-12ffe9b0a77a on 2035-02-06 decile 2 met - on_pace true on_course false
DEPARTURE seed 22 run_season 2 club 42c84d0b-d42f-474d-a0f6-12ffe9b0a77a on 2035-03-14 decile 2 on_course false
SACKING seed 22 run_season 2 club 39ade40c-db1c-4460-be69-287e92898cd8 on 2035-04-10 decile 5 met - on_pace true on_course false
SACKING seed 22 run_season 2 club 16c4a645-4172-4bd3-b96d-f7a547c975a2 on 2035-04-17 decile 2 met - on_pace false on_course false
DEPARTURE seed 22 run_season 3 club 39ade40c-db1c-4460-be69-287e92898cd8 on 2035-05-16 decile - on_course true
DEPARTURE seed 22 run_season 3 club 16c4a645-4172-4bd3-b96d-f7a547c975a2 on 2035-05-23 decile - on_course true
SACKING seed 22 run_season 3 club 1fbce6b5-b2e2-4ba3-9cc4-0a6a495a2e9a on 2035-09-26 decile 8 met - on_pace true on_course false
DEPARTURE seed 22 run_season 3 club 1fbce6b5-b2e2-4ba3-9cc4-0a6a495a2e9a on 2035-11-01 decile 8 on_course true
SACKING seed 22 run_season 3 club aca6505d-07d6-4d33-9d64-1ffb899d8b48 on 2036-01-02 decile 9 met - on_pace false on_course false
SACKING seed 22 run_season 3 club 367cc16c-66b8-4ae5-8a5d-2b899c3adcca on 2036-01-30 decile 1 met - on_pace false on_course false
DEPARTURE seed 22 run_season 3 club aca6505d-07d6-4d33-9d64-1ffb899d8b48 on 2036-02-07 decile 9 on_course true
SACKING seed 22 run_season 3 club 4c72411b-ee9e-4994-8845-ae799205afcc on 2036-02-20 decile 2 met - on_pace false on_course false
DEPARTURE seed 22 run_season 3 club 367cc16c-66b8-4ae5-8a5d-2b899c3adcca on 2036-03-06 decile 1 on_course true
DEPARTURE seed 22 run_season 3 club 4c72411b-ee9e-4994-8845-ae799205afcc on 2036-03-27 decile 2 on_course false
SACKING seed 23 run_season 1 club 02c0fff1-e674-4b05-a1bc-42396abb80fc on 2033-07-01 decile - met - on_pace - on_course true
SACKING seed 23 run_season 1 club eda06068-e8ce-44e9-9c22-ffe9b2777a0b on 2034-04-17 decile 5 met - on_pace false on_course false
DEPARTURE seed 23 run_season 2 club eda06068-e8ce-44e9-9c22-ffe9b2777a0b on 2034-05-23 decile - on_course true
SACKING seed 23 run_season 2 club f4954aaa-8992-46b4-9b5d-94167e85fa3e on 2034-10-29 decile 9 met - on_pace true on_course false
DEPARTURE seed 23 run_season 2 club f4954aaa-8992-46b4-9b5d-94167e85fa3e on 2034-12-04 decile 9 on_course false
SACKING seed 23 run_season 2 club 07514376-7c2b-4fe5-9393-fc37f2dce5ba on 2035-02-20 decile 7 met false on_pace true on_course false
DEPARTURE seed 23 run_season 2 club 07514376-7c2b-4fe5-9393-fc37f2dce5ba on 2035-03-28 decile 7 on_course false
SACKING seed 23 run_season 2 club 372ed4ed-3e30-4e2c-ba7f-48978743e6d1 on 2035-04-17 decile 3 met - on_pace false on_course false
DEPARTURE seed 23 run_season 3 club 372ed4ed-3e30-4e2c-ba7f-48978743e6d1 on 2035-05-23 decile - on_course true
SACKING seed 23 run_season 3 club 08adf168-80c3-40ab-afae-f1b9320dfd57 on 2035-12-12 decile 5 met - on_pace false on_course false
DEPARTURE seed 23 run_season 3 club 08adf168-80c3-40ab-afae-f1b9320dfd57 on 2036-01-17 decile 5 on_course false
SACKING seed 23 run_season 3 club 7090c4ff-8d71-4dd0-bc78-9c639bfe634c on 2036-02-27 decile 10 met - on_pace true on_course false
SACKING seed 23 run_season 3 club e9c9c91c-8a1e-41ae-8197-c06d48ecaf7e on 2036-03-05 decile 4 met - on_pace true on_course false
DEPARTURE seed 23 run_season 3 club 7090c4ff-8d71-4dd0-bc78-9c639bfe634c on 2036-04-03 decile 10 on_course true
DEPARTURE seed 23 run_season 3 club e9c9c91c-8a1e-41ae-8197-c06d48ecaf7e on 2036-04-10 decile 4 on_course true
SACKING seed 23 run_season 3 club e57efe64-88a8-4e75-bdf9-0490adf56d44 on 2036-04-16 decile 5 met - on_pace false on_course false
SACKING seed 23 run_season 3 club 61bf4d28-d2e8-4557-abee-1874b23fd59d on 2036-04-16 decile 7 met - on_pace false on_course false
SACKING seed 24 run_season 1 club 7276edd9-6375-4d5e-8549-86eddb4b94da on 2033-07-01 decile - met - on_pace - on_course true
SACKING seed 24 run_season 1 club 62991370-e2e7-4f1c-b7c6-3b41d5806f2f on 2034-03-17 decile 3 met false on_pace false on_course false
SACKING seed 24 run_season 1 club b713f4ad-e2fe-46c5-bec7-a15ff69fca8e on 2034-04-17 decile 4 met - on_pace false on_course false
SACKING seed 24 run_season 1 club d4bf0613-95c6-44c8-8dab-f0b5e0170904 on 2034-04-17 decile 10 met - on_pace false on_course false
SACKING seed 24 run_season 1 club d1e12e03-d952-4ce1-94c5-553e83624ba0 on 2034-04-17 decile 6 met - on_pace false on_course false
DEPARTURE seed 24 run_season 2 club 62991370-e2e7-4f1c-b7c6-3b41d5806f2f on 2034-04-22 decile - on_course true
DEPARTURE seed 24 run_season 2 club b713f4ad-e2fe-46c5-bec7-a15ff69fca8e on 2034-05-23 decile - on_course true
DEPARTURE seed 24 run_season 2 club d4bf0613-95c6-44c8-8dab-f0b5e0170904 on 2034-05-23 decile - on_course true
DEPARTURE seed 24 run_season 2 club d1e12e03-d952-4ce1-94c5-553e83624ba0 on 2034-05-23 decile - on_course true
SACKING seed 24 run_season 2 club 88c8834b-3c44-4ed2-828c-6cab51aec1b6 on 2035-01-09 decile 6 met - on_pace true on_course false
SACKING seed 24 run_season 2 club c95293a9-f37d-4280-a0be-2bf746c56b2a on 2035-02-13 decile 8 met - on_pace false on_course false
DEPARTURE seed 24 run_season 2 club 88c8834b-3c44-4ed2-828c-6cab51aec1b6 on 2035-02-14 decile 6 on_course true
SACKING seed 24 run_season 2 club cfd379e9-6d7d-4cd2-b25a-02df9c203c42 on 2035-03-13 decile 4 met - on_pace false on_course false
DEPARTURE seed 24 run_season 2 club c95293a9-f37d-4280-a0be-2bf746c56b2a on 2035-03-21 decile 8 on_course false
SACKING seed 24 run_season 2 club 55e15cf5-d652-4d14-84fe-7f829b14184c on 2035-04-17 decile 6 met - on_pace false on_course false
DEPARTURE seed 24 run_season 3 club cfd379e9-6d7d-4cd2-b25a-02df9c203c42 on 2035-04-18 decile 4 on_course true
DEPARTURE seed 24 run_season 3 club 55e15cf5-d652-4d14-84fe-7f829b14184c on 2035-05-23 decile - on_course true
SACKING seed 24 run_season 3 club af35baed-c1a6-45f6-b03e-4c505a251db4 on 2036-02-13 decile 10 met - on_pace true on_course false
DEPARTURE seed 24 run_season 3 club af35baed-c1a6-45f6-b03e-4c505a251db4 on 2036-03-20 decile 10 on_course true
SACKING seed 24 run_season 3 club 7cfdd414-13c5-4185-a7ae-5d084a751e85 on 2036-04-16 decile 9 met - on_pace false on_course false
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

## Raw lines: BEFORE
```
SACKING seed 21 run_season 1 club 190c6618-f685-482b-945f-e00ad30926d9 on 2033-07-01 decile - met - on_pace - on_course true
SACKING seed 21 run_season 3 club 07c6a14b-9549-4c0a-b48e-a9163984edf8 on 2035-05-14 decile - met - on_pace - on_course true
DEPARTURE seed 21 run_season 3 club 07c6a14b-9549-4c0a-b48e-a9163984edf8 on 2035-06-19 decile - on_course true
SACKING seed 21 run_season 3 club 5fa0fbe1-d274-43d6-948f-460a7b8a4472 on 2035-10-01 decile 8 met - on_pace false on_course false
DEPARTURE seed 21 run_season 3 club 5fa0fbe1-d274-43d6-948f-460a7b8a4472 on 2035-11-06 decile 8 on_course false
SACKING seed 21 run_season 3 club 55ff1cb9-789c-4d03-8f97-e9be64530c6b on 2035-12-26 decile 4 met - on_pace false on_course false
DEPARTURE seed 21 run_season 3 club 55ff1cb9-789c-4d03-8f97-e9be64530c6b on 2036-01-31 decile 4 on_course true
SACKING seed 21 run_season 3 club f568e4f8-4ac8-48f0-9256-f8f839bdf703 on 2036-04-09 decile 5 met - on_pace false on_course false
SACKING seed 22 run_season 1 club b757b7d2-0f23-49fd-a783-6e351c9262f2 on 2033-07-01 decile - met - on_pace - on_course true
SACKING seed 22 run_season 2 club 16c4a645-4172-4bd3-b96d-f7a547c975a2 on 2035-03-13 decile 2 met - on_pace false on_course false
SACKING seed 22 run_season 2 club 42c84d0b-d42f-474d-a0f6-12ffe9b0a77a on 2035-03-27 decile 2 met - on_pace false on_course false
DEPARTURE seed 22 run_season 3 club 16c4a645-4172-4bd3-b96d-f7a547c975a2 on 2035-04-18 decile 2 on_course true
DEPARTURE seed 22 run_season 3 club 42c84d0b-d42f-474d-a0f6-12ffe9b0a77a on 2035-05-02 decile - on_course true
SACKING seed 22 run_season 3 club 39ade40c-db1c-4460-be69-287e92898cd8 on 2035-05-21 decile - met - on_pace - on_course true
DEPARTURE seed 22 run_season 3 club 39ade40c-db1c-4460-be69-287e92898cd8 on 2035-06-26 decile - on_course true
SACKING seed 22 run_season 3 club 300bd428-ae67-4b94-8aa0-b55110842853 on 2035-08-08 decile 8 met - on_pace true on_course false
SACKING seed 22 run_season 3 club 1fbce6b5-b2e2-4ba3-9cc4-0a6a495a2e9a on 2035-08-15 decile 8 met - on_pace true on_course false
DEPARTURE seed 22 run_season 3 club 300bd428-ae67-4b94-8aa0-b55110842853 on 2035-09-13 decile 8 on_course false
DEPARTURE seed 22 run_season 3 club 1fbce6b5-b2e2-4ba3-9cc4-0a6a495a2e9a on 2035-09-20 decile 8 on_course false
SACKING seed 22 run_season 3 club aca6505d-07d6-4d33-9d64-1ffb899d8b48 on 2035-10-06 decile 9 met - on_pace true on_course false
DEPARTURE seed 22 run_season 3 club aca6505d-07d6-4d33-9d64-1ffb899d8b48 on 2035-11-11 decile 9 on_course false
SACKING seed 22 run_season 3 club 367cc16c-66b8-4ae5-8a5d-2b899c3adcca on 2036-03-12 decile 2 met - on_pace false on_course false
SACKING seed 23 run_season 1 club 02c0fff1-e674-4b05-a1bc-42396abb80fc on 2033-07-01 decile - met - on_pace - on_course true
SACKING seed 23 run_season 2 club 72d7d58c-86b5-4d61-ac65-1c287f4147bb on 2035-01-02 decile 3 met - on_pace false on_course false
DEPARTURE seed 23 run_season 2 club 72d7d58c-86b5-4d61-ac65-1c287f4147bb on 2035-02-07 decile 3 on_course false
SACKING seed 23 run_season 3 club 23452458-21f2-444a-807a-31443fdf87d3 on 2035-10-25 decile 6 met - on_pace false on_course false
SACKING seed 23 run_season 3 club 5daa07a1-215f-47af-a64d-b4310c4b5fcc on 2035-10-31 decile 9 met - on_pace true on_course false
DEPARTURE seed 23 run_season 3 club 23452458-21f2-444a-807a-31443fdf87d3 on 2035-11-30 decile 6 on_course false
DEPARTURE seed 23 run_season 3 club 5daa07a1-215f-47af-a64d-b4310c4b5fcc on 2035-12-06 decile 9 on_course true
SACKING seed 23 run_season 3 club f4954aaa-8992-46b4-9b5d-94167e85fa3e on 2036-01-09 decile 9 met - on_pace false on_course false
SACKING seed 23 run_season 3 club e9c9c91c-8a1e-41ae-8197-c06d48ecaf7e on 2036-02-06 decile 4 met - on_pace false on_course false
SACKING seed 23 run_season 3 club 61bf4d28-d2e8-4557-abee-1874b23fd59d on 2036-02-06 decile 7 met - on_pace false on_course false
DEPARTURE seed 23 run_season 3 club f4954aaa-8992-46b4-9b5d-94167e85fa3e on 2036-02-14 decile 9 on_course true
DEPARTURE seed 23 run_season 3 club e9c9c91c-8a1e-41ae-8197-c06d48ecaf7e on 2036-03-13 decile 4 on_course false
DEPARTURE seed 23 run_season 3 club 61bf4d28-d2e8-4557-abee-1874b23fd59d on 2036-03-13 decile 7 on_course false
SACKING seed 24 run_season 1 club 7276edd9-6375-4d5e-8549-86eddb4b94da on 2033-07-01 decile - met - on_pace - on_course true
SACKING seed 24 run_season 2 club 55e15cf5-d652-4d14-84fe-7f829b14184c on 2034-10-02 decile 6 met - on_pace false on_course false
SACKING seed 24 run_season 2 club e3ae573d-eea8-458c-ada7-f918a798e6f4 on 2034-10-03 decile 9 met - on_pace true on_course false
DEPARTURE seed 24 run_season 2 club 55e15cf5-d652-4d14-84fe-7f829b14184c on 2034-11-07 decile 6 on_course false
DEPARTURE seed 24 run_season 2 club e3ae573d-eea8-458c-ada7-f918a798e6f4 on 2034-11-08 decile 9 on_course true
SACKING seed 24 run_season 2 club c95293a9-f37d-4280-a0be-2bf746c56b2a on 2035-02-13 decile 8 met - on_pace false on_course false
SACKING seed 24 run_season 2 club 88c8834b-3c44-4ed2-828c-6cab51aec1b6 on 2035-03-06 decile 6 met - on_pace true on_course false
DEPARTURE seed 24 run_season 2 club c95293a9-f37d-4280-a0be-2bf746c56b2a on 2035-03-21 decile 8 on_course true
SACKING seed 24 run_season 2 club cfd379e9-6d7d-4cd2-b25a-02df9c203c42 on 2035-04-03 decile 4 met - on_pace false on_course false
DEPARTURE seed 24 run_season 2 club 88c8834b-3c44-4ed2-828c-6cab51aec1b6 on 2035-04-11 decile 6 on_course false
DEPARTURE seed 24 run_season 3 club cfd379e9-6d7d-4cd2-b25a-02df9c203c42 on 2035-05-09 decile - on_course true
SACKING seed 24 run_season 3 club 7cfdd414-13c5-4185-a7ae-5d084a751e85 on 2035-12-12 decile 8 met - on_pace false on_course false
DEPARTURE seed 24 run_season 3 club 7cfdd414-13c5-4185-a7ae-5d084a751e85 on 2036-01-17 decile 8 on_course false
SACKING seed 24 run_season 3 club 6281997d-117d-42e9-917d-92e2774aa57c on 2036-02-20 decile 5 met - on_pace false on_course false
DEPARTURE seed 24 run_season 3 club 6281997d-117d-42e9-917d-92e2774aa57c on 2036-03-27 decile 5 on_course false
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
