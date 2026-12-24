Cloud run ss-595-u3c-1224: DONE

All passed. No compile errors or test failures; no code changes.

Heads: `feat/package-unknown-fields` `962458801446ef7d9aaaa5268bbea7f024b64cf5`; `up-develop` `be04abccf353e485d467211cd99e969289b405b3`. Merge exit 0, "Already up to date."

Setup worked: apt exit 0; Rust 1.95.0 auto-installed; Biome 2.5.5.

B:
- `npm ci`: 0, 8s
- `npm run build`: 0, 206s
- `npm run lint`: 0, 1s ("Found 161 infos.")
- `npm run format:check`: 0, 1s
- `npm run knip`: 0, 2s (2 configuration hints)
- `npm test`: 0, 372s; 529 files passed (529), 5776 tests passed (5776)
- `npm exec --no -- vitest run src/i18n`: 0, 13s; 14 files, 101 tests passed

A (inferred: the job defined M but listed no A, so I ran preflight's backend gates). M = `--locked --manifest-path src-tauri/Cargo.toml`:
- `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check`: 0, 3s
- `cargo test M --workspace --no-fail-fast`: 0, 1296s; 6441 passed, 0 failed, 80 ignored (122 result lines)
- `cargo test M --lib --features mcp --no-fail-fast`: 0, 318s; 1212 passed, 0 failed, 1 ignored
- `cargo clippy M --workspace --all-targets -- -D warnings`: 0, 348s
- same with `--features mcp`: 0, 70s

Cargo logs contain "warning: failed to parse serde attribute" (e.g. `alias = "first_season"`); clippy still exits 0.

Not run: mutants on the diff, `audit:i18n`.
