Cloud run board-pr1b-clubovr: PARTIAL

**Setup:** worked (apt libs installed; Rust 1.95.0 via rust-toolchain.toml). No npm steps.

**Sources:** origin feat/club-ovr = 4517b26b636cf8d7a501b777b44a7998ca0adf2b. `git merge --no-edit upstream/develop` was clean (no conflicts). Merged HEAD: 57772cb7b1dc4524444e0bf0b75acc04468f9f5c.

**Preflight (merged tree; nothing fixed)**
- a. cargo fmt --check: exit 0.
- b. clippy --workspace --all-targets -D warnings: exit 101. `error[E0308]` at crates/ofm_core/tests/text_determinism_tests.rs:61:23: `strength: 40.0 + f64::from(n)` is `f64`, expected `Option<f64>`. Could not compile `ofm_core` (test "text_determinism_tests").
- c. same with --features mcp: exit 101, same error.
- d. cargo test --workspace --no-fail-fast: exit 101. The same compile error stops the build, so 0 tests ran (no totals, no test failures).
- e. cargo test --lib --features mcp: exit 101. 2 compile errors, `error[E0308]` in src/mcp_server/tools_impl/info.rs:1288 (`strength: 70.0`) and :1292 (`strength: 65.0`), expected `Option<f64>`. Cause: the branch made `PreviewClub.strength` an `Option<f64>`, and tests merged from upstream/develop still pass `f64`. 0 tests ran.

**Revert checks** (each restored; `git status --short` empty after each)
- R1: FAILED a_tired_squad_is_rated_as_if_rested (4 passed, 1 failed). As expected.
- R2: club_rating FAILED an_injured_star_counts_at_full_strength_but_not_today (4 passed, 1 failed). season_preview FAILED the_season_previews_favourite_counts_injured_players_at_full_strength (9 passed, 1 failed). As expected.
- R3: FAILED a_club_that_cannot_field_eleven_is_unrated (4 passed, 1 failed). As expected.
- R4: UNEXPECTED. No test ran: `cannot find function club_strength in module crate::catchup` at round_summary.rs:187 and :188. Upstream's round_summary.rs calls a function the branch removed, so ofm_core did not compile.
- R5: UNEXPECTED. No test ran: `error[E0308]: mismatched types` in the ofm_core lib, which did not compile, since upstream's season_preview.rs expects `f64` strength.
- R6: FAILED the_users_saved_lineup_does_not_lower_the_club_ovr (4 passed, 1 failed). As expected.
- R7: FAILED an_unrated_club_is_listed_but_never_favourite_over_a_rated_one (88 passed, 1 failed). As expected.
- R8: FAILED the_season_preview_covers_the_users_division_only, a_relegated_users_season_preview_covers_the_division_they_drop_into, a_sacked_managers_season_preview_covers_his_last_clubs_league (7 passed, 3 failed). As expected.

**Delivery note:** branch cloud-run/board-pr1b-clubovr is based on the session's starting commit (ae5e94e), as the job says, not the merged tree. Tested merged HEAD is 57772cb7b.
