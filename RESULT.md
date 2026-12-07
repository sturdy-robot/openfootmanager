Cloud run board-pr4-refit1: DONE

Setup: numpy 2.5.3 / scipy 1.18.1 via pip --user; worktree of feat/board-harness-fit at 51e4594964614d1e071b25671e03612f81551a2c; rows fetched from cloud-run/board-pr4-fit1 and cloud-run/board-pr4-hold1 (fit 72039 lines each, hold 48159 / 48039). No cargo, no harness, no npm run (analysis only).

- 3a selftest: exit 0. Lines: match model b 0.0674 (0.07) h 0.1240 (0.12) nu 0.5979 (0.6); rho 0.4524 (0.45); BAND empty FAIL (expected); empty input fails calibration; a missing seed is refused; a log with a failed seed is refused; SELFTEST PASS.
- 3b fit: exit 0 (report below).
- 3c holdout: exit 1 (DECISION NEITHER: both sets miss a gap band; back to the maintainer).
- R7 (`if complete and missing:` -> `if False and missing:`): selftest exit 1, AssertionError "a missing seed must be refused". Restored, tree clean.
- R8 (`if line.startswith("BOARD_FIT seed") and "RUN FAILED" in line:` -> `if False:`): selftest exit 1, AssertionError "a log with a failed seed must be refused". Restored, tree clean (only untracked outputs remained).

Headline: rho 0.44499718458931126, sigma 12.047820798797412; G-R PASS on all three settlements; MATCH PASS; BAND FAIL pooled and by-mechanism.

## board-refit-report.txt
```
FIT seeds 21-32 matches 136800: b 0.0674 h 0.1137 nu 0.6733
FIT_PART eng-d1 engine: 45600 matches b 0.0830 h 0.1087 nu 0.6097
FIT_PART eng-d2 engine: 26600 matches b 0.0674 h 0.0923 nu 0.6802
FIT_PART eng-d2 scoreline: 19000 matches b 0.0296 h 0.1414 nu 0.7559
FIT_PART pt-d1 engine: 22800 matches b 0.0943 h 0.1075 nu 0.6597
FIT_PART pt-d1 scoreline: 22800 matches b 0.0350 h 0.1356 nu 0.7554
FIT_MECHANISM engine: 95000 matches b 0.0827 h 0.1037 nu 0.6407
FIT_MECHANISM scoreline: 41800 matches b 0.0331 h 0.1383 nu 0.7556
FIT rho 0.4450 from 4992 consecutive club-editions; sigma 12.048 from 7200
FIT_PART eng-d1: rho 0.4966 (1536 pairs), sigma 13.635
FIT_PART eng-d2: rho 0.3818 (1536 pairs), sigma 11.519
FIT_PART pt-d1: rho 0.4317 (1920 pairs), sigma 10.714
FIT constants written to ../../../board_fit_constants.json
```

## board_fit_constants.json
```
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
        0.08851383820419632,
        0.5490800285250295
      ]
    },
    "eng-d2": {
      "ovr+reputation": [
        0.027504735954475428,
        0.0008721601202074478
      ],
      "ovr+residual": [
        0.05659510902129595,
        0.39291037244671595
      ]
    },
    "pt-d1": {
      "ovr+reputation": [
        0.01781323366158363,
        0.0011786142788250845
      ],
      "ovr+residual": [
        0.06637672290615226,
        0.44691251524766235
      ]
    }
  },
  "h": 0.11372262264988126,
  "nu": 0.6732746234649708,
  "rho": 0.44499718458931126,
  "sigma": 12.047820798797412
}
```

## board-reholdout-report.txt
```
G-R eng-d1: 1280 club-seasons, OVR+residual 0.322 vs OVR+reputation 0.260: PASS
G-R eng-d2: 1280 club-seasons, OVR+residual 0.134 vs OVR+reputation 0.116: PASS
G-R pt-d1: 1280 club-seasons, OVR+residual 0.369 vs OVR+reputation 0.367: PASS
G-R seeds 33-40: PASS
MATCH eng-d1 engine issue: 30400 matches, mean points - xP +0.0019: PASS
MATCH eng-d1 engine kick-off: 30400 matches, mean points - xP +0.0017: PASS
MATCH eng-d2 engine issue: 16720 matches, mean points - xP -0.0153: PASS
MATCH eng-d2 engine kick-off: 16720 matches, mean points - xP -0.0155: PASS
MATCH eng-d2 scoreline issue: 13680 matches, mean points - xP -0.0005: PASS
MATCH eng-d2 scoreline kick-off: 13680 matches, mean points - xP -0.0005: PASS
MATCH pt-d1 engine issue: 15200 matches, mean points - xP -0.0011: PASS
MATCH pt-d1 engine kick-off: 15200 matches, mean points - xP -0.0013: PASS
MATCH pt-d1 scoreline issue: 15200 matches, mean points - xP -0.0023: PASS
MATCH pt-d1 scoreline kick-off: 15200 matches, mean points - xP -0.0023: PASS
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
