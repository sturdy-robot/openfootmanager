Cloud run w595-contract-2-q1-30dec: DONE

`quality:check` exit 1 means the script does not exist, not a failed check.

Tip bf4eba065, base develop eed51293d. Setup worked (Rust 1.95.0, `npm ci`). Cargo used `src-tauri/Cargo.toml`.

## 1. Tip
| command | exit | result |
|---|---|---|
| npm run build | 0 | |
| npm test | 0 | 613 files, 7242 tests passed |
| npm run lint | 0 | |
| npm run format:check | 0 | |
| npm run quality:check | 1 | `Missing script: "quality:check"` (not in package.json) |
| npm run knip (extra) | 0 | |
| cargo fmt --all --check | 0 | |
| cargo clippy --workspace --all-targets --locked -D warnings | 0 | |
| cargo test --workspace --locked --no-fail-fast | 0 | 9118 passed, 0 failed, 104 ignored |
| cargo test --lib --features mcp --locked --no-fail-fast | 0 | 1653 passed, 0 failed, 1 ignored |

No test failed.

## 2. Each commit (all exit 0)
clippy `--all-targets -D warnings` and tests of ofm_core + ofm-cli; build + vitest (PackageEditor, i18n) where src/ changed.

| commit | cargo passed/failed/ignored | vitest tests |
|---|---|---|
| 836ad6497 | 5576/0/9 | 610 |
| 65111e18f | 5581/0/9 | - |
| 796d6a68f | 5586/0/9 | - |
| b22b00baa | 5587/0/9 | - |
| 7d5e44b01 | 5588/0/9 | 611 |
| 88f999de2 | 5588/0/9 | 617 |
| ce24ed59c | 5588/0/9 | 620 |
| bf4eba065 | 5588/0/9 | - |

## 3. Same worlds: identical
Throwaway season-harness examples, seeds 1..30.
- Built-in world (440 clubs, no Colombia), opening years 2027 and 2033: all fixtures (dates, pairs, matchday) identical in 60/60. World JSON identical in 60/60 once keys are sorted and random `metadata.world_id` dropped (raw bytes differ in both respects: `world_id` is `Uuid::new_v4()` on develop and tip, and key order is unsorted in both builds).
- Argentina + Colombia (Colombia added by copying Argentina's nation config), 20 and 29 clubs a division, 2033 and 2034, career in AR and in CO: 360 files (world JSON and fixtures), 0 differ.

## 4. ofm-cli validate
Patch that fits only after merging: 26 ENG + 2 FR clubs, `allInRegion europe`, 2 legs; base `base-moves` puts FR in Asia. Passes alone (not judged) and with `--base`. Control `base-plain` (no move):
```
$ ofm-cli validate patch-fits
Validating patch-fits...
✓ Valid — 28 teams, 0 players, 1 competitions, 0 countries, 0 confederations
exit=0
$ ofm-cli validate patch-fits --base base-moves
Validating patch-fits...
✓ Valid — 28 teams, 0 players, 1 competitions, 0 countries, 0 confederations
exit=0
$ ofm-cli validate patch-fits --base base-plain
Validating patch-fits...
✗ 1 error(s):
  league.json be.error.package.tooManyLeagueLegs (name=League A, clubs=28, legs=2, maxLegs=1, competition=league-a)
exit=1
```
Other cases (`patch` is the reverse, "base lengthens": 2 clubs on a base of 18, 3 legs; `argentina-56`: 1 leg, 1 Feb to 31 Jul):
```
$ ofm-cli validate argentina-56
Validating argentina-56...
✓ Valid — 56 teams, 0 players, 1 competitions, 0 countries, 0 confederations
exit=0
$ ofm-cli validate twenty-3legs
Validating twenty-3legs...
✗ 1 error(s):
  competitions/c.json be.error.package.tooManyLeagueLegs (name=League A, clubs=20, legs=3, maxLegs=2, competition=league-a)
exit=1
$ ofm-cli validate patch
Validating patch...
✓ Valid — 2 teams, 0 players, 1 competitions, 0 countries, 0 confederations
exit=0
$ ofm-cli validate patch --base base
Validating patch...
✗ 1 error(s):
  competitions/c.json be.error.package.tooManyLeagueLegs (name=League A, clubs=20, legs=3, maxLegs=2, competition=league-a)
exit=1
$ ofm-cli validate ignored-field
Validating ignored-field...
✓ Valid — 4 teams, 0 players, 1 competitions, 0 countries, 0 confederations
! 1 warning(s):
  competitions/c.json be.warning.package.selectorFieldIgnored (id=league-a, field=sourceCompetition, kind=allInCountry)
exit=0
$ ofm-cli validate version
Validating version...
✗ 1 error(s):
  world.json be.error.package.unreadableGameVersion (value=0.3)
exit=1
```

## 5. Faults: 11/11 caught
Rust faults ran tests of ofm_core, ofm-cli, openfootmanager; TS faults ran vitest PackageEditor, WorldEditor page, i18n. Worktree clean afterwards.

**f1 matchday_gap (2,2)** (exit 101, 5 failed):
- an_opening_half_has_its_own_limit_of_clubs
- an_opening_half_is_judged_by_the_days_between_its_rounds
- an_opening_half_of_two_legs_is_told_that_one_would_fit
- the_generated_halves_finish_inside_their_separate_windows
- odd_divisions_fit_their_bye_rounds_inside_both_windows

**f2 maxLegs without .max(1)** (exit 101, 1 failed):
- an_opening_half_of_two_legs_is_told_that_one_would_fit

**f3 maxClubs rounds+1** (exit 101, 1 failed):
- an_opening_half_has_its_own_limit_of_clubs

**f4 is_patch -> false** (exit 101, 3 failed):
- a_base_can_fill_the_groups_of_a_patch_cup
- a_base_that_shortens_a_patch_league_makes_it_valid
- a_patch_selector_is_judged_in_the_merged_world

**f5 is_patch -> true** (exit 101, 8 failed):
- pack_rejects_invalid_resolved_group_qualification
- the_reference_gives_the_most_legs_each_league_can_have
- a_base_that_lengthens_a_patch_league_makes_it_invalid
- a_patch_selector_is_judged_in_the_merged_world
- a_selector_is_judged_by_the_clubs_it_finds
- package_group_qualification_uses_the_final_composed_field
- public_world_loader_rejects_incompatible_group_qualification
- public_world_loader_rejects_singleton_groups

**f6 dependency_ids source_competition** (exit 101, 1 failed):
- an_ignored_source_makes_no_dependency

**f7 validate_selector exclude_competitions** (exit 101, 1 failed):
- an_ignored_field_is_never_an_error

**f8 world_io .all(false)** (exit 101, 1 failed):
- a_package_without_competitions_still_builds_however_many_clubs_it_has

**f9 errors.retain deleted** (exit 101, 2 failed):
- an_unreadable_game_version_does_not_stop_a_career_from_a_directory
- a_career_starts_from_a_directory_with_an_unreadable_game_version

**f10 parseInt count** (exit 1, 5 failed):
- saves '1e2' clubs as 100
- saves '-1' clubs as +0
- saves '4.6' clubs as 5
- saves '99999999999' clubs as 4294967295
- leaves no number behind that cannot be saved

**f11 of excluded** (exit 1, 2 failed):
- keeps an unticked competition of the base listed and focused
- lists an unticked competition of the base after a change of kind
