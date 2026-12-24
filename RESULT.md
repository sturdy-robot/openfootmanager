Cloud run ss-595-u3a-1224: DONE

All steps passed. No code changed, no compile fix needed.

- Setup: apt install exit 0; `npm ci` exit 0; Rust/cargo 1.95.0 (auto-installed).
- Heads: origin/feat/package-unknown-fields `962458801446ef7d9aaaa5268bbea7f024b64cf5` (matches); up-develop `be04abccf353e485d467211cd99e969289b405b3`.
- `git merge --no-edit up-develop`: "Already up to date.", exit 0.

M = `--locked --manifest-path src-tauri/Cargo.toml`

- `cargo clippy M --workspace --all-targets -- -D warnings`: exit 0, 358s (`Finished ... in 5m 57s`). It printed 24 `warning: failed to parse serde attribute` ("ts-rs failed to parse this attribute. It will be ignored."), e.g. `alias = "first_season"`, `alias = "judging_ability"`, `alias = "judging_potential"`. These did not fail the run.
- `cargo test M --workspace --no-fail-fast`: exit 0, 1144s. 122 `test result` lines: 6441 passed, 0 failed, 80 ignored. Same 24 ts-rs warnings.
- `git status --short`: empty; no generated file changed.
- `cargo install cargo-machete --locked`: **exit 101**, 55s. 0.10.1 does not build on 1.95.0:
  `error[E0658]: use of unstable library feature `path_is_empty``
  `--> .../cargo-machete-0.10.1/src/discover_manifest.rs:22:17`
  This is a tool install failure, not a repo failure.
- `cargo install cargo-machete --version 0.9.2 --locked` (version CI pins): exit 0, 60s.
- `cargo machete src-tauri`: exit 0. "cargo-machete didn't find any unused dependencies in src-tauri. Good job!"

Result branch is based on `962458801`.
