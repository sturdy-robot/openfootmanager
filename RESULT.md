Cloud run w1864-1-q1-30dec: DONE

Second push: the first had 1920x1280 screenshots; these are 960x640, and d, g were re-run since.

Base 5c25854f. No compile errors, so no fix diff. No failures. MISSED: none. Types diff: empty (`git status --short src/store/generated` and `git diff` printed nothing; AdvanceTimeWithModeResponse.ts matches).

Setup: apt 0, Rust 1.95.0, npm ci 0.
1. `--test wire_types` (update on): 0; 10 passed; 403s. 14 "failed to parse serde attribute" warnings (alias, remote, serialize_with); none names a fired/advance-response field.
2. fixture:pages 0 (186s); tsc 0; format:check 0; lint 0; knip 0; build 0; npm test 0: 602 files, 7055 tests passed (301s).
3. fmt 0; clippy workspace 0; clippy mcp 0.
   test --workspace: 0; 8512 passed, 0 failed, 98 ignored (593s).
   test --lib --features mcp: 0; 1604 passed, 0 failed, 1 ignored (186s).
4. All caught (vitest/cargo failed, source restored):
 a out_of_work 2 failed: a_manager_out_of_work_has_no_job_to_lose, a_manager_out_of_work_is_not_sacked_again_by_a_continue; without_a_club 1: finishing_a_watched_match_does_not_sack_a_manager_without_a_club
 b 1: finishing_a_live_match_says_that_the_manager_was_sacked
 c 2: a_forfeited_live_match_says_that_the_manager_was_sacked, a_delegated_match_day_says_that_the_manager_was_sacked; sacks_the_manager 1: the_text_of_a_day_in_a_mode_that_sacks_the_manager
 d 2 failed/2 passed: "opens the letter for a manager sacked that day", "does not open the letter again once it is closed"
 e 1/1: "does not open for a manager who keeps his job"
 f 1/11: "says how many days passed and offers to skip on"
 g 1/2: "asks about a blocker of the last day before it skips on"
 h 1/27: "does not follow into another career"
 d and g re-run on the idle machine: same failures; unfaulted, both files 7/7 pass.
5. shots/no-match-{light,dark}.png: 960x640, app CSS, Inter and Barlow Condensed loaded, no console errors. Digest entry texts are made up.
