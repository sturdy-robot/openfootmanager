Cloud run board-10a-clippy-15dec: DONE

Setup: worked. apt libs installed (exit 0); Rust 1.95.0 (rust-toolchain.toml) with clippy+rustfmt present. No Node used.

## Tree
- Checked out origin/feat/board-explanation (detached) = `5156de23e2bc222c9011408c933552cab906ccde` (matches expected).
- `git diff --stat a7befdc1b HEAD`:
```
 .../crates/ofm_core/src/board_judgement/mod.rs     |  2 +-
 src/store/generated/AmbitionFactorView.ts          |  3 ++
 src/store/generated/AmbitionView.ts                |  7 ++++
 src/store/generated/BoardExpectationView.ts        | 40 ++++++++++++++++++++++
 src/store/generated/BoardPressureView.ts           | 11 ++++++
 src/store/generated/ExpectationBasis.ts            | 27 +++++++++++++++
 src/store/generated/MandatePace.ts                 | 15 ++++++++
 src/store/generated/MandateProgress.ts             | 27 +++++++++++++++
 src/store/generated/MandateScope.ts                |  6 ++++
 src/store/generated/WarningCause.ts                |  7 ++++
 10 files changed, 144 insertions(+), 1 deletion(-)
```

## Results (from src-tauri/)
| Command | Exit | Decisive lines |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | no output |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | 0 | 0 errors, 0 clippy lints; finished in 5m 46s |
| same `--features mcp` | 0 | 0 errors, 0 clippy lints; finished in 1m 05s |
| `cargo test --locked --test wire_types` | 0 | 9 passed; 0 failed; 0 ignored (0.18s) |
| `cargo test --locked -p ofm_core --lib board` | 0 | 191 passed; 0 failed; 2471 filtered out (0.16s) |
| `cargo test --locked --lib --features mcp --no-fail-fast` | 0 | 1136 run: 1135 passed; 0 failed; 1 ignored (20.73s) |

Ignored: `commands::game::tests::perf_baseline` ("perf harness; run: cargo test -p openfootmanager perf_baseline -- --ignored --nocapture").

## Diagnostics (verbatim)
The only diagnostics were non-fatal ts-rs proc-macro warnings (not clippy lints; they did not trip `-D warnings`). Each is emitted as:
```
warning: failed to parse serde attribute
  |
  | <attr>
  |
  = note: ts-rs failed to parse this attribute. It will be ignored.
```
with `<attr>` being one of: `alias = "first_season"`, `alias = "judging_ability"`, `alias = "judging_potential"` (domain), `remote = "Self"`, `serialize_with = "crate::wire::players_for_reader"`, `serialize_with = "crate::wire::messages_for_reader"` (ofm_core). They repeat per crate that builds these (domain, ofm_core, mcp-e2e, ofm-cli, and the lib). No other warnings, errors or failures.

Note: my first combined test run was killed by a tool timeout before finishing; it was rerun detached and the figures above come from that rerun.
