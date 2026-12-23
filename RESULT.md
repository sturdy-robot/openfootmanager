Cloud run ss-592-pr2d-1223c: DONE

Setup: worked (apt exit 0, Rust 1.95.0 installed from rust-toolchain.toml, `npm ci` exit 0).

Heads:
- origin/fix/mcp-press-youth-new-career: a1e50e96ed95197e3092ee508151faec882c06ef (matches expected a1e50e96e)
- up-develop: 71abb2dc15240921c62b9affbd17747d6d214268
- `git merge --no-edit up-develop`: exit 0, no conflicts; local merge 160680e87e66ac109448a329e3a1b66a6386246b (not pushed). A and B ran on this merge.

A.
- `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check`: exit 0, 3s
- `cargo clippy --locked --manifest-path src-tauri/Cargo.toml -p openfootmanager --all-targets --features mcp -- -D warnings`: exit 0, 351s (`Finished ... in 5m 51s`).
  - 6 `warning: failed to parse serde attribute` lines, each with `note: ts-rs failed to parse this attribute. It will be ignored.` Attributes: `alias = "first_season"` (domain/src/competition_calendar.rs:70), `alias = "judging_ability"` and `alias = "judging_potential"` (domain/src/staff.rs:80, 82). They did not fail `-D warnings`.

B.
- `cargo test --locked --manifest-path src-tauri/Cargo.toml --lib --features mcp`: exit 0, 736s
  - `running 1188 tests`
  - `test result: ok. 1187 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 28.34s`
  - Ignored: `commands::game::tests::perf_baseline` (perf harness)

No failures. No code changed. The job mentions a step C but defines none, so nothing was run for it.

This result branch is based on the session's starting commit ae5e94e7c, not on the tested merge.
