Cloud run w1883-4-q1-30dec: DONE

Tested 2c1f4302e. Setup worked (Rust 1.95.0). Compiled: no fixes.

**Failure on the unchanged branch (1):** `ofm_core --test squad_floor_seasons`, `the_worlds_population_stays_stable_over_twelve_seasons`

```
---- the_worlds_population_stays_stable_over_twelve_seasons stdout ----
seed 7, season 0: Census { active: 466, free_agents: 48, ai_seniors: [20, 20, 20, 20, 18, 19, 21, 20, 20, 20, 20, 20, 21, 21, 22], without_recruits: [] }
seed 7, season 1: Census { active: 465, free_agents: 34, ai_seniors: [20, 20, 20, 19, 18, 22, 22, 19, 20, 20, 20, 20, 22, 22, 22], without_recruits: [] }
seed 7, season 2: Census { active: 472, free_agents: 31, ai_seniors: [20, 20, 20, 19, 18, 23, 23, 20, 21, 19, 21, 21, 22, 21, 21], without_recruits: [] }
seed 7, season 3: Census { active: 469, free_agents: 50, ai_seniors: [19, 18, 24, 21, 19, 22, 21, 21, 18, 18, 18, 18, 20, 18, 18], without_recruits: [] }
seed 7, season 4: Census { active: 453, free_agents: 41, ai_seniors: [20, 18, 22, 21, 23, 20, 22, 18, 18, 18, 18, 18, 18, 20, 18], without_recruits: [] }
seed 7, season 5: Census { active: 458, free_agents: 43, ai_seniors: [21, 18, 21, 21, 26, 20, 18, 21, 18, 18, 18, 19, 21, 18, 18], without_recruits: [] }
seed 7, season 6: Census { active: 464, free_agents: 55, ai_seniors: [21, 18, 19, 18, 21, 18, 18, 20, 18, 18, 18, 20, 20, 18, 18], without_recruits: [] }
seed 7, season 7: Census { active: 453, free_agents: 51, ai_seniors: [20, 18, 18, 18, 20, 19, 18, 18, 18, 18, 18, 18, 18, 18, 19], without_recruits: [] }
seed 7, season 8: Census { active: 447, free_agents: 43, ai_seniors: [18, 18, 18, 18, 22, 18, 18, 18, 18, 18, 18, 18, 18, 18, 21], without_recruits: [] }
seed 7, season 9: Census { active: 434, free_agents: 42, ai_seniors: [18, 18, 20, 18, 21, 18, 18, 18, 18, 18, 18, 18, 19, 18, 18], without_recruits: [] }
seed 7, season 10: Census { active: 422, free_agents: 33, ai_seniors: [19, 18, 21, 18, 18, 18, 18, 19, 18, 18, 18, 18, 18, 18, 18], without_recruits: [] }
seed 7, season 11: Census { active: 408, free_agents: 18, ai_seniors: [22, 18, 23, 18, 20, 18, 18, 18, 18, 18, 18, 19, 18, 21, 19], without_recruits: [] }
seed 19, season 0: Census { active: 467, free_agents: 47, ai_seniors: [20, 20, 20, 20, 19, 21, 21, 20, 20, 21, 19, 20, 21, 22, 21], without_recruits: [] }
seed 19, season 1: Census { active: 477, free_agents: 42, ai_seniors: [19, 20, 20, 20, 19, 21, 22, 21, 19, 21, 19, 20, 19, 22, 22], without_recruits: [] }
seed 19, season 2: Census { active: 481, free_agents: 42, ai_seniors: [19, 19, 19, 20, 19, 22, 23, 19, 18, 20, 19, 20, 18, 22, 20], without_recruits: [] }
seed 19, season 3: Census { active: 475, free_agents: 49, ai_seniors: [22, 19, 18, 18, 21, 21, 21, 20, 18, 21, 18, 23, 19, 20, 18], without_recruits: [] }
seed 19, season 4: Census { active: 469, free_agents: 44, ai_seniors: [25, 22, 20, 18, 22, 18, 21, 22, 19, 20, 18, 23, 19, 23, 18], without_recruits: [] }
seed 19, season 5: Census { active: 471, free_agents: 60, ai_seniors: [21, 20, 23, 18, 18, 21, 18, 19, 20, 18, 18, 21, 23, 23, 18], without_recruits: [] }
seed 19, season 6: Census { active: 466, free_agents: 55, ai_seniors: [20, 19, 20, 18, 18, 20, 18, 25, 18, 19, 18, 21, 21, 19, 18], without_recruits: [] }
seed 19, season 7: Census { active: 460, free_agents: 54, ai_seniors: [18, 18, 18, 18, 19, 18, 18, 22, 18, 21, 20, 21, 21, 21, 18], without_recruits: [] }
seed 19, season 8: Census { active: 454, free_agents: 49, ai_seniors: [18, 19, 18, 18, 26, 18, 18, 20, 19, 18, 21, 18, 19, 19, 18], without_recruits: [] }
seed 19, season 9: Census { active: 448, free_agents: 42, ai_seniors: [18, 22, 18, 18, 20, 18, 18, 18, 24, 18, 18, 20, 22, 22, 18], without_recruits: [] }
seed 19, season 10: Census { active: 423, free_agents: 32, ai_seniors: [18, 18, 18, 18, 18, 18, 18, 18, 20, 18, 18, 19, 21, 18, 18], without_recruits: [] }
seed 19, season 11: Census { active: 411, free_agents: 21, ai_seniors: [18, 21, 18, 18, 19, 18, 18, 18, 23, 18, 18, 18, 21, 18, 18], without_recruits: [] }
seed 42, season 0: Census { active: 466, free_agents: 49, ai_seniors: [20, 19, 20, 18, 22, 21, 21, 19, 20, 20, 20, 19, 20, 22, 21], without_recruits: [] }
seed 42, season 1: Census { active: 470, free_agents: 41, ai_seniors: [19, 19, 18, 18, 22, 21, 22, 19, 21, 20, 19, 19, 19, 22, 22], without_recruits: [] }
seed 42, season 2: Census { active: 476, free_agents: 42, ai_seniors: [20, 19, 18, 18, 22, 20, 25, 21, 20, 20, 19, 18, 18, 21, 21], without_recruits: [] }
seed 42, season 3: Census { active: 484, free_agents: 50, ai_seniors: [18, 21, 18, 19, 22, 20, 21, 25, 21, 20, 22, 18, 18, 23, 20], without_recruits: [] }
seed 42, season 4: Census { active: 472, free_agents: 67, ai_seniors: [18, 20, 22, 18, 18, 18, 22, 22, 18, 20, 19, 19, 18, 18, 18], without_recruits: [] }
seed 42, season 5: Census { active: 463, free_agents: 60, ai_seniors: [19, 20, 21, 18, 18, 19, 20, 19, 18, 19, 18, 19, 20, 18, 18], without_recruits: [] }
seed 42, season 6: Census { active: 467, free_agents: 55, ai_seniors: [18, 20, 20, 18, 18, 18, 21, 18, 18, 24, 18, 24, 21, 18, 18], without_recruits: [] }
seed 42, season 7: Census { active: 447, free_agents: 53, ai_seniors: [18, 18, 18, 18, 18, 18, 20, 18, 18, 18, 18, 19, 20, 18, 18], without_recruits: [] }
seed 42, season 8: Census { active: 436, free_agents: 42, ai_seniors: [18, 18, 18, 18, 18, 19, 18, 18, 18, 18, 18, 18, 19, 18, 18], without_recruits: [] }
seed 42, season 9: Census { active: 422, free_agents: 31, ai_seniors: [18, 18, 18, 18, 18, 18, 19, 19, 18, 18, 18, 18, 18, 18, 18], without_recruits: [] }
seed 42, season 10: Census { active: 401, free_agents: 16, ai_seniors: [18, 18, 18, 18, 18, 18, 18, 25, 18, 19, 19, 19, 20, 18, 18], without_recruits: [] }
seed 42, season 11: Census { active: 394, free_agents: 3, ai_seniors: [18, 18, 18, 18, 18, 20, 18, 21, 18, 20, 23, 20, 21, 18, 18], without_recruits: [] }

thread 'the_worlds_population_stays_stable_over_twelve_seasons' (8879) panicked at crates/ofm_core/tests/squad_floor_seasons.rs:418:13:
seed 42: 3 free agents after season 11, for 16 clubs
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


```

1. fmt: exit 0. clippy --workspace: exit 0 (4m40s). test --workspace: exit 101 (864s): 149 suites, passed=8698 failed=1 ignored=101.

2. clippy `-p ofm_core -p db`: d7c044bdd exit 0, c5de880da exit 0, 74a2e1091 exit 0, a393a22f1 exit 0.

3. All faults caught; each exit 101, restored after. The squad_floor_seasons failure above also appeared in all six (same message), so it is not counted as a catch.

- a (passed=6208 failed=3), `squad_planning::filling_a_place::tests::`
  - `a_match_on_the_years_last_day_does_not_cost_a_keeper_his_last_chance`
  - `a_weekly_review_can_sign_a_keeper_after_his_match`
- b (passed=6208 failed=3), same module
  - `a_club_that_already_played_today_keeps_its_academy_keeper`
  - `a_live_opponent_keeps_its_academy_keeper`
- c (passed=6209 failed=2): `delegated_renewals::tests::the_assistant_gives_the_only_rise_to_the_keeper_in_either_order`
- d (passed=6209 failed=2): `contracts::free_agent::tests::a_keeper_signed_on_his_21st_birthday_joins_as_a_senior`
- e (passed=6209 failed=2): `contracts::free_agent::tests::an_18_year_old_signed_within_budget_stays_in_the_academy`
- f (passed=6208 failed=3), db `save_manager::tests::`
  - `a_later_shortage_on_load_can_promote_the_anniversary_keeper`
  - `loading_the_morning_after_the_anniversary_keeps_the_recruit_in_the_academy`
