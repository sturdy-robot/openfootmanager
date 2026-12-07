Cloud run board-pr4-fit1: DONE
Setup worked: apt deps installed, Rust 1.95.0 from rust-toolchain.toml, numpy+scipy via pip --user. No npm/vitest/biome command was needed, so `npm ci` was not run.
1. Source: sturdy-robot feat/board-harness-fit @ 8511833ba5aac9997bf65ccd1fae0ba849577fe4, merged upstream/develop (ab8d56ef86d870996897b7b5df96fd835bd68ad0) with `--no-edit`: clean, no conflicts. Merged HEAD 6f700f7a3c84a882883f090ff87d27abb32de23e.
2a. cargo fmt --check: exit 0.
2b. clippy --locked --workspace --all-targets -D warnings: exit 0.
2c. same with --features mcp: exit 0.
2d. board_fit.py selftest: exit 0
  SELFTEST match model: b 0.0674 (0.07) h 0.1240 (0.12) nu 0.5979 (0.6)
  SELFTEST rho: 0.4524 (0.45)
  SELFTEST PASS
3. Smoke (seed 21, 1 season): exit 0, wall 183s (test itself 8.70s; the rest was compile).
  MATCH: 380 eng-d1, 380 eng-d2, 380 pt-d1; mechanism=engine 1140.
  EDITION: 20 each for eng-d1, eng-d2, pt-d1.
  today_home/away=-: 0. stint_home/away=-: 32 (lines). EDITION with reputation_at_issue=-, position=- or partial=true: 0. RUN FAILED: 0.
4a. everything, seeds 21-32: exit 0, wall 233s. 72036 lines: 68400 MATCH (all mechanism=engine), 3600 EDITION. RUN FAILED: 0.
4b. BOARD_AI_SCOPE=followed, seeds 21-32: exit 0, wall 178s. 72036 lines: 68400 MATCH (26600 engine, 41800 scoreline), 3600 EDITION. RUN FAILED: 0.
5. Fit: exit 0. Report and constants below.
6. Committed the four files on cloud-run/board-pr4-fit1 (smoke.txt and status files left untracked).

## board-fit-report.txt
```
FIT seeds 21-32 matches 136800: b 0.0674 h 0.1137 nu 0.6733
FIT_PART eng-d1 engine: 45600 matches b 0.0830 h 0.1087 nu 0.6097
FIT_PART eng-d2 engine: 26600 matches b 0.0674 h 0.0923 nu 0.6802
FIT_PART eng-d2 scoreline: 19000 matches b 0.0296 h 0.1414 nu 0.7559
FIT_PART pt-d1 engine: 22800 matches b 0.0943 h 0.1075 nu 0.6597
FIT_PART pt-d1 scoreline: 22800 matches b 0.0350 h 0.1356 nu 0.7554
FIT rho 0.4609 from 4992 consecutive club-editions; sigma 12.170 from 7200
FIT_PART eng-d1: rho 0.5031 (1536 pairs), sigma 13.656
FIT_PART eng-d2: rho 0.3832 (1536 pairs), sigma 11.663
FIT_PART pt-d1: rho 0.4684 (1920 pairs), sigma 10.946
FIT constants written to ../../../board_fit_constants.json
```

## board_fit_constants.json
```json
{
  "b": 0.06736030743796713,
  "fit_seeds": [
    21,
    22,
    23,
    24,
    25,
    26,
    27,
    28,
    29,
    30,
    31,
    32
  ],
  "gr": {
    "eng-d1": {
      "ovr+reputation": [
        0.03511029464201625,
        0.001445339872216138
      ],
      "ovr+residual": [
        0.08221299279532729,
        0.5633832540187562
      ]
    },
    "eng-d2": {
      "ovr+reputation": [
        0.027504735954475428,
        0.0008721601202074478
      ],
      "ovr+residual": [
        0.059155854526839705,
        0.395768872624733
      ]
    },
    "pt-d1": {
      "ovr+reputation": [
        0.01781323366158363,
        0.0011786142788250845
      ],
      "ovr+residual": [
        0.07051952521710834,
        0.4688764436728361
      ]
    }
  },
  "h": 0.11372262264988126,
  "nu": 0.6732746234649708,
  "rho": 0.4608523646418496,
  "sigma": 12.16965761654786
}
```
