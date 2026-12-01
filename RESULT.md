Cloud run stored590b: DONE

Branch jb = fix/exhaustive-enum-matches-590. `git log --oneline -5 --first-parent`:
53f9b250 Merge remote-tracking branch 'upstream/develop' into fix/exhaustive-enum-matches-590
d7b37d25 test(db): each repository's fallback for a name no variant has is pinned; a stray doc comment is removed (#590)
0cbe0f77 refactor(db): an enum's stored names are written once, and a variant without one fails the build (#590)
dfb5cc81 Merge pull request #1501 from sturdy-robot/fix/ru-position-abbreviations
c5abe70c Merge pull request #1493 from sturdy-robot/fix/transfer-counter-offer-error

Setup: apt packages OK. ~/.rustup 1.95.0 got corrupted by two concurrent rustup installs (my own); to delete nothing outside the checkout I installed a clean 1.95.0 into a separate RUSTUP_HOME (cargo 1.95.0, clippy 0.1.95, rustfmt 1.9.0). No env limits hit (57G free, no cargo clean).

1. `build --locked -p db`: exit 0. 3 warnings, none in db (ts-rs "failed to parse serde attribute": first_season, judging_ability, judging_potential, from domain). `fmt --check`: exit 0.
2. clippy --workspace --all-targets -D warnings: exit 0. Same with `--features mcp`: exit 0. No errors.
3. `test --workspace --no-fail-fast`: exit 0, 110 result lines, 5580 passed, 0 failed, 71 ignored; db unit 481 passed/1 ignored; backend_keys 13 passed. `--lib --features mcp`: exit 0, 957 passed, 0 failed, 1 ignored.
   `-p db -- no_variant`: exit 0, 9 matched (not 8: 8 repo tests + stored_enum), all ok:
   fixture_competition::a_fixture_competition_no_variant_names_loads_as_a_league_fixture, message_repo::a_message_name_no_variant_has_loads_as_the_default, competition_repo::a_competition_name_no_variant_has_loads_as_the_default, league_repo::a_fixture_status_no_variant_names_loads_as_scheduled, news_repo::a_news_category_no_variant_names_loads_as_an_editorial, player_repo::a_player_enum_name_no_variant_has_loads_as_the_default, staff_repo::a_staff_enum_name_no_variant_has_loads_as_the_default, team_repo::a_team_enum_name_no_variant_has_loads_as_the_default, stored_enum::a_name_no_variant_has_reads_as_none.
   git status clean (RESULT.md only); Cargo.lock diff empty.
4. Revert checks (`-p db`, exit 101 each; 480 passed, 1 failed, 1 ignored; source restored after each). Cargo stops at the first failing test binary, so db integration tests did not run in these.
   F1 team_repo: team_repo::a_team_enum_name_no_variant_has_loads_as_the_default
   F2 message_repo: message_repo::a_message_name_no_variant_has_loads_as_the_default
   F3 player_repo: player_repo::a_player_enum_name_no_variant_has_loads_as_the_default
   F4 staff_repo: staff_repo::a_staff_enum_name_no_variant_has_loads_as_the_default
   F5 league_repo: league_repo::a_fixture_status_no_variant_names_loads_as_scheduled
   F6 competition_repo: competition_repo::a_competition_name_no_variant_has_loads_as_the_default
   All six caught, each by exactly one test.
5. Final `git status --short`: only RESULT.md. Nothing fixed.
