Cloud run w1839-5-q2-30dec: DONE

CORRECTED (replaces an earlier push saying "Compile fixes: none").

**Compile fix: one TS error.** `npm exec --no -- tsc --noEmit` on 3b8fd6e exit 2 (so `npm run build` fails there): finalTableCase.ts(6,7) TS2322, fixture `player_roles` not assignable to `TeamData`. With this diff tsc exit 0; vitest src/dev + tournaments 371 passed. Faults below ran without it.
```diff
--- a/src/dev/pageHarness/finalTableCase.ts
+++ b/src/dev/pageHarness/finalTableCase.ts
-const game: GameStateData = gameState;
+const game = gameState as unknown as GameStateData;
```
**MISSED: none (16/16 caught). Baseline test failures: none.** Tree 3b8fd6e, Rust 1.95.0, Node 24.24.0, apt and npm ci exit 0. Rust compiled unchanged.

**Rust** (`-p ofm_core --lib`: 388 passed, exit 0; app `info`: 71 passed, exit 0). Faults exit 101. ft = end_of_season::final_table::tests, sl = slices::final_table::tests.
- a 1 fail: ft::a_friendly_does_not_bring_the_new_table_back
- b 1: ft::a_save_that_counted_its_seasons_shows_the_last_of_them
- c 12: 7 ft, 4 sl, closing::a_league_closed_by_the_day_shows_its_final_table_until_it_kicks_off
- d 1: ft::a_league_whose_last_season_was_not_kept_shows_its_own_table
- e 2: ft::a_promoted_clubs_table_is_the_one_it_finished_in_until_it_plays; sl::tournaments_opens_on_the_league_a_promoted_club_finished_in
- f 4: ft::a_result_in_one_half_ends_last_season_for_both, ft::the_first_result_of_the_new_season_brings_its_table_back, sl::tournaments_is_told_which_leagues_show_a_final_table, closing (as c)
- h 1: sl::a_final_table_carries_no_transfers
- i 1: sl::tournaments_is_told_which_leagues_show_a_final_table
- g 1: info::competition_mirror_tests::the_own_standings_of_a_promoted_club_are_the_league_it_finished_in (ofm_core 388 ok)

**Frontend** (fixture 0, 206s; vitest 147 files, 1856 passed, exit 0). Faults exit 1. TT = TournamentsTab.finalTable.test.
- k 1: TT "keeps the final table and an open report when a day passes"
- l 1: TT "shows no table of zeros while the final table loads or after it fails"
- m 1: TT "picks up a season ended on the same day"
- n 1: TT "heads the awards with the season they are of"
- o 8: 6 TT, ScheduleTab.finalTable "keeps a league it does not follow open when it is renewed", useTournamentsData "offers an unfollowed league for its final table"
- p 2: TT "shows the manager's own final table through preseason"; harnessPages tournaments
- q 7: 6 TT; harnessPages tournaments

**Layout check:** no workflow runs it and it has no page filter, so ran it whole against `npm run dev`: exit 0, 429s, "77 of 77 cases pass". No schedule case exists.

**Shots** (shots/). No horizontal overflow or clipping detected; panels and sidebar scroll vertically.
- a, b: only below-fold rows cut.
- c: league Select's chevron detached (x=864; button ends x=321). Header fills the window, table needs scrolling (see -scrolled-to-tabs). Sidebar icon half cut.
