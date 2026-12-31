Cloud run w1526-2b-q2-30dec: DONE

Tested a72f64587. No failures; no overlap, no cut text. This replaces my first push: same verdicts, now measured and shot with scrollbars shown.

**To look at**
- 960x640: on opening a job offer, Accept/Decline show 0px; scrolling reaches them fully (xlarge de too). xlarge de opens on header plus about one body line.
- Sort chevron sits apart from its box (en, de), also seen in w1526-1.

**Steps** (apt, Rust 1.95.0, `npm ci` worked; Node 22.24.0)
1. exit 0: ci 10s, fixture:pages 231s, build 25s, format:check, lint (162 infos), knip (2 hints). `npm test` 361s: 578 files, 6776 tests passed.
2. Component at a72f64587~1: exit 1, 2 failed | 11 passed, exactly "scrolls its heading together with the answers" and "starts another message at its heading" ("the subject is outside the scroll area"). Restored.
3. page-layout-check: exit 0, 68 of 68 cases pass.
4. Shots (2x) in shots/; no unanswered commands. Subject is one line, never under Delete (which wraps below at 960).

| 960x640 | scroll area visible / content (px) |
|---|---|
| offer en | 391 / 1079 |
| offer pt-BR | 353 / 1109 |
| offer de | 353 / 1124 |
| offer de xlarge | 285 / 1401 |
| ordinary en | 353 / 353 |

Ordinary shots used a temporary harness edit (welcome message), restored; it does not scroll.
