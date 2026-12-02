Cloud run board-pr2d-display: DONE

Setup: worked (apt libs installed, Rust 1.95.0 via rust-toolchain.toml, `npm ci` ok). Source: origin feat/club-ovr-display @ ea6df902a7bddc58c379d312d499ae45903e3c9f; `git merge --no-edit upstream/develop` merged cleanly (no conflicts). Tested HEAD: ac1bb5086eeeaf1dd5c0efa25f13f2f699faae62 (merge commit, local only).

Preflight (nothing fixed):
- a. cargo fmt --check: exit 0
- b. clippy -D warnings: exit 0 (only ts-rs "failed to parse serde attribute" warnings, not denied)
- c. clippy --features mcp -D warnings: exit 0
- d. cargo test --workspace --no-fail-fast: exit 0; 5674 passed, 0 failed, 72 ignored (summed over all "test result" lines)
- e. cargo test --lib --features mcp: exit 0; 999 passed, 0 failed, 1 ignored
- f. wire types match (wire_types tests passed in d)
- g. biome --version: 2.5.5; format:check exit 0 (1156 files, no fixes)
- h. npm run lint: exit 0 (156 infos, no errors)
- i. npm run knip: exit 0 (2 config hints only: tailwindcss in ignoreDependencies; .css extension)
- j. npm run build: exit 0
- k. npm test: exit 0; 488 files passed (488), 5308 tests passed (5308)
- l. vitest run src/i18n: exit 0; 13 files, 99 tests passed

Revert checks (each restored; `git status --short` empty):
- R12 (useClubOvr.ts revision suffix removed): 2 failed | 21 passed, exactly as predicted:
  - HomeTab > asks for the Club OVR again after a same-day write
  - TeamProfile > the team profile's average rating > asks for the card again after a same-day write
- R13 (removed .round() in club_rating.rs): 6 passed, 1 failed, as predicted:
  - club_rating::tests::a_club_ovr_is_shown_rounded_to_the_nearest_whole_number

No unexpected results.
