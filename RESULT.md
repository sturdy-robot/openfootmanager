Cloud run wboard-8-q2-30dec: DONE

Measured wip/board-calibration 2288a340ebbbdabd76407b3e6c5026deed4b599c (three commits; this report branch starts from ae5e94e, the session's starting commit), no variant switches, lambda 0.3 as in the code.

## Marks

| mark | set | result |
|---|---|---|
| Sackings 0.03-0.08 in every decile | seeds 21-32 | MISSED, 4/10 inside (deciles 2, 3, 4, 5, 6, 9 high) |
| | apart 51-58 | MISSED, 5/10 inside (deciles 1, 3, 4, 5, 6 high) |
| | pooled 20 | MISSED, 4/10 inside (deciles 1, 3, 4, 5, 6, 9 high) |
| Mandates met 55-75% in every fifth, all leagues | 21-32 and 33-40 | PASSED both |
| At most 15 points between fifths, all leagues | 21-32 / 33-40 | PASSED both: 6.8 / 2.5 |
| Same two marks, league by league | 21-32 | MISSED: ar-d1-apertura (fifths 2, 5; gap 16.7), eng-d2 (fifths 4, 5 above 75%) |
| | 33-40 | MISSED: ar-d1-apertura (fifths 1, 3), ar-d1-clausura (fifth 5; gap 18.8) |
| Same two marks, season by season | both | PASSED (on 33-40, season 2 fifth 3 and season 3 fifth 5 are exactly 75%, 120/160, counted as inside) |

Clubs asked for their table's last place: 0 (of 3840 first-set targets on 21-32, 2560 on 33-40). Lowest place asked: 16 (eng-d1), 17 (others), all 20-club tables.

## Steps

- apt-get install of the four GTK/WebKit packages: exit 0. Rust 1.95.0 (rustup installed it from the pin): exit 0. The workspace crates needed here build. `npm ci` not run: no npm, vitest or biome command was used. The Tauri app crate was not built.
- Fresh `mktemp -d` worktree. Scratch, not committed to the code: the wboard measuring test `measure_board_sack.rs` unchanged, and a print-only weekly trace (`scratch_money.rs`, 3 added lines in `finances/mod.rs`, scratch-edits.diff) printing each week's charge, wage bill, cash and statuses. No variant, lambda or delegation edits.
- `CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_DEBUG=0 cargo test --release -p season-harness --test measure_board_sack --test measure_mandates --no-run`: exit 0, 3m57s, one build.
- Trace check, seed 21: same binary with and without the trace, 654 non-WEEK lines each, sha256 023f0ff49757465f both (14986 WEEK lines with it).
- 41 runs of the built binaries, 4 at a time on 4 cores, all exit 0: 20 computer seeds (26-33 s each), the 1 trace-off check, 20 mandate seeds (13-19 s each). measure_mandates was run one seed per process (`MANDATE_SEEDS=s-s --ignored --nocapture measure_mandates`) rather than one cargo call per range; counts recomputed from rows agree with the per-seed MANDATE_SUMMARY lines.
- `python3 -I analyze8.py analyze3.py logs`: exit 0. measure_board_fit not run (not asked).

## Limits

- Standard errors are clustered by seed (12, 8, 20). A decile near 0.08 can be either side by chance (e.g. 0.0807 ± 0.0138).
- Computer clubs only; sackings in England and Portugal only, 5 seasons. Mandates: 3 seasons (the test's fixed length), every league the followed-scope world holds.
- League-by-league fifths have 64-144 mandates each (SE about 0.02-0.07), so single misses there are weak evidence.
- The weekly row check uses the as-built rule (wages above 110% count only with net below 0 and 12 weeks of cash or less), not the earlier V3 check.
- Raw rows: board-sack/*.txt.gz, each line prefixed with its log's name.

## Q1. Computer clubs: sackings per club-season ± SE by seed (sackings/club-seasons). MISS = decile outside 0.03-0.08

| group | seeds 21-32 | apart seeds 51-58 | pooled 20 seeds |
|---|---|---|---|
| decile 1 (strongest) | 0.0702 ± 0.0174 (24/342) | 0.0965 ± 0.0229 (22/228) MISS | 0.0807 ± 0.0138 (46/570) MISS |
| decile 2 | 0.0855 ± 0.0124 (30/351) MISS | 0.0649 ± 0.0120 (15/231) | 0.0773 ± 0.0090 (45/582) |
| decile 3 | 0.0893 ± 0.0154 (31/347) MISS | 0.0802 ± 0.0111 (19/237) MISS | 0.0856 ± 0.0100 (50/584) MISS |
| decile 4 | 0.0852 ± 0.0152 (30/352) MISS | 0.0905 ± 0.0164 (21/232) MISS | 0.0873 ± 0.0110 (51/584) MISS |
| decile 5 | 0.0901 ± 0.0139 (32/355) MISS | 0.0802 ± 0.0108 (19/237) MISS | 0.0861 ± 0.0093 (51/592) MISS |
| decile 6 | 0.1058 ± 0.0158 (38/359) MISS | 0.0962 ± 0.0278 (23/239) MISS | 0.1020 ± 0.0142 (61/598) MISS |
| decile 7 | 0.0613 ± 0.0148 (22/359) | 0.0633 ± 0.0174 (15/237) | 0.0621 ± 0.0110 (37/596) |
| decile 8 | 0.0475 ± 0.0105 (17/358) | 0.0667 ± 0.0218 (16/240) | 0.0552 ± 0.0107 (33/598) |
| decile 9 | 0.1000 ± 0.0164 (36/360) MISS | 0.0583 ± 0.0216 (14/240) | 0.0833 ± 0.0136 (50/600) MISS |
| decile 10 | 0.0504 ± 0.0141 (18/357) | 0.0628 ± 0.0132 (15/239) | 0.0554 ± 0.0099 (33/596) |
| **deciles inside** | 4/10 | 5/10 | 4/10 |
| eng-d1 | 0.0454 ± 0.0037 (52/1146) | 0.0497 ± 0.0086 (38/765) | 0.0471 ± 0.0040 (90/1911) |
| eng-d2 | 0.0972 ± 0.0062 (116/1194) | 0.0818 ± 0.0057 (65/795) | 0.0910 ± 0.0046 (181/1989) |
| pt-d1 | 0.0917 ± 0.0069 (110/1200) | 0.0950 ± 0.0050 (76/800) | 0.0930 ± 0.0045 (186/2000) |
| season 1 | 0.0932 ± 0.0044 (66/708) | 0.0911 ± 0.0106 (43/472) | 0.0924 ± 0.0048 (109/1180) |
| season 2 | 0.1031 ± 0.0103 (73/708) | 0.0911 ± 0.0078 (43/472) | 0.0983 ± 0.0069 (116/1180) |
| season 3 | 0.0734 ± 0.0094 (52/708) | 0.0657 ± 0.0050 (31/472) | 0.0703 ± 0.0059 (83/1180) |
| season 4 | 0.0621 ± 0.0048 (44/708) | 0.0742 ± 0.0101 (35/472) | 0.0669 ± 0.0050 (79/1180) |
| season 5 | 0.0607 ± 0.0094 (43/708) | 0.0572 ± 0.0084 (27/472) | 0.0593 ± 0.0064 (70/1180) |
| all | 0.0785 ± 0.0030 (278/3540) | 0.0758 ± 0.0039 (179/2360) | 0.0775 ± 0.0023 (457/5900) |

### Causes: points of fall since last satisfied, over sacked spells (share)

| set | sackings | results | finance | review | drift | largest: results/finance/review | stand-ins | on course | outside counted editions |
|---|---|---|---|---|---|---|---|---|---|
| seeds 21-32 | 278 | 9041 (0.693) | 883 (0.068) | 3128 (0.240) | 1144 | 272 / 1 / 5 | 0 | 0 | 0 |
| apart seeds 51-58 | 179 | 5769 (0.684) | 641 (0.076) | 2025 (0.240) | 773 | 172 / 7 / 0 | 0 | 0 | 0 |
| pooled 20 seeds | 457 | 14810 (0.689) | 1524 (0.071) | 5153 (0.240) | 1917 | 444 / 8 / 5 | 0 | 0 | 0 |

### Share of club-seasons charged ± SE by seed

| set | charged at all | charged to the full 15 | points: wages above 110% | points: cash | points: both | no weekly reading |
|---|---|---|---|---|---|---|
| seeds 21-32 | 0.0915 ± 0.0044 (324/3540) | 0.0576 ± 0.0048 (204/3540) | 2423 | 1153 | 305 | 0 |
| apart seeds 51-58 | 0.0886 ± 0.0074 (209/2360) | 0.0547 ± 0.0059 (129/2360) | 1644 | 729 | 130 | 0 |
| pooled 20 seeds | 0.0903 ± 0.0039 (533/5900) | 0.0564 ± 0.0036 (333/5900) | 4067 | 1882 | 435 | 0 |

weekly rows checked against the as-built rule and charge sizes: {'built': 299680}

## Q2. Mandates met, seeds 21-32: 3360 completed mandates; share met ± SE by seed (met/mandates). MISS = fifth outside 0.55-0.75

| group | fifth 1 (strongest) | fifth 2 | fifth 3 | fifth 4 | fifth 5 | all | max gap, points |
|---|---|---|---|---|---|---|---|
| all leagues | 0.6845 ± 0.0132 (460/672) | 0.7039 ± 0.0190 (473/672) | 0.6533 ± 0.0192 (439/672) | 0.6786 ± 0.0147 (456/672) | 0.7217 ± 0.0169 (485/672) | 0.6884 ± 0.0035 (2313/3360) | 6.8 |
| ar-d1-apertura | 0.7188 ± 0.0490 (69/96) | 0.7708 ± 0.0482 (74/96) MISS | 0.6458 ± 0.0506 (62/96) | 0.6250 ± 0.0596 (60/96) | 0.7917 ± 0.0320 (76/96) MISS | 0.7104 ± 0.0125 (341/480) | 16.7 MISS |
| ar-d1-clausura | 0.6667 ± 0.0308 (96/144) | 0.7153 ± 0.0280 (103/144) | 0.6944 ± 0.0474 (100/144) | 0.6319 ± 0.0332 (91/144) | 0.7361 ± 0.0305 (106/144) | 0.6889 ± 0.0099 (496/720) | 10.4 |
| eng-d1 | 0.6875 ± 0.0292 (99/144) | 0.6806 ± 0.0353 (98/144) | 0.6111 ± 0.0313 (88/144) | 0.6597 ± 0.0191 (95/144) | 0.6389 ± 0.0546 (92/144) | 0.6556 ± 0.0115 (472/720) | 7.6 |
| eng-d2 | 0.6528 ± 0.0226 (94/144) | 0.7014 ± 0.0315 (101/144) | 0.6736 ± 0.0416 (97/144) | 0.7639 ± 0.0353 (110/144) MISS | 0.7569 ± 0.0390 (109/144) MISS | 0.7097 ± 0.0137 (511/720) | 11.1 |
| pt-d1 | 0.7083 ± 0.0377 (102/144) | 0.6736 ± 0.0362 (97/144) | 0.6389 ± 0.0427 (92/144) | 0.6944 ± 0.0214 (100/144) | 0.7083 ± 0.0348 (102/144) | 0.6847 ± 0.0127 (493/720) | 6.9 |
| season 1 | 0.6094 ± 0.0268 (117/192) | 0.6927 ± 0.0331 (133/192) | 0.6510 ± 0.0348 (125/192) | 0.7135 ± 0.0331 (137/192) | 0.7031 ± 0.0232 (135/192) | 0.6740 ± 0.0086 (647/960) | 10.4 |
| season 2 | 0.7042 ± 0.0226 (169/240) | 0.7000 ± 0.0282 (168/240) | 0.6417 ± 0.0347 (154/240) | 0.6458 ± 0.0366 (155/240) | 0.7167 ± 0.0328 (172/240) | 0.6817 ± 0.0063 (818/1200) | 7.5 |
| season 3 | 0.7250 ± 0.0218 (174/240) | 0.7167 ± 0.0304 (172/240) | 0.6667 ± 0.0297 (160/240) | 0.6833 ± 0.0284 (164/240) | 0.7417 ± 0.0220 (178/240) | 0.7067 ± 0.0073 (848/1200) | 7.5 |

### Asked for the table's last place, seeds 21-32

completed mandates with target == clubs: 0 of 3360; without a place target: 0
all editions as first set (includes unfinished): 0 of 3840 club targets; 192 editions; MANDATE_MISSING 0; no rank 0
| league | clubs | editions | lowest place asked |
|---|---|---|---|
| ar-d1-apertura | 20 | 36 | 17 |
| ar-d1-clausura | 20 | 48 | 17 |
| eng-d1 | 20 | 36 | 16 |
| eng-d2 | 20 | 36 | 17 |
| pt-d1 | 20 | 36 | 17 |

rows recomputed vs the per-seed MANDATE_SUMMARY lines:
mandate counts and met counts agree

## Q2. Mandates met, apart seeds 33-40: 2240 completed mandates; share met ± SE by seed (met/mandates). MISS = fifth outside 0.55-0.75

| group | fifth 1 (strongest) | fifth 2 | fifth 3 | fifth 4 | fifth 5 | all | max gap, points |
|---|---|---|---|---|---|---|---|
| all leagues | 0.6920 ± 0.0221 (310/448) | 0.6808 ± 0.0217 (305/448) | 0.6920 ± 0.0193 (310/448) | 0.6897 ± 0.0219 (309/448) | 0.7054 ± 0.0095 (316/448) | 0.6920 ± 0.0080 (1550/2240) | 2.5 |
| ar-d1-apertura | 0.7812 ± 0.0658 (50/64) MISS | 0.6719 ± 0.0469 (43/64) | 0.7812 ± 0.0658 (50/64) MISS | 0.7031 ± 0.0469 (45/64) | 0.7500 ± 0.0472 (48/64) | 0.7375 ± 0.0170 (236/320) | 10.9 |
| ar-d1-clausura | 0.6667 ± 0.0472 (64/96) | 0.7188 ± 0.0471 (69/96) | 0.7396 ± 0.0292 (71/96) | 0.6250 ± 0.0315 (60/96) | 0.8125 ± 0.0305 (78/96) MISS | 0.7125 ± 0.0125 (342/480) | 18.8 MISS |
| eng-d1 | 0.6667 ± 0.0273 (64/96) | 0.6146 ± 0.0415 (59/96) | 0.6771 ± 0.0457 (65/96) | 0.6771 ± 0.0484 (65/96) | 0.6146 ± 0.0415 (59/96) | 0.6500 ± 0.0077 (312/480) | 6.2 |
| eng-d2 | 0.6979 ± 0.0350 (67/96) | 0.7188 ± 0.0521 (69/96) | 0.6458 ± 0.0409 (62/96) | 0.7396 ± 0.0367 (71/96) | 0.6458 ± 0.0540 (62/96) | 0.6896 ± 0.0133 (331/480) | 9.4 |
| pt-d1 | 0.6771 ± 0.0367 (65/96) | 0.6771 ± 0.0292 (65/96) | 0.6458 ± 0.0409 (62/96) | 0.7083 ± 0.0472 (68/96) | 0.7188 ± 0.0312 (69/96) | 0.6854 ± 0.0132 (329/480) | 7.3 |
| season 1 | 0.7422 ± 0.0382 (95/128) | 0.6953 ± 0.0433 (89/128) | 0.6406 ± 0.0483 (82/128) | 0.6406 ± 0.0469 (82/128) | 0.6797 ± 0.0300 (87/128) | 0.6797 ± 0.0105 (435/640) | 10.2 |
| season 2 | 0.6500 ± 0.0341 (104/160) | 0.6625 ± 0.0263 (106/160) | 0.7500 ± 0.0313 (120/160) | 0.7188 ± 0.0210 (115/160) | 0.6813 ± 0.0132 (109/160) | 0.6925 ± 0.0082 (554/800) | 10.0 |
| season 3 | 0.6937 ± 0.0333 (111/160) | 0.6875 ± 0.0337 (110/160) | 0.6750 ± 0.0453 (108/160) | 0.7000 ± 0.0472 (112/160) | 0.7500 ± 0.0094 (120/160) | 0.7013 ± 0.0148 (561/800) | 7.5 |

### Asked for the table's last place, apart seeds 33-40

completed mandates with target == clubs: 0 of 2240; without a place target: 0
all editions as first set (includes unfinished): 0 of 2560 club targets; 128 editions; MANDATE_MISSING 0; no rank 0
| league | clubs | editions | lowest place asked |
|---|---|---|---|
| ar-d1-apertura | 20 | 24 | 17 |
| ar-d1-clausura | 20 | 32 | 17 |
| eng-d1 | 20 | 24 | 16 |
| eng-d2 | 20 | 24 | 17 |
| pt-d1 | 20 | 24 | 17 |

rows recomputed vs the per-seed MANDATE_SUMMARY lines:
mandate counts and met counts agree
