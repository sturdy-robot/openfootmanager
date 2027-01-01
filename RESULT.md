Cloud run w1837-3-q3-30dec: DONE

Source `2e419b53`, Rust 1.95.0, setup OK; `npm ci` not run (Rust only).

**Compile errors: none; no diff** (`--no-run` exit 0: 2m53s, 1m11s).

**Baseline**, both with `--locked --no-fail-fast`
- `-p ofm_core --lib`: exit 0, 3496/0/1 (passed/failed/ignored).
- `-p season-harness --test career_start`: exit 101, 9/1/0. Failure (E) `englands_season_under_way_ends_once_in_an_argentine_career`: "managers-take-their-league-season: ... 19 matches on his record after the rollover, expected 38". Also at `9fe8bfcc3`, `f0a811555`.

**MISSED: j, k** (core 3496/0/1; harness only E). E stops at line 214 in every run, so its closed-once and one-record asserts never ran: the harness could not use them.

**Caught** (core passed/failed; harness passed/failed, beyond E; U=`world::season_under_way::tests`, H=`history::career_tests`, F=`world::foundations::tests`)
- a 3494/2, 8/2: `schedule::tests::a_brazilian_career_has_a_preseason_with_a_cup_under_way`, `schedule::tests::a_continental_cup_under_way_takes_no_preseason_away`; harness `an_argentine_career_has_its_own_season_ahead`
- b 3495/1, 9/1: `U::an_august_league_is_in_last_years_season_until_its_last_round`
- c 3494/2, 9/1: `U::the_leagues_around_the_opening_day_are_each_in_their_own_season`, `world::build::tests::odd_divisions_fit_their_bye_rounds_inside_both_windows`
- d 3495/1, 9/1: `U::a_country_is_in_one_season_at_a_time`
- e 3495/1, 9/1: `U::a_continental_cup_is_in_the_season_of_its_clubs`
- f 3495/1, 9/1: `U::a_career_that_opens_later_in_the_year_opens_as_it_always_did`
- g 3491/5, 8/2: `H::an_argentine_start_leaves_europe_two_played_seasons`, `U::a_continental_cup_is_in_the_season_of_its_clubs`, `U::a_country_is_in_one_season_at_a_time`, `U::an_august_league_is_in_last_years_season_until_its_last_round`, `U::the_leagues_around_the_opening_day_are_each_in_their_own_season`; harness `an_argentine_career_finds_englands_season_under_way`
- h 3493/3, 9/1: `H::a_brazilian_start_leaves_europes_players_two_played_seasons`, `H::a_brazilian_start_remembers_no_season_still_being_played`, `H::an_argentine_start_leaves_europe_two_played_seasons`
- i 3488/8, 8/2: `board_preview::tests::a_brazilian_start_in_july_shows_what_the_board_then_asks`, `career::tests::a_brazilian_club_shows_its_board_mandate_before_and_after_the_career_opens`, `generator::competition_def::tests::a_march_start_follows_an_october_opening`, `H::a_brazilian_start_leaves_europes_players_two_played_seasons`, `H::a_brazilian_start_remembers_no_season_still_being_played`, `H::an_authored_career_gets_no_season_twice_after_a_brazilian_start`, `F::brazil_foundations_use_the_2026_calendar_and_regional_state_series`, `F::management_date_rebuild_preserves_authored_competition_identity`; harness `english_and_brazilian_careers_open_as_they_always_did`
