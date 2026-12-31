Cloud run w1791-2-q1-30dec: DONE

Setup worked (apt, Rust 1.95.0, `npm ci`, empty `dist/`). Head 408668a94; parent 5584bfa39; DEVELOP a0cf7e7a9.

**1. Head: all pass**
| command | exit | time |
|---|---|---|
| `cargo fmt --all --check` | 0 | 3s |
| `clippy --workspace --all-targets --locked -D warnings` | 0 | 312s |
| `clippy -p openfootmanager --all-targets --features mcp --locked -D warnings` | 0 | 75s |
| `test --workspace --locked --no-fail-fast` | 0 | 1945s |

Tests: 140 binaries, 7485 passed, 0 failed, 93 ignored.

**2.**
- Parent code + 9ad863e8c's test file: FAILS (exit 101), `end_of_season_tests.rs:1464:9: assertion left == right failed, left: "br-1", right: "eng-1"`.
- Fault (`&& season_has_started(table)`) on head, whole workspace: exit 101, 7484 passed, 1 failed. **CAUGHT** only by `between_jobs::a_league_abroad_cannot_end_the_world_season_a_second_time`, same message. Restored.

**3a. Never-employed manager: the expected twice-a-year on the parent did NOT happen**

Built as the tests' `never_employed()` (club and career history cleared), with `Scope::Everything`. Start 2026-06-01 (app default year), 30 months. Head and parent gave the same rollover dates and counts.

| world (seeds 1, 2) | sets season | rollovers | days apart |
|---|---|---|---|
| full: AR BE BR DE ENG ES FR HR IE IT NIR NL PT SCO SE WAL | Argentina Apertura | 2027-03-18, 2028-03-18 | 366 |
| BE, BR, ENG | Belgium | 2027-04-18, 2028-04-17 | 365 |
| ENG, PT, BR, probe moved ENG first (artificial) | England | 2027-04-18, 2028-04-17 | 365 |

| per window | developments per player | clubs signing at least one youngster |
|---|---|---|
| months 1-12 | 1 | all |
| months 13-24 | 1 | full 434 / 430 of 440; small worlds 86 / 89 of 100 |
| months 25-30 | 0 | 0 |

The intake code runs for every club at every rollover; the last column counts clubs that gained someone.

Positive control, seed 1, deciding league traced daily (head never moved):
- Parent, full world: Argentina; 2027-03-18 moves to Belgium; **2027-04-16 back to Argentina. Belgium's last match is 04-17, so a second rollover (04-18) was missed by 2 days.** No move after the 2028 rollover.
- Parent, BE/BR/ENG: Brazil leads from the start and from mid-May each year, until Belgium takes over on 2 August, before Brazil ends.

So the parent does switch leagues; this calendar just never let it double. It is close in the full world. Packages were not tested.

Parent at start year 2033 also rolled once a year; the natural ENG/PT/BR world (Brazil listed first) rolled every 6 December.

**3b. DEVELOP, employed (full world, seeds 1, 2)**

He manages the weakest English top club; hired 2027-07-01 by Brazil's highest-reputation top club with `switch_manager_team` (its AI manager removed first). Satisfaction held at 60 or more. England ended in April, not May/June.

| | seed 1 | seed 2 |
|---|---|---|
| England rollover | 2027-04-18 | 2027-04-18 |
| Brazil rollover | 2028-02-16 (304 days) | 2028-02-23 (311 days) |
| rollovers in 12 months from hire | 1 | 1 |
| developments in those 12 months | 1 (12252 players) | 1 (12297) |
| rollovers 2027-04-18 to 2028-04-18 | 2 | 2 |
| developments in that year | **2 (all 10933)** | **2 (all 10978)** |
| clubs with intake twice / once | 378 / 62 | 382 / 58 |

So yes: today every player present throughout develops twice within 10 months. England's 2027-28 season (330 / 340 of 420 played) stays running at Brazil's rollover.

Method: a scratch season-harness test looping `turn::process_day` and `advance_to_next_season`. Developments are counted as rollovers a player was present for (inferred: `apply_seasonal_aging` is the only non-test path), not instrumented.
