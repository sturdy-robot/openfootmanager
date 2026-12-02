Cloud run board-pr2-display: PARTIAL

Setup: worked (apt libs, Rust 1.95.0 via rust-toolchain.toml, `npm ci` exit 0). Biome 2.5.5.
Sources: origin `feat/club-ovr-display` @ 6f97a1be; merged `upstream/develop` (clean, no conflicts, merge commit). Merged HEAD 93c6b2cb8beae410efc3a1f6bda6333986228a79.

Preflight (merged tree, nothing fixed):
- a. fmt --check: exit 0
- b. clippy: exit 101. `error: function club_strength is never used` at crates/ofm_core/src/catchup.rs:37:15 (dead-code, -D warnings). Only its own doc comments reference it; likely a semantic conflict between this branch and upstream.
- c. clippy --features mcp: exit 101, same error.
- d. workspace tests --no-fail-fast: exit 101. 5653 passed, 3 failed, 72 ignored (111 suites). Failing, all in ofm_core end_of_season_tests, `left: "0"`, `right: "2"` (assert_eq):
  - the_season_preview_covers_the_users_division_only (tests/end_of_season_tests.rs:569)
  - a_relegated_users_season_preview_covers_the_division_they_drop_into (:590)
  - a_sacked_managers_season_preview_covers_his_last_clubs_league (:645)
- e. --lib --features mcp: exit 0, 997 passed, 0 failed, 1 ignored.
- f. wire types match (wire_types tests passed).
- g. biome 2.5.5; format:check exit 0 (1152 files).
- h. lint: exit 0 (156 infos, no errors).
- i. knip: exit 0 (2 config hints only).
- j. build: exit 0.
- k. npm test: exit 1. 1 failed | 5289 passed (5290); 1 failed file of 487. FAIL src/dev/pageHarness/harnessPages.test.tsx > "asks for no command the fixture cannot answer: home": `expected [ 'get_team_card' ] to deeply equal []` (page harness has no answer for "get_team_card"; Home now calls it).
- l. vitest src/i18n: exit 0, 13 files, 99 tests passed.

Revert checks (each restored; no tracked files modified afterwards):
- R1 (slices_teams_tests): FAILED: reserves_do_not_drag_a_clubs_ovr_down (expected), plus cards_include_roster_stats_and_league_position, roster_stats_use_only_team_members. 28 passed, 3 failed.
- R2 (team_selection lib): FAILED: a_club_is_shown_with_its_club_ovr_not_its_roster_mean (expected), plus before_a_career_every_club_is_rated. 14 passed, 2 failed.
- R3 (HomeTab.test.tsx): FAILED: "shows the club's Club OVR from the backend, not the roster's average" (expected), plus "shows the squad fitness the backend reports", "gives the squad overview the backend's tone for the average", "keeps youth academy players out of first-team home summaries". 4 failed, 5 passed.
- R4 (HomeSquadOverviewCard.test.tsx): FAILED: "writes an unrated club's Club OVR as a dash" (expected, the only failure). 5 passed.
All four predicted failures occurred; none UNEXPECTED.
