Cloud run board-pr4-hold1: DONE

Setup: worked. apt libs installed; Rust 1.95.0 (pinned) installed; numpy 2.5.3 / scipy 1.18.1 via pip --user. (npm ci not needed: no npm command was run.)
Step 1: checked out feat/board-harness-fit d060a22bc685541ef1613c460a00a303a5c3d803; `git merge --no-edit upstream/develop` merged cleanly (35 files, no conflict). HEAD after merge: 3dce7932440922aa0ff17ef52b31927b736d009f.
Step 2: fetched fitting rows from cloud-run/board-pr4-fit1: board-fit-everything.txt 72039 lines, board-fit-followed.txt 72039 lines.
Step 3: board_fit.py fit exit 0. Constants + report committed and pushed BEFORE step 4. Step-3 commit: 93f123790bf53665070b1375a0915ce02cf4d97f
Step 4a (everything, seeds 33-40): exit 0, wall 416 s incl. compile (test 201.04 s), test result ok 1 passed. 48159 lines: BOARD_FIT_MATCH 45600, BOARD_FIT_EDITION 2400; mechanism=engine 45600. RUN FAILED: 0.
Step 4b (followed, seeds 33-40): exit 0, wall 141 s (test 140.70 s), test result ok 1 passed. 48039 lines: BOARD_FIT_MATCH 45600, BOARD_FIT_EDITION 2400; mechanism=engine 16720, mechanism=scoreline 28880. RUN FAILED: 0.
Note: both runs were started with run_in_background (foreground tool cap is 10 min) and waited on; the wall times above are measured.
Step 5: board_fit.py holdout exit 0. Verdict: DECISION NEITHER: both sets miss a gap band; back to the maintainer.
Step 6: held-out rows + report committed. Fitting rows not committed again.
No seed above 40 was run.

## board-fit-report.txt
```
FIT seeds 21-32 matches 136800: b 0.0674 h 0.1137 nu 0.6733
FIT_PART eng-d1 engine: 45600 matches b 0.0830 h 0.1087 nu 0.6097
FIT_PART eng-d2 engine: 26600 matches b 0.0674 h 0.0923 nu 0.6802
FIT_PART eng-d2 scoreline: 19000 matches b 0.0296 h 0.1414 nu 0.7559
FIT_PART pt-d1 engine: 22800 matches b 0.0943 h 0.1075 nu 0.6597
FIT_PART pt-d1 scoreline: 22800 matches b 0.0350 h 0.1356 nu 0.7554
FIT_MECHANISM engine: 95000 matches b 0.0827 h 0.1037 nu 0.6407
FIT_MECHANISM scoreline: 41800 matches b 0.0331 h 0.1383 nu 0.7556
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
  "by_mechanism": {
    "engine": {
      "b": 0.08268448007273048,
      "h": 0.10373476838577028,
      "nu": 0.6407361222251119
    },
    "scoreline": {
      "b": 0.03311183969607961,
      "h": 0.13825789997984617,
      "nu": 0.7556162783052366
    }
  },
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

## board-holdout-report.txt
```
G-R eng-d1: 1280 club-seasons, OVR+residual 0.324 vs OVR+reputation 0.260: PASS
G-R eng-d2: 1280 club-seasons, OVR+residual 0.143 vs OVR+reputation 0.116: PASS
G-R pt-d1: 1280 club-seasons, OVR+residual 0.392 vs OVR+reputation 0.367: PASS
G-R seeds 33-40: PASS
MATCH eng-d1 engine issue: 30400 matches, mean points - xP +0.0073: PASS
MATCH eng-d1 engine kick-off: 30400 matches, mean points - xP +0.0072: PASS
MATCH eng-d2 engine issue: 16720 matches, mean points - xP -0.0100: PASS
MATCH eng-d2 engine kick-off: 16720 matches, mean points - xP -0.0102: PASS
MATCH eng-d2 scoreline issue: 13680 matches, mean points - xP -0.0126: PASS
MATCH eng-d2 scoreline kick-off: 13680 matches, mean points - xP -0.0126: PASS
MATCH pt-d1 engine issue: 15200 matches, mean points - xP +0.0047: PASS
MATCH pt-d1 engine kick-off: 15200 matches, mean points - xP +0.0045: PASS
MATCH pt-d1 scoreline issue: 15200 matches, mean points - xP -0.0152: PASS
MATCH pt-d1 scoreline kick-off: 15200 matches, mean points - xP -0.0151: PASS
MATCH seeds 33-40: PASS
BAND pooled eng-d1 engine gap [-inf, -4.0): 6507 sides, mean points - xP -0.0870: FAIL
BAND pooled eng-d1 engine gap [-4.0, -1.5): 12997 sides, mean points - xP -0.0150: PASS
BAND pooled eng-d1 engine gap [-1.5, +1.5): 21786 sides, mean points - xP +0.0062: PASS
BAND pooled eng-d1 engine gap [+1.5, +4.0): 13000 sides, mean points - xP +0.0309: PASS
BAND pooled eng-d1 engine gap [+4.0, +inf): 6510 sides, mean points - xP +0.1014: FAIL
BAND pooled eng-d2 engine gap [-inf, -4.0): 3501 sides, mean points - xP +0.0375: PASS
BAND pooled eng-d2 engine gap [-4.0, -1.5): 7133 sides, mean points - xP +0.0017: PASS
BAND pooled eng-d2 engine gap [-1.5, +1.5): 12170 sides, mean points - xP -0.0097: PASS
BAND pooled eng-d2 engine gap [+1.5, +4.0): 7135 sides, mean points - xP -0.0194: PASS
BAND pooled eng-d2 engine gap [+4.0, +inf): 3501 sides, mean points - xP -0.0645: FAIL
BAND pooled eng-d2 scoreline gap [-inf, -4.0): 2275 sides, mean points - xP +0.1861: FAIL
BAND pooled eng-d2 scoreline gap [-4.0, -1.5): 6010 sides, mean points - xP +0.1510: FAIL
BAND pooled eng-d2 scoreline gap [-1.5, +1.5): 10786 sides, mean points - xP -0.0093: PASS
BAND pooled eng-d2 scoreline gap [+1.5, +4.0): 6012 sides, mean points - xP -0.1792: FAIL
BAND pooled eng-d2 scoreline gap [+4.0, +inf): 2277 sides, mean points - xP -0.2184: FAIL
BAND pooled pt-d1 engine gap [-inf, -4.0): 4945 sides, mean points - xP -0.1046: FAIL
BAND pooled pt-d1 engine gap [-4.0, -1.5): 6033 sides, mean points - xP -0.0481: PASS
BAND pooled pt-d1 engine gap [-1.5, +1.5): 8443 sides, mean points - xP -0.0020: PASS
BAND pooled pt-d1 engine gap [+1.5, +4.0): 6031 sides, mean points - xP +0.0607: FAIL
BAND pooled pt-d1 engine gap [+4.0, +inf): 4948 sides, mean points - xP +0.1205: FAIL
BAND pooled pt-d1 scoreline gap [-inf, -4.0): 4253 sides, mean points - xP +0.1795: FAIL
BAND pooled pt-d1 scoreline gap [-4.0, -1.5): 6460 sides, mean points - xP +0.0859: FAIL
BAND pooled pt-d1 scoreline gap [-1.5, +1.5): 8974 sides, mean points - xP -0.0143: PASS
BAND pooled pt-d1 scoreline gap [+1.5, +4.0): 6458 sides, mean points - xP -0.1162: FAIL
BAND pooled pt-d1 scoreline gap [+4.0, +inf): 4255 sides, mean points - xP -0.2112: FAIL
BAND pooled: FAIL
BAND by-mechanism eng-d1 engine gap [-inf, -4.0): 6507 sides, mean points - xP -0.0035: PASS
BAND by-mechanism eng-d1 engine gap [-4.0, -1.5): 12997 sides, mean points - xP +0.0261: PASS
BAND by-mechanism eng-d1 engine gap [-1.5, +1.5): 21786 sides, mean points - xP +0.0016: PASS
BAND by-mechanism eng-d1 engine gap [+1.5, +4.0): 13000 sides, mean points - xP -0.0206: PASS
BAND by-mechanism eng-d1 engine gap [+4.0, +inf): 6510 sides, mean points - xP +0.0032: PASS
BAND by-mechanism eng-d2 engine gap [-inf, -4.0): 3501 sides, mean points - xP +0.1193: FAIL
BAND by-mechanism eng-d2 engine gap [-4.0, -1.5): 7133 sides, mean points - xP +0.0426: PASS
BAND by-mechanism eng-d2 engine gap [-1.5, +1.5): 12170 sides, mean points - xP -0.0143: PASS
BAND by-mechanism eng-d2 engine gap [+1.5, +4.0): 7135 sides, mean points - xP -0.0708: FAIL
BAND by-mechanism eng-d2 engine gap [+4.0, +inf): 3501 sides, mean points - xP -0.1608: FAIL
BAND by-mechanism eng-d2 scoreline gap [-inf, -4.0): 2275 sides, mean points - xP +0.0063: PASS
BAND by-mechanism eng-d2 scoreline gap [-4.0, -1.5): 6010 sides, mean points - xP +0.0631: FAIL
BAND by-mechanism eng-d2 scoreline gap [-1.5, +1.5): 10786 sides, mean points - xP +0.0016: PASS
BAND by-mechanism eng-d2 scoreline gap [+1.5, +4.0): 6012 sides, mean points - xP -0.0674: FAIL
BAND by-mechanism eng-d2 scoreline gap [+4.0, +inf): 2277 sides, mean points - xP -0.0088: PASS
BAND by-mechanism pt-d1 engine gap [-inf, -4.0): 4945 sides, mean points - xP -0.0176: PASS
BAND by-mechanism pt-d1 engine gap [-4.0, -1.5): 6033 sides, mean points - xP -0.0057: PASS
BAND by-mechanism pt-d1 engine gap [-1.5, +1.5): 8443 sides, mean points - xP -0.0066: PASS
BAND by-mechanism pt-d1 engine gap [+1.5, +4.0): 6031 sides, mean points - xP +0.0078: PASS
BAND by-mechanism pt-d1 engine gap [+4.0, +inf): 4948 sides, mean points - xP +0.0182: PASS
BAND by-mechanism pt-d1 scoreline gap [-inf, -4.0): 4253 sides, mean points - xP -0.0169: PASS
BAND by-mechanism pt-d1 scoreline gap [-4.0, -1.5): 6460 sides, mean points - xP -0.0056: PASS
BAND by-mechanism pt-d1 scoreline gap [-1.5, +1.5): 8974 sides, mean points - xP -0.0034: PASS
BAND by-mechanism pt-d1 scoreline gap [+1.5, +4.0): 6458 sides, mean points - xP -0.0007: PASS
BAND by-mechanism pt-d1 scoreline gap [+4.0, +inf): 4255 sides, mean points - xP +0.0171: PASS
BAND by-mechanism: FAIL
DECISION NEITHER: both sets miss a gap band; back to the maintainer
```
