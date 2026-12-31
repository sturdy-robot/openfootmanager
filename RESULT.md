Cloud run w1526-1-q1-30dec: DONE

Tested f81d6b543. No fixes or type changes; every command exited 0.

**Failures (inbox, 960x640)**
- pt-BR: 0px of the message pane is visible, so board card and Accept/Decline aren't visible; no ancestor scrolls for the user.
- Card visible: en 84px (title only, so before/mid-season shots look alike), de 122px.
- Delete button overlaps the subject (en, de, pt-BR, noTarget too); title wraps word by word. 2c8f93e27 didn't change that header markup.
- 960x1400 `-tall` shots: card text not cut or overlapping. "Why the board expects this" wraps oddly centred.
- 1280x800: nothing cut; Sort chevron detached. noTarget has no card.

**Setup:** worked (apt, Rust 1.95.0, npm ci, empty dist/).

1. check workspace (4m25.964s), mcp (0m59.299s); 28 ts-rs "failed to parse serde attribute" warnings.
2. wire_types: 10 passed, no file changes.
3. fmt, both clippy: clean. Workspace tests: 7571 passed, 0 failed, 94 ignored (10m31.289s). lib mcp: 1501 passed, 1 ignored (4m9.066s). mcp-e2e (seed 365, xvfb): smoke 20, export_date 1, foundation 9, window 1 passed.
4. fixture:pages, build, format:check, lint (162 infos), knip (2 hints). npm test: 573 files, 6736 tests passed.
5. page-layout-check: 68 of 68 pass, missing the above. Not a CI job: ran against `npm run dev`, Chromium 159 as google-chrome, Node v22.24.0 (CI: 24).
```
ok   inbox 1280×800 normal en
     scrolls inside: div.flex-1.overflow-y-auto (814 > 432)
ok   inbox 960×640 normal en
     scrolls inside: div.flex-1.overflow-y-auto (1112 > 84)
ok   inbox 960×640 xlarge de
     scrolls inside: div.flex-1.overflow-y-auto (1425 > 60)
```
6. 14 required shots plus 8 tall in shots/.
