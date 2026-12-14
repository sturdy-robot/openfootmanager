Cloud run board-9a-third-14dec: DONE

Setup worked: apt libs installed, Rust 1.95.0 (rust-toolchain.toml) installed. No Node needed.

Tree: origin/feat/board-mandates = 4d73ffdb81d65f819e5e41b8a0c49c9be838cb4d (as expected), local branch `pre`. `git merge --no-edit upstream/develop` merged cleanly (no conflict). upstream/develop = 9999d4a5e59b3ab6605788939e93e3dba4e47b14. HEAD = f983be04c1c24b1141bbc1fbf476362b457ea2d3.

| gate | command (from src-tauri/) | exit | counts |
|---|---|---|---|
| fmt | cargo fmt --all -- --check | 0 | clean |
| clippy | cargo clippy --locked --workspace --all-targets -- -D warnings | 0 | no errors (4m16s; only ts-rs serde-attribute warnings) |
| career | cargo test -p ofm_core --lib career::tests --no-fail-fast | 0 | 42 passed, 0 failed |
| board | cargo test -p ofm_core --lib board_expectations --no-fail-fast | 0 | 55 passed, 0 failed |

Passed by name: a_brazilian_club_shows_its_board_mandate_before_and_after_the_career_opens, a_career_opening_sets_the_boards_mandates.

Failures in gates: none.

Reverts (clean tree before and after; tree restored with `git checkout -- src-tauri`):

| id | anchor count | failed tests | expected failed |
|---|---|---|---|
| M4 career::tests | 1 | a_brazilian_club_shows_its_board_mandate_before_and_after_the_career_opens (41 passed, 1 failed) | yes |
| M4 board_expectations::mandate | 1 | board_expectations::mandate::tests::an_edition_under_way_at_the_worlds_opening_gets_its_mandates (19 passed, 1 failed) | yes |
| C1 career::tests | 1 | a_career_opening_sets_the_boards_mandates (41 passed, 1 failed) | yes |

M4 Brazilian test panic: `thread 'career::tests::a_brazilian_club_shows_its_board_mandate_before_and_after_the_career_opens' panicked at crates/ofm_core/src/career/tests.rs:495:10: br-a has a mandate`
