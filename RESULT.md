Cloud run ss-595-u3b-1224: DONE

No compile errors, no test failures, no code changes.

**Heads**
- origin/feat/package-unknown-fields: `962458801446ef7d9aaaa5268bbea7f024b64cf5` (matches)
- up-develop: `be04abccf353e485d467211cd99e969289b405b3`
- `git merge --no-edit up-develop`: `Already up to date.`, exit 0

**Setup** (worked)
- apt-get update + install: exit 0
- Rust 1.95.0 auto-installed (clippy 0.1.95, rustfmt 1.9.0)
- `npm ci`: exit 0
- Extra step: `npm run build` (to create `dist/` before compiling Tauri): exit 0

**A** (M = `--locked --manifest-path src-tauri/Cargo.toml`)
1. `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check`: exit 0, 4s, no output
2. `cargo clippy M -p openfootmanager --all-targets --features mcp -- -D warnings`: exit 0, 349s
   - `Finished `dev` profile [optimized + debuginfo] target(s) in 5m 48s`
3. `cargo test M --lib --features mcp`: exit 0, 779s
   - `Finished `test` profile [optimized + debuginfo] target(s) in 12m 25s`
   - `running 1213 tests`
   - `test result: ok. 1212 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 32.68s`
   - Ignored: `commands::game::tests::perf_baseline` (perf harness)

The clippy and test logs each contain 12 lines of `warning: failed to parse serde attribute` (ts-rs: "It will be ignored"). They did not fail clippy. Attributes named (no file:line given): `alias =` "finance_range", "first_season", "judging_ability", "judging_potential", "kit_pattern", "play_style", "reputation_range", "short_name", "stadium_name"; `remote = "Self"`; `serialize_with =` "crate::wire::messages_for_reader", "crate::wire::players_for_reader".

Result branch is based on the session start commit `ae5e94e7c`; the tested head is the one above.
