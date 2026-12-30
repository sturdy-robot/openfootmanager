Cloud run deps-review-r4-30dec: DONE
HEAD MISMATCH: named r4 59da93fc6 has no transport.rs. Tested e54d2fe60ecea56bb7945ef2ab04ed72f88f052e (wip/deps-advisories-r5, one commit above; matches the description). crates/db and Cargo.lock are identical in both. No code fixes needed. Steps 2-4 ran on e54d2fe60 only.

Setup: worked (apt 0, Rust 1.95.0; extra xvfb install errored, xvfb-run already present). No npm run.

1. `cargo fmt --all --check` 0; `clippy --locked --workspace --all-targets -- -D warnings` 0; with `--features mcp` 0. On 59da93fc6: all three 0.
2. `test -p db` 0: 684 passed, 0 failed, 2 ignored. `test --lib --features mcp` 0: 1298 passed, 0 failed, 1 ignored.
Transport x10 (rc 0, 4 passed each; no failures, none over 25 s), wall s: 9.969044808, .646497393, .662926881, .633869866, .653073377, .587058113, .611082490, .500113474, .658394446, .571176092.
3. All caught (rc 101):
a. an_open_event_stream_does_not_hold_up_a_shutdown (Err(Timeout), 20.00s)
b. a_web_page_is_refused_and_a_client_without_an_origin_is_served
c. a_session_asked_for_in_the_newest_protocol_gets_the_last_one_that_has_sessions; an_open_event_stream_does_not_hold_up_a_shutdown
d. a_fee_too_high_for_a_save_leaves_the_saved_league_alone
e. a_negative_fee_in_a_save_is_not_read_as_a_huge_one
4. Build 0. Suite (lib, foundation, smoke, window; --include-ignored --no-fail-fast --test-threads=2; seed 364) 0: 28+9+20+1 = 58 passed, 0 failed; 224s.

Teardown: YES, still killed. Temporary logging in app.rs (restored): 34/34 teardowns KILLED after 10019-10028 ms. That rerun needed OFM_E2E_ALLOW_STALE=1, so two stale-binary tests failed (expected): a_stale_binary_is_refused_before_the_display_is_touched, a_stale_binary_is_refused_with_the_rebuild_command.
Manual SIGINT: logs "Shutdown signal received", port closes, process still alive 12s later. Base not compared.
