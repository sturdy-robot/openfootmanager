Cloud run w595-contract-1-q1-30dec: DONE

Base `eed51293d`, tip `14cd4703e`. Setup worked (apt 0, Rust 1.95.0, `npm ci` 0). Fresh worktrees, CARGO_INCREMENTAL=0, dev/test debug=0. Cargo used `--manifest-path src-tauri/Cargo.toml`.

## 1. Tip

| command | exit | result | secs |
|---|---|---|---|
| `npm run build` | 0 | | 213 |
| `npm test` | 0 | 613 files, 7232 tests passed | 331 |
| `npm run lint` | 0 | Checked 1443 files, 155 infos | 1 |
| `npm run format:check` | 0 | Checked 1441 files | 1 |
| `quality:check` | - | no such script | |
| `cargo fmt --all --check` | 0 | | 3 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | | 259 |
| `cargo test --workspace --locked --no-fail-fast` | 0 | 150 suites, 9102 passed, 0 failed, 104 ignored | 667 |
| `cargo test --lib --features mcp --locked --no-fail-fast` | 0 | 1652 passed, 0 failed, 1 ignored | 209 |

Tree clean afterwards. `PackageRules.ts` does not differ from the exporter (`the_checked_in_typescript_matches_the_rust_wire_types` passes).

## 2. Each commit (tree at that commit; `-p ofm_core -p ofm-cli -p domain`)

Clippy: `--all-targets --locked -- -D warnings`.

| commit | clippy | test exit | passed / failed / ignored | build (src/ touched) |
|---|---|---|---|---|
| f01d85881 | 0 | 0 | 5885 / 0 / 9 | n/a |
| 9ec2493c9 | 0 | 0 | 5894 / 0 / 9 | 0 |
| 5d150a8a5 | 0 | 0 | 5897 / 0 / 9 | n/a |
| 6f383bbd5 | 0 | 0 | 5905 / 0 / 9 | 0 |
| 29657eb9c | 0 | 0 | 5910 / 0 / 9 | 0 |
| b3d9a9518 | 0 | 0 | 5914 / 0 / 9 | n/a |

## 3. Same worlds: identical

**Generated world** (identical except `metadata.world_id`):

`generate_world_data_seeded(seed, DefinitionSources::embedded_only())`, dumped as JSON by a temporary example (removed), twice per tree and seed. The only differing value, base/base, tip/tip and base/tip, is `$.metadata.world_id` (a random UUID). 440 teams, 11880 players, 2200 staff. Seed 1: 29215122 bytes on both. Seed 30: 29212004 bytes on both.

**Day-0 career** (that world has no competitions yet, so also compared): seeds 1 and 30 through `build_game_from_world_data` (opening and start year 2027, 1 July, history depth 12, fixed manager), game plus stats as JSON. 0 differing values base/base, tip/tip and base/tip. 44 competitions, 9264 fixtures, 460 standings rows (seed 1). Seed 1: 26074580 bytes on both; seed 30: 26078486 bytes on both.

## 4. League length (`ofm-cli validate`)

Base is valid in every case. Tip prints `✗ 1 error(s):` where it refuses, so each problem is reported once.

| case | base output | tip exit | tip output |
|---|---|---|---|
| a: 20 clubs, 3 legs, explicit | `✓ Valid — 20 teams, 0 players, 1 competitions, 0 countries, 0 confederations`, exit 0 | 1 | `competitions/league.json be.error.package.tooManyLeagueLegs (name=Alpha League, clubs=20, legs=3, maxLegs=2, competition=alpha-league)` |
| b: same, `allInCountry` | `✓ Valid — 20 teams, 0 players, 1 competitions, 0 countries, 0 confederations`, exit 0 | 1 | same line as a |
| b2: same, `topByReputation` count 20 | `✓ Valid — 20 teams, 0 players, 1 competitions, 0 countries, 0 confederations`, exit 0 | 1 | same line as a |
| c: 18 clubs, 3 legs | `✓ Valid — 18 teams, 0 players, 1 competitions, 0 countries, 0 confederations`, exit 0 | 0 | `✓ Valid — 18 teams ... 1 competitions` |
| d: 28 clubs, no competitions | `✓ Valid — 28 teams, 0 players, 0 competitions, 0 countries, 0 confederations`, exit 0 | 0 | `✓ Valid — 28 teams ... 0 competitions` |
| e: 55 clubs, 1 leg | `✓ Valid — 55 teams, 0 players, 1 competitions, 0 countries, 0 confederations`, exit 0 | 1 | `competitions/league.json be.error.package.tooManyLeagueClubs (name=Alpha League, clubs=55, maxClubs=54, competition=alpha-league)` |

`validate` and `pack`, base and tip, all exit 0: mini-league, classic-sixteen, academy-showcase (docs/modding/examples), authored-only-package, two-tier-package (season-harness fixtures).

The three `generator/testdata/*.ofm` are zip-reader test data, not examples. `validate` gives the same output on base and tip, exit 1: `exported-by-zip-2` and `stored-by-hand` 2 errors (missingMetadata version, license) and 2 warnings; `zstd-entry` 3 errors (readFailed and those two).

## 5. Deliberate faults: all 15 caught, none missed

Each run on its own side (Rust/docs: workspace tests; editor: `npm test` and `npm run build`); the other suites were not run once caught. Every fault restored, tree clean.

| fault | failed | failing tests |
|---|---|---|
| MAX_REPUTATION 1100 | 7 cargo | `reputation_past_the_scale_earns_what_the_scale_ends_at`, `reputation_is_clamped_within_supported_bounds`, `capacity_rises_linearly_with_reputation`, `grounds_are_quoted_to_the_hundred`, `two_clubs_of_one_reputation_differ_by_up_to_ten_percent_either_way`, `invalid_wire_values_and_team_ranges_still_fail_validation`, `the_checked_in_typescript_matches_the_rust_wire_types` |
| rounds `+ 2` | 4 cargo | `the_reference_gives_the_most_legs_each_league_can_have`, `a_field_too_large_for_one_leg_is_told_how_many_clubs_fit`, `the_default_of_two_legs_is_checked_too`, `the_limit_matches_the_schedule_the_game_makes` |
| length check deleted | 2 cargo | `the_reference_gives_the_most_legs_each_league_can_have`, `a_selector_is_judged_by_the_clubs_it_finds` |
| fallback exemption deleted | 1 cargo | `a_package_without_competitions_still_builds_however_many_clubs_it_has` |
| version check `false &&` | 2 cargo | `a_game_version_that_cannot_be_read_is_an_error`, `an_unreadable_game_version_is_refused_alike_by_every_tool` |
| VERSION_TOO_OLD severity | 2 cargo | `an_installed_package_with_an_unreadable_game_version_still_plays`, `an_unreadable_game_version_is_refused_alike_by_every_tool` |
| AllInCountry lists Count | 5 cargo | `the_annotated_schema_gives_each_selector_field_the_kinds_that_read_it`, `the_schema_reference_gives_each_selector_kind_the_fields_it_reads`, `a_kind_reads_exactly_the_fields_it_lists`, `a_count_on_a_kind_that_takes_every_club_is_named`, `the_checked_in_typescript_matches_the_rust_wire_types` |
| selector warnings deleted | 2 cargo | `a_count_on_a_kind_that_takes_every_club_is_named`, `each_ignored_field_gets_its_own_warning` |
| `includes("country")` | 3 vitest; build 0 | CompetitionForm.selectors.test.tsx: `shows the controls 'allInCountry' reads`, `shows the controls 'championsOf' reads`, `the editor can author every valid selector ('championsOf')` |
| `{ kind, ...patch }` | 6 vitest; build 0 | same file: `keeps a value the kind does not read`, `leaves out the clubs of the ticked competitions`, `the editor can author every valid selector` (`allInCountry`, `allInRegion`, `championsOf`, `topByReputation`) |
| docs: `"Physio"` deleted | 1 cargo | `the_schema_reference_lists_exactly_the_values_the_game_accepts` |
| docs: `"Striker"` row deleted | 1 cargo | `the_schema_reference_has_a_row_for_each_value_the_game_accepts` |
| FALLBACK_LEAGUE_LEGS [1, 3] | 2 cargo | `the_schema_reference_lists_exactly_the_values_the_game_accepts`, `the_checked_in_typescript_matches_the_rust_wire_types` (only docs/TS sync tests) |
| `editing.position` | 1 vitest; build 2 | `estimates attributes by the line the position table gives`; tsc TS6133 `'positions' is declared but its value is never read` |
| `// required: 2-5 char` | 1 cargo | `the_required_fields_are_those_a_package_is_refused_without` |
