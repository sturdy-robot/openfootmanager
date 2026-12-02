Cloud run board-1510: DONE

- Setup: apt libs installed OK; Rust 1.95.0 (pinned) installed; no npm needed.
- Sources: sturdy-robot/openfootmanager @ 67ddb4c39 + `git merge --no-edit upstream/develop`: clean merge, HEAD 66b1b5a51.
- 2a fmt --check: exit 0.
- 2b clippy: exit 101. Only finding: `clippy::type_complexity` at crates/season-harness/tests/measure_board.rs:1047:22 (`BTreeMap<&str, BTreeMap<usize, (usize, Vec<u32>, BTreeMap<&str, usize>)>>`). Not fixed.
- 2c clippy --features mcp: exit 101, same single finding.
- 2d workspace tests: exit 0; 111 suites, 5591 passed, 0 failed, 73 ignored.
- 2e lib --features mcp: exit 0; 966 passed, 0 failed, 1 ignored.
- Revert checks (`-p ofm_core --lib board_objectives`; tree restored, `git status --short` empty after each):
  - R1 (<4.5): FAILED a_rival_without_a_record_counts_at_the_tables_average, generate_objectives_creates_targets_and_board_message, no_two_clubs_are_given_the_title (19 passed, 3 failed)
  - R2 (600.0): FAILED a_one_club_league_falls_back_to_the_world_team_count, a_single_round_robins_targets_fit_its_matches, win_and_goal_targets_follow_what_the_club_is_expected (19/3)
  - R3 (==div_ceil(2)): FAILED a_position_target_is_described_by_where_it_sits_in_the_table (21/1)
  - R4 (map_or 0.0): FAILED a_rival_without_a_record_counts_at_the_tables_average (21/1)
- 4 Calibration (BOARD_SEEDS=10, release): exit 0, wall 2149s (test 2148.84s), 1 passed. (A first attempt was killed at ~10 min by the tool timeout and rerun from scratch.) board-1510.txt committed untrimmed (7649 lines).

Selected lines:
```
BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end
BOARD_USER_SUMMARY decile 1 | runs 30 | sacked [9, 14, 19, 21, 25] | median 63 | on-course-yet-sacked 8 | vs-fit -6.7 | gap +0.98, met 32/66, change -7.9 / -1.8 / +3.4
BOARD_USER_SUMMARY decile 2 | runs 30 | sacked [6, 20, 24, 25, 28] | median 52 | on-course-yet-sacked 10 | vs-fit +2.3 | gap -1.31, met 32/48, change -3.4 / -5.0 / +5.6
BOARD_USER_SUMMARY decile 3 | runs 30 | sacked [8, 15, 15, 17, 21] | median 39 | on-course-yet-sacked 8 | vs-fit +0.3 | gap -0.48, met 42/75, change -2.6 / -1.4 / +3.2
BOARD_USER_SUMMARY decile 4 | runs 30 | sacked [7, 15, 16, 21, 26] | median 75 | on-course-yet-sacked 7 | vs-fit -6.6 | gap +1.75, met 28/72, change -8.9 / -1.3 / +1.9
BOARD_USER_SUMMARY decile 5 | runs 30 | sacked [10, 20, 21, 21, 23] | median 38 | on-course-yet-sacked 8 | vs-fit -3.5 | gap +0.46, met 28/57, change -5.9 / -1.4 / +3.2
BOARD_USER_SUMMARY decile 6 | runs 30 | sacked [13, 19, 20, 23, 27] | median 43 | on-course-yet-sacked 7 | vs-fit -2.7 | gap +0.12, met 24/51, change -5.7 / -2.0 / +2.7
BOARD_USER_SUMMARY decile 7 | runs 30 | sacked [7, 20, 23, 23, 25] | median 38 | on-course-yet-sacked 6 | vs-fit -5.1 | gap +0.42, met 24/52, change -7.0 / -2.8 / +3.4
BOARD_USER_SUMMARY decile 8 | runs 30 | sacked [10, 20, 22, 23, 25] | median 38 | on-course-yet-sacked 7 | vs-fit -2.5 | gap -0.45, met 29/53, change -6.4 / -2.1 / +4.7
BOARD_USER_SUMMARY decile 9 | runs 30 | sacked [10, 14, 18, 21, 25] | median 41 | on-course-yet-sacked 6 | vs-fit -4.5 | gap +0.63, met 28/63, change -7.0 / -1.7 / +2.9
BOARD_USER_SUMMARY decile 10 | runs 30 | sacked [9, 21, 21, 22, 25] | median 38 | on-course-yet-sacked 2 | vs-fit -4.1 | gap +0.50, met 23/52, change -8.6 / -1.2 / +3.5
BOARD_BY_POSITION_MINUS_TARGET bucket | full seasons | sacked in or at the end of it | mean satisfaction at start | mean change from matches / other days / season end / net | mean W-D-L
BOARD_BY_POSITION_MINUS_TARGET 3+ above | 173 | 0 | 59.5 | +13.9 / -2.8 / +11.4 / +22.5 | 20.1-8.0-9.9
BOARD_BY_POSITION_MINUS_TARGET 1-2 above | 76 | 0 | 57.3 | +1.0 / -2.4 / +11.2 / +9.8 | 15.3-8.6-14.1
BOARD_BY_POSITION_MINUS_TARGET on target | 41 | 0 | 63.9 | -7.7 / -2.2 / +7.6 / -2.3 | 12.9-8.6-16.5
BOARD_BY_POSITION_MINUS_TARGET 1-2 below | 82 | 3 | 58.8 | -9.0 / -1.9 / -2.2 / -13.0 | 11.1-9.9-17.0
BOARD_BY_POSITION_MINUS_TARGET 3-5 below | 125 | 5 | 61.9 | -18.3 / -1.0 / -4.1 / -23.4 | 9.2-9.4-19.4
BOARD_BY_POSITION_MINUS_TARGET 6+ below | 92 | 14 | 68.9 | -31.4 / -1.2 / -5.1 / -37.8 | 7.8-9.2-21.0
BOARD_BY_POINTS_VS_FIT bucket | full seasons | sacked in or at the end of it | mean satisfaction at start | mean change from matches / other days / season end / net | mean W-D-L
BOARD_BY_POINTS_VS_FIT under -10 | 210 | 21 | 66.0 | -24.3 / -1.5 / -4.8 / -30.6 | 8.5-9.5-20.1
BOARD_BY_POINTS_VS_FIT -10 to -4 | 95 | 1 | 59.3 | -9.7 / -1.2 / +0.6 / -10.3 | 11.8-9.1-17.2
BOARD_BY_POINTS_VS_FIT -4 to +4 | 101 | 0 | 62.0 | -2.0 / -2.6 / +7.8 / +3.2 | 14.1-9.4-14.5
BOARD_BY_POINTS_VS_FIT +4 to +10 | 61 | 0 | 58.5 | +8.0 / -3.8 / +11.6 / +15.8 | 17.0-8.7-12.3
BOARD_BY_POINTS_VS_FIT over +10 | 122 | 0 | 56.0 | +16.4 / -1.9 / +11.8 / +26.3 | 21.1-7.4-9.5
BOARD_SACKED_MIDSEASON seasons 228 | in or above the target place when sacked 92 | mean league matches played 17.7 | mean position minus target +1.68 | mean vs-fit to date -4.0 | mean change from matches -15.6, other days -18.9
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 300 | 13, 0 | 0.043 | 60.9, 4.4% | +0.5
BOARD_AI_SUMMARY decile 2 | 300 | 15, 0 | 0.050 | 61.7, 7.3% | +1.7
BOARD_AI_SUMMARY decile 3 | 300 | 12, 0 | 0.040 | 62.6, 6.6% | +1.0
BOARD_AI_SUMMARY decile 4 | 300 | 21, 0 | 0.070 | 56.9, 8.4% | +0.5
BOARD_AI_SUMMARY decile 5 | 300 | 13, 0 | 0.043 | 53.5, 13.1% | -0.3
BOARD_AI_SUMMARY decile 6 | 300 | 17, 0 | 0.057 | 54.4, 11.1% | +0.1
BOARD_AI_SUMMARY decile 7 | 300 | 23, 0 | 0.077 | 52.3, 11.5% | -1.1
BOARD_AI_SUMMARY decile 8 | 300 | 21, 0 | 0.070 | 56.8, 8.8% | +0.2
BOARD_AI_SUMMARY decile 9 | 300 | 22, 0 | 0.073 | 52.6, 10.0% | -0.8
BOARD_AI_SUMMARY decile 10 | 300 | 21, 0 | 0.070 | 46.1, 15.4% | -1.7
BOARD_FIT league | club-seasons | ppg on reputation: slope per 100 reputation, residual ppg spread, R² | ppg on squad decile: slope per decile, residual ppg spread, R² | season points spread against the reputation fit | mean points between places 5 apart
BOARD_FIT England First Division | 1000 | +0.197, 0.369, 0.222 | -0.027, 0.411, 0.036 | 13.7 points over 38 games | 13.3
BOARD_FIT England Second Division | 1000 | +0.168, 0.365, 0.161 | -0.024, 0.393, 0.027 | 13.5 points over 38 games | 12.7
BOARD_FIT Portugal League | 1000 | +0.217, 0.326, 0.500 | -0.072, 0.413, 0.198 | 12.1 points over 38 games | 14.8
BOARD_TARGETS league | reputation rank in its table | club-seasons | met the position target | median target | labels
BOARD_TARGETS England First Division | ranks 1-1 | 50 | 0% | 0 | {"": 50}
BOARD_TARGETS England First Division | ranks 2-3 | 100 | 0% | 0 | {"": 100}
BOARD_TARGETS England First Division | ranks 4-6 | 150 | 0% | 0 | {"": 150}
BOARD_TARGETS England First Division | ranks 7-10 | 200 | 0% | 0 | {"": 200}
BOARD_TARGETS England First Division | ranks 11-15 | 250 | 0% | 0 | {"": 250}
BOARD_TARGETS England First Division | ranks 16-24 | 250 | 0% | 0 | {"": 250}
BOARD_TARGETS England Second Division | ranks 1-1 | 50 | 0% | 0 | {"": 50}
BOARD_TARGETS England Second Division | ranks 2-3 | 100 | 0% | 0 | {"": 100}
BOARD_TARGETS England Second Division | ranks 4-6 | 150 | 0% | 0 | {"": 150}
BOARD_TARGETS England Second Division | ranks 7-10 | 200 | 0% | 0 | {"": 200}
BOARD_TARGETS England Second Division | ranks 11-15 | 250 | 0% | 0 | {"": 250}
BOARD_TARGETS England Second Division | ranks 16-24 | 250 | 0% | 0 | {"": 250}
BOARD_TARGETS Portugal League | ranks 1-1 | 50 | 0% | 0 | {"": 50}
BOARD_TARGETS Portugal League | ranks 2-3 | 100 | 0% | 0 | {"": 100}
BOARD_TARGETS Portugal League | ranks 4-6 | 150 | 0% | 0 | {"": 150}
BOARD_TARGETS Portugal League | ranks 7-10 | 200 | 0% | 0 | {"": 200}
BOARD_TARGETS Portugal League | ranks 11-15 | 250 | 0% | 0 | {"": 250}
BOARD_TARGETS Portugal League | ranks 16-24 | 250 | 0% | 0 | {"": 250}
```
