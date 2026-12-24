Cloud run board-10b-r4-23dec: DONE

Branch `origin/feat/board-explanation-ui`, sha `c9e634d271e50ea89555b2bf69adc6fbad9199c6` (matches). **`npm run lint` fails; all other gates pass.**

Setup: apt exit 0; Node v24.24.0 (build-check.yml pin), npm 11.21.3; `npm ci` exit 0 (9s); Biome `Version: 2.5.5`. Slip: a first attempt ran the Biome version check before `npm ci` had run (Node 26, missing `/usr/bin/time`); npm refused to fetch `biome@0.3.3`. The `preknip` hook ran cargo 1.95.0 to generate the git-ignored page fixture, so knip does need Rust.

| Gate | Exit | Result |
|---|---|---|
| `npm run format:check` | 0 | 1252 files, no fixes |
| `npm run lint` | 1 | 1 error, 158 infos, 1254 files |
| `npm run knip` | 0 | 193s incl. fixture build; 2 configuration hints |
| `npm run build` | 0 | built (21s) |
| vitest i18n, designSystem, architecture | 0 | 15 files, 133 tests passed |
| vitest home, dashboard, Dashboard, pageHarness | 0 | 47 files, 486 tests passed |
| `npm test` | 0 | 532 files, 5792 tests passed (401s) |

Revert A1: anchor matched 1 time (line 122); line deleted; vitest exit 1, **1 failed, 13 passed (14)**: "opens the board's reasons by a button that says it is expanded" (as expected). Restored; tree clean.

Failures verbatim:

Lint: `npm run lint` printed `Diagnostics not shown: 139.`, `Found 1 error.`, `Found 158 infos.` The error, unedited, from a second run with `--diagnostic-level=warn`:
```
src/components/home/HomeBoardCard.tsx:121:14 lint/a11y/noRedundantRoles  FIXABLE  ━━━━━━━━━━━━━━━━━━

  × Using the role attribute 'list' on the 'ul' element is redundant, because it is implied by its semantic.
  
    119 │       <ul
    120 │         id={panelId}
  > 121 │         role="list"
        │              ^^^^^^
    122 │         hidden={!open}
    123 │         className="flex flex-col gap-1 text-caption text-fg"
  
  i Unsafe fix: Remove the role attribute.
  
    119 119 │         <ul
    120 120 │           id={panelId}
    121     │ - ········role="list"
    122 121 │           hidden={!open}
    123 122 │           className="flex flex-col gap-1 text-caption text-fg"
```

A1:
```
FAIL  src/components/home/HomeBoardCard.test.tsx > HomeBoardCard > opens the board's reasons by a button that says it is expanded
Error: expect(element).not.toBeVisible()
Received element is visible:
<ul
  class="flex flex-col gap-1 text-caption text-fg"
  id="_r_6_"
  role="list"
/>
 ❯ src/components/home/HomeBoardCard.test.tsx:189:23
```
