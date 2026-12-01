Cloud run v-online-a: PARTIAL

Setup: worked (apt libs, Rust 1.95.0 via rust-toolchain.toml, `npm ci` exit 0 — re-run at 3cf960bb because package.json differs from the start commit; my first vitest run on a stale install failed on missing @tauri-apps/plugin-log). Fetched origin feat/online-features-setting = e283e854; upstream develop = e128a84b.

**Headline: the Rust test targets do not compile at b9c4220c or e283e854.** `src/commands/report.rs:909`: `error[E0425]: cannot find value ONLINE_OFF_ERROR in this scope` (test module lacks `use crate::application::online::ONLINE_OFF_ERROR;`).

A1 (93632a97): `--lib online` / `commands::report` / `commands::settings` all exit 101 with that same E0425, so no per-test result (the four expected tests never ran). `--test online_gate` exit 0 (3 passed). `--test backend_keys` exit 101: every_backend_key_a_player_can_see_exists_in_en_json FAILED (application/online.rs: be.error.online.off), 12 passed.
A2 (b9c4220c): the three `--lib` commands exit 101, same E0425. online_gate exit 0; backend_keys exit 0.
A3 (3cf960bb) vitest exit 1, 3 failed / 182 passed (185): Settings.test.tsx "Settings: online features > starts off and saves online features on when the player turns them on"; ReportBugModal.online.test.tsx "does not reach the hub, and offers to turn online features on" and "turns online features on from the dialog, then offers to send".
A4 (e283e854) exit 0, 16 files / 185 passed.

B: merge of develop into e283e854 = "Already up to date"; merged sha e283e854 (clean, no merge commit).
1. format:check 0; lint 0; knip 0; build 0; npm test 0 (482 files, 5164 tests passed).
2. cargo fmt --check 0.
3. clippy -D warnings: exit 101 (E0425 above); with --features mcp: 101, same.
4. workspace test --no-fail-fast: 101, E0425, nothing ran; --lib --features mcp: 101, same.

Extra baseline (temporary one-line import added to report.rs, reverted): lib 777 passed/0 failed/1 ignored; workspace 5587 passed/0 failed/70 ignored; --lib --features mcp 965 passed/0 failed/1 ignored; clippy (both) 0; fmt 0.

C (all with that import fix applied, since unfixed they fail on E0425; all reverted, tree clean):
1. ensure_online → always Ok: 3 failed, 774 passed: application::online::tests::the_network_is_refused_while_online_features_are_off, commands::report::tests::an_upload_with_online_features_off_is_refused, commands::report::tests::the_report_config_is_not_fetched_while_offline.
2. (fallback form: always fetch when endpoint Some) 1 failed, 23 passed: the_report_config_is_not_fetched_while_offline.
3. sneaky() in settings.rs: only_the_gated_module_uses_the_http_client FAILED (2 passed).
4. reqwest in db/Cargo.toml (no --locked): only_the_gated_client_can_reach_the_network FAILED ("crates/db/Cargo.toml declares reqwest, which can reach the network without the online gate"); manifest/Cargo.lock restored.
5. useReportEnvironment guard deleted: 2 failed / 119 passed (the two ReportBugModal.online tests).
6. ping() in logger.ts: onlineGate.test.ts "makes no network call of its own" FAILED: expected [ './lib/logger.ts' ] to deeply equal [].
