Cloud run ss-1656-press-1223s: DONE

Over 300 words: verbatim failures and per-mutant assertions. **3 tests are red on the clean tree with `--features mcp`.**

Setup worked (rustc 1.95.0, Node v22.24.0). Head `10d62a0cd`, up-develop `f07364486`; merge: `Already up to date.` This branch starts at the session's commit `ae5e94e`, not the tested head.

## A (all under `--locked` where M applies)
- `cargo fmt --all -- --check`: exit 0, 2s
- clippy workspace, `-D warnings`: exit 0, 232s
- clippy `--features mcp`: exit 0, 44s
- `test --workspace --no-fail-fast`: exit 0, 890s; 6318 passed, 0 failed, 80 ignored (summed over 121 `test result` lines)
- `test --lib --features mcp`: **exit 101**, 233s; 1212 passed; 3 failed; 1 ignored

Verbatim:
```
thread 'mcp_server::tools_impl::live_match::tests::the_article_quotes_the_first_answer_given' (19981) panicked at src/mcp_server/tools_impl/live_match.rs:892:83:
called `Result::unwrap()` on an `Err` value: "be.error.liveMatch.pressQuestionAnsweredTwice"
---- mcp_server::tools_impl::live_match::tests::the_article_keeps_every_quote_given stdout ----
thread 'mcp_server::tools_impl::live_match::tests::the_article_keeps_every_quote_given' (19980) panicked at src/mcp_server/tools_impl/live_match.rs:862:10:
called `Result::unwrap()` on an `Err` value: "be.error.liveMatch.pressQuestionAnsweredTwice"
---- mcp_server::tools_impl::live_match::tests::the_article_wording_follows_the_number_of_quotes stdout ----
thread 'mcp_server::tools_impl::live_match::tests::the_article_wording_follows_the_number_of_quotes' (19982) panicked at src/mcp_server/tools_impl/live_match.rs:884:83:
called `Result::unwrap()` on an `Err` value: "be.error.liveMatch.pressQuestionAnsweredTwice"
```
These pass several quoted answers in one call; P7 (check removed) turns them green.

## B (all exit 0)
- `npm ci` 8s; `npm run build` 167s (`✓ built in 830ms`)
- `lint` 1s: `Checked 1245 files in 856ms. No fixes applied.` `Found 158 infos.`
- `format:check` 1s: `Checked 1243 files in 455ms. No fixes applied.`
- `knip` 1s: 2 configuration hints
- `npm test` 286s: 528 files, 5758 tests passed
- `vitest run src/i18n` 8s: 14 files, 101 tests passed

## C (seed 357)
Server build exit 0, 77s. Smoke exit 0, 244s: 13 passed, 4 filtered out (111.05s). Rest exit 0, 85s: lib 0 run (28 filtered out), foundation 9 passed, window 1 passed. **`catalog_matches_the_live_server ... ok`**. I added `--no-fail-fast` to the rest.

## D: all 10 caught
`--lib --features mcp`, each exit 101, tree restored. Seconds, P1-P10: 66, 68, 58, 62, 69, 35, 62, 67, 70, 62. P2 removed the whole legacy clause; unused names got `let _`, P1 `#[allow(unreachable_code)]`. Except in P7, the 3 reds above also appear (not repeated).

| | red tests: assertion | passed/failed |
|---|---|---|
| P1 | `a_second_press_conference_on_the_same_day_is_rejected`: unwrap_err on Ok; `a_match_is_spoken_about_once_after_a_reload`: left Ok(()), right Err(AlreadyHeld); `an_older_saves_conference_counts_for_the_match_before_it`: unwrap_err on Ok; MCP `a_second_conference_on_the_same_day_is_rejected`: `result.is_err()`; MCP `the_tool_holds_one_conference_about_a_match_whatever_the_day`: left Ok(()), right Err(AlreadyHeld) | 1207/8 |
| P2 | `an_older_saves_conference_counts_for_the_match_before_it`: unwrap_err on Ok | 1211/4 |
| P3 | `an_older_saves_conference_does_not_count_for_a_later_match`: "the match has not been spoken about: ...AlreadyHeld" | 1211/4 |
| P4 | `a_manager_who_changes_club_can_speak_about_the_new_clubs_match`: "team2, older save: true", left Err(AlreadyHeld), right Ok(()) | 1211/4 |
| P5 | same test: "team2, older save: false"; also `the_conference_files_one_news_article`: "press_conf_fix1" vs "press_conf_team1_fix1" | 1210/5 |
| P6 | `the_next_match_is_worth_another_conference`: "the second match's conference: ...AlreadyHeld"; also `the_conference_files_one_news_article`: "press_conf_team1_today" vs "press_conf_team1_fix1" | 1210/5 |
| P7 | `a_question_answered_twice_is_refused`: unwrap_err on Ok | 1214/1 |
| P8 | `a_moved_match_counts_in_the_form_from_the_day_it_was_played`: "W-D-W-L-W" vs "D-W-L-W-L" | 1211/4 |
| P9 | `a_packages_regional_english_is_english` (info.rs:905): "Cup" vs "The US Open Cup" | 1211/4 |
| P10 | same test (info.rs:909, second assertion): "The US Open Cup" vs "The Open Cup" | 1211/4 |
