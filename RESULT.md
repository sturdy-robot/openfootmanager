Cloud run r1648-49-23dec: DONE

Setup OK: apt 0, rustc 1.95.0. A=60b7dadf0, B=207d12e09. All cargo commands `--locked`.

**A (#1649)**
1. RED d8e0bca8b: rc=101 (618s), 2 passed, 3 failed, as expected:
- `every_entropy_entry_point_is_disallowed` :76 "src-tauri/clippy.toml must list these under disallowed-methods:" (all six getrandom)
- `every_entropy_generator_is_disallowed` :88 "…disallowed-types: [ThreadRng, SysRng]"
- `a_commented_out_ban_is_not_read_as_one` :123 "assertion `left == right` failed"

2. GREEN: seeded_randomness rc=0, 5 passed. `generator::` rc=0, 495 passed, 0 failed, 1 ignored; `sampled_reputations_still_vary_…` ok. clippy default rc=0 (293s), mcp rc=0 (57s). "does not refer to"/"clippy.toml" lines: none.
Cargo.lock diff, sole hunk `@@ -3190,6 +3190,7 @@`: `+ "toml 1.1.4+spec-1.1.0",` (openfootmanager dependencies).

3. Mutants
- a CAUGHT, rc=101: "error: use of a disallowed type `rand::rngs::ThreadRng`"
- **b MISSED**, rc=0: engine checked, clippy clean. Likely cause: `SysRng` appears only as a value (unit struct), which `disallowed_types` does not lint; confirmed in a scratch crate: a return type is linted, `&mut Os` is not.
- c CAUGHT, rc=101: `every_entropy_generator_is_disallowed` :101
- d CAUGHT, rc=101: `every_entropy_entry_point_is_disallowed` :89

4. fmt rc=0. Workspace rc=0 (862s): 6305 passed, 0 failed, 80 ignored (121 results). `--lib --features mcp` rc=0: 1178 passed, 0 failed, 1 ignored. machete 0.9.1 rc=0, nothing unused (0.10.1 didn't compile on 1.95).

**B (#1648)**
5. RED 1715e6a39: rc=101, 6 passed (job implies 7), 2 failed:
- `every_command_table_renders_as_a_table` :163 "these sections' tables need their |---| row straight under the header:" (Game Lifecycle, Match, Team Management, Package Editor Tauri)
- `the_handler_reader_reads_past_attributes_and_comments` :183 "assertion `left == right` failed"

6. GREEN: rc=0, **8 passed, not 9** (the file has 8 tests). fmt rc=0; clippy default rc=0, mcp rc=0.

7. Each rc=101, 7 passed, 1 failed
- a CAUGHT: `every_command_table_renders_as_a_table` (Match Commands)
- b CAUGHT: `the_handler_reader_reads_past_attributes_and_comments` :202
- c CAUGHT (`get_unread_save_files` absent; deleted `select_team`): `every_documented_command_is_registered`

8. Workspace rc=0 (672s): 6301 passed, 0 failed, 80 ignored (121 results).
