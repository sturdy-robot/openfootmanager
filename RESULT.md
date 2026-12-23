Cloud run engine-794-d-23dec: DONE
SHA mismatch: ran branch tip a2c4b943581aae39f70f8dfaa77806187f39877f. The named 0e0c94140 lacks b1449d0b and DepartedContender.ts; the tip has both and descends from it. 0e0c94140 itself was not tested.
Setup OK (apt, Rust 1.95.0, npm ci). No code fixes. Local: Node 22 (CI: 24), debuginfo/incremental off.

**Targeted (all exit 0)**, no OFM_UPDATE_TS_TYPES, tree clean after:
- `--test wire_types`: 9 passed, 0 failed, 480s
- `end_of_season_tests`: 169 passed, 0 failed, 92s
- `db league_awards_after_retirement`: 1 passed, 0 failed, 68s
- `--lib --features mcp ...season`: 15 passed, 0 failed, 1169 filtered out, 157s

**Revert checks** (all four commands each; all CAUGHT; unlisted ones exit 0):
- a: eos exit 101, 168/1: `league_awards::a_retiree_wins_nothing_in_a_league_he_did_not_play_in`
- b (league list emptied from message): mcp exit 101, 14/1: `a_miss_names_the_leagues_that_have_awards`
- c (returns empty awards): mcp exit 101, 13/2: `a_leagues_recorded_awards_are_read`, `a_miss_names_the_leagues_that_have_awards`
- c variant (always the miss error): mcp exit 101, 14/1: `a_leagues_recorded_awards_are_read`

**Preflight (all exit 0)**
- fmt 3s; clippy 89s; clippy mcp 61s
- workspace test 679s: 6317 passed, 0 failed, 80 ignored (summed over 121 result lines)
- lib mcp 102s: 1183 passed, 0 failed, 1 ignored
- npm ci; biome 2.5.5; fixture:pages 187s; lint; format:check; knip; build; tsc --noEmit
- npm test 410s: 527 files, 5745 tests passed
- vitest src/i18n: 14 files, 101 tests passed
