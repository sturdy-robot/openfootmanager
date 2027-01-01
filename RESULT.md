Cloud run w1883-11-q1-30dec: DONE

Commit efef442f9415b9546b17f578f09d5171eebf435f. Setup worked: apt packages exit 0, Rust 1.95.0, empty dist/, fresh worktree. No npm command was needed. Nothing failed to compile; no fixes were made.

## A (from src-tauri)

| Command | Exit | Seconds | Counts |
|---|---|---|---|
| cargo clippy --locked --workspace --all-targets -- -D warnings | 0 | 315 | 0 errors; 42 ts-rs "failed to parse serde attribute" warnings, which did not fail -D warnings |
| cargo test --locked -p ofm_core --no-fail-fast | 0 | 298 | 5334 passed, 0 failed, 9 ignored (42 result lines; lib 3868/0/1) |
| cargo test --locked -p db --no-fail-fast | 0 | 232 | 941 passed, 0 failed, 2 ignored (20 result lines; lib 789/0/1) |

## B (cargo test --locked -p ofm_core --lib --no-fail-fast; each compiled)

| Mistake | Result | Exit | Seconds | passed/failed/ignored | Failing tests (leaving_the_game::tests::) |
|---|---|---|---|---|---|
| 1 no truncate | CAUGHT | 101 | 147 | 3867/1/1 | the_market_keeps_four_free_agents_for_each_club |
| 2 kept per club 3 | CAUGHT | 101 | 159 | 3867/1/1 | the_market_keeps_four_free_agents_for_each_club |
| 3 no `!retired` | SURVIVED | 0 | 136 | 3868/0/1 | none |
| 4 Reverse(-days) | CAUGHT | 101 | 138 | 3866/2/1 | a_nation_keeps_18_players; the_market_keeps_four_free_agents_for_each_club |

- 2: yes, only the new test (added by 8d48925f8) fails.
- 3: from reading the code (all of src-tauri searched), retired players cannot stand in game.players at that point. Outside tests, the only line that retires a player in the game is aging.rs:163, reached through retire_players, which archives him out of the list at once. RetiredPlayer::to_player also sets the flag, on a copy for profile views that is not put back. Loading archives older saves' retirees (world/build.rs, db save_manager.rs). So the filter is defensive, and dropping it changes nothing on those paths.
- Each file was restored and touched; git status was clean afterwards.

## C (squad_floor_seasons: exit 0, 115 s, 9 passed, 0 failed)

Free agents after each season:

| Seed | s0 | s1 | s2 | s3 | s4 | s5 | s6 | s7 | s8 | s9 | s10 | s11 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 7 | 48 | 40 | 36 | 56 | 60 | 61 | 63 | 60 | 56 | 50 | 40 | 27 |
| 19 | 47 | 43 | 43 | 49 | 57 | 70 | 66 | 60 | 54 | 50 | 37 | 28 |
| 42 | 49 | 44 | 44 | 55 | 69 | 64 | 59 | 59 | 52 | 44 | 26 | 14 |

Observation: these worlds have 16 clubs (15 AI plus the user's), so four per club is 64. Most seasons are below that, and seed 42 ends at 14. The rule only stops retirement for waiting; it does not refill the market. This run did not measure what causes the fall.
