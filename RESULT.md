Cloud run bl1: DONE

Branch base: job tip a41619bf (cloud-src/ofm-design/bl1, develop + e2e/ui/baseline). Fetch worked.

Setup: apt libs + xvfb + webkit2gtk-driver OK (exit 0); Rust 1.95.0 already present; `npm ci` OK; `cargo install tauri-driver --locked` OK (v2.2.0).
Build: `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 npm run tauri build -- --debug --no-bundle` exit 0, "Finished `dev` profile [optimized] target(s) in 5m 31s".
Run: `OFM_E2E_SCREEN=1920x1080 bash run.sh --spec ./baseline/explore.e2e.mjs` exit 0.

wdio spec: baseline: tactics, pre-match, live match, half-time, substitutions
 ✓ starts a career
 ✓ captures the Tactics tab
 ✓ captures the pre-match screen
 ✓ captures the live match
 ✓ captures half-time
5 passing (3m 19.4s); Spec Files: 1 passed, 1 total.

Findings (ok:false steps; all others ok:true, every shot at actual size 960x640, 1280x800, 1920x1080 as requested):
- "back to the Lineup tab": button matching "lineup" not clickable after 30000ms
- "run the first half at Max": button matching "max" not clickable after 30000ms
- "half-time Subs": button "subs" not clickable after 30000ms
- "half-time Team Talk": button "team talk" not clickable after 30000ms
Final line: {"note":"phase 1 finished"}
(Full findings.jsonl and ls -la are in the final message / artifacts.)

Artifacts: /tmp/bl1-art (14 dom-*.json incl. dom-FAILED-*, findings.jsonl, 36 PNGs).
Art push to fork cloud-art/bl1: WORKED, commit 7dace004effc87c6e916188b1114c9d987a47223.
