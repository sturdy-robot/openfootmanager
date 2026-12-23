Cloud run ss-595-a-mut2-1223g: DONE

Setup OK (apt, Rust 1.95.0, `npm ci` rc=0 per tree). OLD `ae51527ee9591b569dda370a99452a2c10426b2a`, NEW `15149fd809e4373927e9e3ea08ce76c81de87abf` (merge-base a07194a). Restored after each; tree clean.

Commands: fixture = `cargo test -p ofm_core --lib the_frontend_fixture`; parity = vitest `schemaParity.test.ts`; wire = `cargo test --test wire_types`; regen = same with OFM_UPDATE_TS_TYPES=1; build = `npm run build`.

Fixture's test: `the_frontend_fixture_lists_every_field_every_definition_serializes`; wire's failing test below: `the_checked_in_typescript_matches_the_rust_wire_types`.

Unmutated: OLD fixture rc=0 (1 passed, 2646 filtered out), parity rc=0 (9 passed). NEW build rc=0, wire rc=0 (9 passed).

T1 adaptations: mod.rs parses `legs`; test literals/JSON in mod.rs, package.rs become strings.
- OLD: fixture rc=0 (1 passed), parity rc=0 (9 passed). GREEN.
- NEW, first try: E0308 at schema_fields.rs:134 (wire/regen rc=101, not evidence). Changed that sample to `Some("2".into())`:
  - wire rc=101: `out of date: FallbackLeagueConfig.ts` (8 passed, 1 failed)
  - regen rc=0; build rc=2: TS2322 MetadataForm.tsx(312,50), helpers.test.ts(376,44), (383,72)

T2:
- OLD: fixture rc=0, parity rc=0 (9 passed). GREEN.
- NEW: wire rc=101 `out of date: SelectorKind.ts`; regen rc=0; build rc=2: TS2367 CompetitionForm.tsx(130,31); TS2322 helpers.test.ts(205,33), helpers.ts(123,3)

T3 (test literals in competition_def.rs, package_editor.rs got `cities: None`):
- `cargo test -p ofm-cli --no-run` rc=101: E0063 missing field `cities`, schema_fields.rs:264
- filled `Some(vec!["x".into()])`, `--no-fail-fast`: rc=101, 29 passed, 2 failed (cli_output 5 passed): `the_annotated_schema_documents_every_field_of_the_definition`, `the_schema_reference_documents_every_field_of_the_definition`, both naming `competition: participants.selector.cities`

`generator::scaffold` baseline rc=0, 15 passed.
T4: rc=101, 14 passed, 1 failed: `no_template_writes_a_field_its_definition_lacks` (`["format.clubs"]`)
T5: rc=101, 14 passed, 1 failed: `every_template_offers_every_top_level_field_of_its_definition` (`["nameKey"]`)

All results matched expectations.
