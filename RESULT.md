Cloud run mcp1: PARTIAL

Setup worked: apt deps installed; Rust 1.95.0 (pinned); Node v22.23.5; `npm ci` ok; ensure-page-fixture ok. Tip f592091e on e6580b9e on develop 513b47c1; `git rev-list --count HEAD..FETCH_HEAD` = 0 (no merge). No code was changed; tree clean (`git status --short` empty) after every step.

1. RED (e6580b9e)
- `cargo test --lib --features mcp squad`: exit 101, DOES NOT COMPILE (18 errors; no test ran): E0425 "cannot find function `squad_auto_set_pieces` / `squad_set_formation` / `squad_set_starting_xi` / `squad_set_play_style` / `squad_set_match_roles` / `squad_set_player_role` in module `tools_impl::squad`" (src/mcp_server/tools.rs:712, 735 ...) plus 12x E0277 "size for values of type `str` cannot be known" (tools.rs:363, in real_tool! "squad_auto_set_pieces" etc). So the red commit's squad.rs lacks those functions; the four squad tests did not fail by assertion.
- `-p mcp-results`: exit 0; 27 passed, 0 failed (`a_slot_move_and_the_slots_of_the_overview_read_back` ok).

2. PREFLIGHT on f592091e (all exit 0)
- fmt --check ok; clippy -D warnings ok; clippy --features mcp ok.
- workspace tests --no-fail-fast: 110 suites, 5596 passed, 0 failed, 72 ignored.
- `--lib --features mcp`: 970 passed, 0 failed, 1 ignored. Squad tests all ok: a_refused_move_keeps_the_key_saves_nothing_and_tells_nobody, a_vacant_slot_can_be_moved_and_has_no_player, the_overview_lists_the_slots_an_agent_can_move, the_tool_moves_a_slot_as_the_screen_does.
- tsc ok; lint: 156 infos, 0 errors; format:check ok; knip ok (2 config hints); build ok; vitest src/i18n: 13 files, 99 tests passed; npm test: 484 files, 5235 tests passed, 0 failed.

3. MUTANTS (each restored; `cargo test --lib --features mcp squad`, 62 tests)
- (a) drop emit: CAUGHT by the_tool_moves_a_slot_as_the_screen_does (61 passed, 1 failed).
- (b) empty slots: CAUGHT by the_overview_lists_the_slots_an_agent_can_move (61 passed, 1 failed).
- (c) drop move: CAUGHT by 4: a_refused_move_keeps_the_key_saves_nothing_and_tells_nobody, a_vacant_slot_can_be_moved_and_has_no_player, the_tool_moves_a_slot_as_the_screen_does, the_overview_lists_the_slots_an_agent_can_move (58 passed, 4 failed).

4. mcp-e2e foundation
- Plain run: exit 0, 0 passed, 9 ignored (need binary + display).
- Built `--features mcp --bin openfootmanager`, ran under xvfb-run `-- --ignored --test-threads=2`: exit 101, 8 passed, 1 failed in 44.95s. FAILED `catalog_matches_the_live_server` (foundation.rs:191): "match_set_shootout_order: no typed method" (only problem listed). The tool is in tools.rs but not in mcp-e2e/src/tools.rs CATALOG; the same absence exists on develop 513b47c1, so it predates the job. squad_set_slot_position is typed in the e2e catalog (3 matches).
