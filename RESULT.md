Cloud run ss-592-pr2-mut-1223a: DONE

**Baseline is NOT green** (one test). All 14 mutations ran and compiled first time.

Branch head `8d9e03cb9479787457d4153768a6d0506ea13438`; up-develop `a07194ad10a4d21c03ee8d01022e997d6c011a11`. Setup worked: apt exit 0, rustc 1.95.0, `npm ci` exit 0.

**Commands** (as given in the job). cmd1 = `--lib --features mcp`, cmd2 = `--test screen_writes`.

Unmutated: cmd1 exit 101, 681s: `254 passed; 1 failed; 929 filtered out`. cmd2 exit 0, 225s: `6 passed; 0 failed`. Three more cmd1 runs: the same test failed each time.

```
---- mcp_server::tools_impl::scouting::tests::sending_a_scout_starts_the_assignment_and_names_both stdout ----
thread '...' panicked at src/mcp_server/tools_impl/scouting.rs:237:9:
assertion `left == right` failed
  left: Err("be.error.scouting.scoutAssignmentFull?currentCount=1&maxSlots=1")
 right: Ok(ScoutDispatched { scout_id: "scout-a", scout_name: "Sam Archer", player_id: "team2-player-3", player_name: "team2 P3" })
```
Likely cause (from reading code): the fixture gives `scout-a` a youth search, and `scout_max_assignments` returns 1, so sending `scout-a` is refused.

**Mutants.** The baseline failure is excluded below. `L::` = `commands::live_match::tests::`, `T::` = `mcp_server::tools_impl::`, `C::` = `commands::`. Counts are passed/failed. cmd2 was 6/0 except E1, E2.

| M | Result | cmd1 | Failing tests |
|---|---|---|---|
| P1 | **MISSED** | 254/1 | |
| P2 | CAUGHT | 250/5 | L::praising_a_player_from_another_club_is_rejected; T::live_match::tests::{an_unknown_player_id_is_rejected, mentioning_a_player_from_another_club_is_rejected, praising_a_player_from_another_club_is_rejected} |
| P3 | CAUGHT (3/3 runs) | 251/4 | L::a_press_conference_moves_morale_the_same_way_from_the_same_seed; L::good_press_moves_a_very_unhappy_squad_by_what_it_is_worth_and_no_more; T::live_match::tests::the_tool_holds_the_conference_the_screen_would |
| P4 | **MISSED** | 254/1 | |
| P5 | CAUGHT | 253/2 | T::live_match::tests::an_absurd_number_of_answers_saturates_instead_of_overflowing |
| P6 | CAUGHT | 252/3 | T::live_match::tests::{the_conference_reaches_the_stored_game, the_tool_holds_the_conference_the_screen_would} |
| Y1 | CAUGHT | 253/2 | T::scouting::tests::empty_youth_search_options_mean_the_screens_defaults |
| Y2 | CAUGHT | 252/3 | C::transfers::tests::{parse_youth_target_position_accepts_goalkeeper, the_shorthands_an_agent_sends_name_the_same_options} |
| Y3 | CAUGHT | 252/3 | C::transfers::tests::parse_youth_target_position_returns_backend_key_when_value_is_unsupported; T::scouting::tests::an_unknown_youth_search_option_is_refused_with_the_screens_reason |
| N1 | CAUGHT | 253/2 | T::game::tests::a_new_career_trims_the_managers_names |
| N2 | CAUGHT | 252/3 | C::game::startup::tests::the_name_limit_counts_letters_not_bytes; T::game::tests::a_new_career_refuses_a_name_the_screen_would |
| N3 | CAUGHT | 253/2 | C::game::startup::tests::the_name_limit_counts_letters_not_bytes |
| E1 | CAUGHT (cmd2 only, 5/1) | 254/1 | screen_writes: no_mcp_tool_changes_a_career_with_code_of_its_own |
| E2 | CAUGHT (cmd2 only, 5/1) | 254/1 | screen_writes: no_mcp_tool_changes_a_career_with_code_of_its_own |

In E1 the baseline test panicked at line 240, not 237, because the mutation adds three lines above it.

Exit codes per mutant: cmd1 101 every time (the baseline test fails); cmd2 0, except E1 and E2 (101).

P2 was applied as an early `return false` under `#[allow(unreachable_code)]`, P4 as `let _ = quotes_data;`, P6 as a `get_game` clone that errors when there is no game. Every mutation was restored; the tree was clean after each.
