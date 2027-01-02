Cloud run wboard-5-q1-30dec: DONE

Measured wip/board-refit 78e6d8fe2729d07c1f781474cc86c5f4fa026a5b. Computer clubs, England and Portugal, 5 seasons, lambda 0.3. V0 today; V2 only cash charged; V3 wages above 110% charged unless more than 12 weeks of cash or earning more than it spends, cash as today.

## Steps

- apt-get install of the four GTK/WebKit packages: exit 0. Rust 1.95.0: exit 0. `npm ci`: exit 0. Workspace builds.
- `cargo test --release -p season-harness --test measure_board_sack --no-run` (CARGO_INCREMENTAL=0, debug=0), unedited tree plus the measuring test: exit 0. With scratch edits: exit 0. The plain binary was built again after the edited build (copying the first one failed because the folder was missing), by reverting the edits; its hash differs from the edited one and it holds no OFM_MONEY string. The result branch starts from ae5e94e, the session's starting commit; the code measured is 78e6d8fe2. The wboard-3 scratch-edits.diff applied cleanly, unchanged; scratch_money.rs and measure_board_sack.rs unchanged. job.sh now runs computer clubs and the unedited build only; analyze5.py reuses analyze3.py's readers and definitions.
- 61 runs (1 unedited, 60 variant), 4 at a time: all exit 0, 30 to 48 s each.
- `python3 -I analyze5.py analyze3.py logs`: exit 0. Weekly rows checked against the variant definitions and charge sizes: 299452 V0, 299755 V2, 299729 V3.
- Q4, sanity: seed 21, unedited build against V0 through the edited build: PASS, table under Q4.

## Marks (0.03-0.08 sackings per club-season in every strength decile)

No variant passes on either seed set.

| variant | seeds 21-32 | seeds 51-58 | deciles missed, 21-32 | deciles missed, 51-58 |
|---|---|---|---|---|
| V0 | 1/10, MISS | 0/10, MISS | 1-9 high | all 10 high |
| V2 | 9/10, MISS | 7/10, MISS | 10 low | 1, 2 high; 10 low |
| V3 | 8/10, MISS | 6/10, MISS | 2, 3 high | 1, 2, 6 high; 10 low |

Badly run clubs (question 3): the cohort as defined has only 1 or 2 club-seasons of 5900 per variant, too few to answer.

EXTRA, not asked, clubs with any weekly reading below zero (V0, V2, V3): charged the full 15: 100/107, 94/99, 100/106; sacked in that season or the next: 34/91, 30/85, 28/87.

## Limits

- Q3: "negative for a whole season" almost never happens, so its shares say nothing. The two wider cohorts were not asked for.
- Q3: "manager" = the one in post at the season's first weekly charge reading; "sacked within that season and the next" counts seasons 1-4 only (rule3.txt).
- Standard errors are clustered by seed (12 and 8 seeds). A decile near 0.03 or 0.08 can be on either side by chance.
- Computer clubs only. Seeds 51-58 are reported apart, as the job asks (the earlier job's holdout).
- Q4 compares what the measurement prints, not the whole game state.
- V2/V3 weekly raw rows keep only charged, Warning/Critical or negative-balance weeks; V0 weekly rows are complete.

## Q1. Sackings per club-season ± SE by seed (sackings/club-seasons). MISS = decile outside 0.03-0.08

### seeds 21-32

| group | V0 | V2 | V3 |
|---|---|---|---|
| decile 1 (strongest) | 0.1131 ± 0.0180 (38/336) MISS | 0.0772 ± 0.0149 (26/337) | 0.0769 ± 0.0149 (26/338) |
| decile 2 | 0.1329 ± 0.0209 (46/346) MISS | 0.0698 ± 0.0111 (24/344) | 0.0875 ± 0.0145 (30/343) MISS |
| decile 3 | 0.1324 ± 0.0164 (47/355) MISS | 0.0702 ± 0.0133 (25/356) | 0.0924 ± 0.0130 (33/357) MISS |
| decile 4 | 0.1485 ± 0.0087 (53/357) MISS | 0.0756 ± 0.0137 (27/357) | 0.0618 ± 0.0107 (22/356) |
| decile 5 | 0.1620 ± 0.0191 (58/358) MISS | 0.0672 ± 0.0170 (24/357) | 0.0670 ± 0.0185 (24/358) |
| decile 6 | 0.1889 ± 0.0218 (68/360) MISS | 0.0588 ± 0.0126 (21/357) | 0.0587 ± 0.0085 (21/358) |
| decile 7 | 0.1513 ± 0.0186 (54/357) MISS | 0.0669 ± 0.0136 (24/359) | 0.0669 ± 0.0165 (24/359) |
| decile 8 | 0.1560 ± 0.0237 (56/359) MISS | 0.0419 ± 0.0125 (15/358) | 0.0447 ± 0.0104 (16/358) |
| decile 9 | 0.1086 ± 0.0199 (39/359) MISS | 0.0444 ± 0.0125 (16/360) | 0.0646 ± 0.0114 (23/356) |
| decile 10 | 0.0680 ± 0.0170 (24/353) | 0.0197 ± 0.0065 (7/355) MISS | 0.0336 ± 0.0102 (12/357) |
| **deciles inside** | 1/10 | 9/10 | 8/10 |
| eng-d1 | 0.0775 ± 0.0040 (89/1149) | 0.0391 ± 0.0039 (45/1152) | 0.0409 ± 0.0049 (47/1150) |
| eng-d2 | 0.1637 ± 0.0069 (195/1191) | 0.0715 ± 0.0053 (85/1188) | 0.0782 ± 0.0086 (93/1190) |
| pt-d1 | 0.1658 ± 0.0081 (199/1200) | 0.0658 ± 0.0085 (79/1200) | 0.0758 ± 0.0074 (91/1200) |
| season 1 | 0.1003 ± 0.0077 (71/708) | 0.0664 ± 0.0053 (47/708) | 0.0664 ± 0.0053 (47/708) |
| season 2 | 0.1356 ± 0.0078 (96/708) | 0.0805 ± 0.0070 (57/708) | 0.0847 ± 0.0081 (60/708) |
| season 3 | 0.1412 ± 0.0089 (100/708) | 0.0579 ± 0.0074 (41/708) | 0.0621 ± 0.0060 (44/708) |
| season 4 | 0.1540 ± 0.0142 (109/708) | 0.0452 ± 0.0094 (32/708) | 0.0621 ± 0.0103 (44/708) |
| season 5 | 0.1511 ± 0.0099 (107/708) | 0.0452 ± 0.0067 (32/708) | 0.0508 ± 0.0078 (36/708) |
| all | 0.1364 ± 0.0044 (483/3540) | 0.0590 ± 0.0042 (209/3540) | 0.0653 ± 0.0054 (231/3540) |

### holdout seeds 51-58

| group | V0 | V2 | V3 |
|---|---|---|---|
| decile 1 (strongest) | 0.1453 ± 0.0184 (34/234) MISS | 0.1325 ± 0.0177 (31/234) MISS | 0.1191 ± 0.0191 (28/235) MISS |
| decile 2 | 0.1739 ± 0.0388 (40/230) MISS | 0.0823 ± 0.0195 (19/231) MISS | 0.1039 ± 0.0180 (24/231) MISS |
| decile 3 | 0.1245 ± 0.0245 (29/233) MISS | 0.0515 ± 0.0113 (12/233) | 0.0558 ± 0.0131 (13/233) |
| decile 4 | 0.1398 ± 0.0287 (33/236) MISS | 0.0681 ± 0.0171 (16/235) | 0.0641 ± 0.0229 (15/234) |
| decile 5 | 0.1239 ± 0.0232 (29/234) MISS | 0.0468 ± 0.0168 (11/235) | 0.0769 ± 0.0168 (18/234) |
| decile 6 | 0.1229 ± 0.0251 (29/236) MISS | 0.0766 ± 0.0108 (18/235) | 0.0847 ± 0.0091 (20/236) MISS |
| decile 7 | 0.1471 ± 0.0318 (35/238) MISS | 0.0500 ± 0.0109 (12/240) | 0.0625 ± 0.0117 (15/240) |
| decile 8 | 0.1542 ± 0.0281 (37/240) MISS | 0.0420 ± 0.0123 (10/238) | 0.0418 ± 0.0123 (10/239) |
| decile 9 | 0.1417 ± 0.0216 (34/240) MISS | 0.0417 ± 0.0122 (10/240) | 0.0417 ± 0.0122 (10/240) |
| decile 10 | 0.0879 ± 0.0189 (21/239) MISS | 0.0209 ± 0.0088 (5/239) MISS | 0.0168 ± 0.0089 (4/238) MISS |
| **deciles inside** | 0/10 | 7/10 | 6/10 |
| eng-d1 | 0.0734 ± 0.0070 (56/763) | 0.0431 ± 0.0081 (33/766) | 0.0432 ± 0.0070 (33/764) |
| eng-d2 | 0.1907 ± 0.0118 (152/797) | 0.0819 ± 0.0048 (65/794) | 0.0892 ± 0.0069 (71/796) |
| pt-d1 | 0.1412 ± 0.0104 (113/800) | 0.0575 ± 0.0049 (46/800) | 0.0663 ± 0.0053 (53/800) |
| season 1 | 0.0805 ± 0.0095 (38/472) | 0.0572 ± 0.0115 (27/472) | 0.0572 ± 0.0115 (27/472) |
| season 2 | 0.1462 ± 0.0172 (69/472) | 0.0869 ± 0.0087 (41/472) | 0.0869 ± 0.0087 (41/472) |
| season 3 | 0.1441 ± 0.0124 (68/472) | 0.0487 ± 0.0093 (23/472) | 0.0551 ± 0.0089 (26/472) |
| season 4 | 0.1462 ± 0.0071 (69/472) | 0.0593 ± 0.0085 (28/472) | 0.0678 ± 0.0078 (32/472) |
| season 5 | 0.1631 ± 0.0136 (77/472) | 0.0530 ± 0.0075 (25/472) | 0.0657 ± 0.0113 (31/472) |
| all | 0.1360 ± 0.0054 (321/2360) | 0.0610 ± 0.0033 (144/2360) | 0.0665 ± 0.0044 (157/2360) |

## Q2. What the sackings came from, and who was charged

### seeds 21-32: points of fall since last satisfied, over sacked spells (share)

| variant | sackings | results | finance | review | drift | largest: results/finance/review | stand-ins | on course | outside counted editions |
|---|---|---|---|---|---|---|---|---|---|
| V0 | 483 | 11781 (0.536) | 6456 (0.293) | 3762 (0.171) | 1487 | 415 / 66 / 2 | 0 | 0 | 0 |
| V2 | 209 | 6830 (0.688) | 567 (0.057) | 2528 (0.255) | 917 | 205 / 3 / 1 | 0 | 0 | 0 |
| V3 | 231 | 7383 (0.671) | 856 (0.078) | 2771 (0.252) | 985 | 220 / 7 / 4 | 0 | 0 | 0 |

### seeds 21-32: share of club-seasons charged ± SE by seed

| variant | charged at all | charged to the full 15 |
|---|---|---|
| V0 | 0.5799 ± 0.0051 (2053/3540) | 0.5669 ± 0.0059 (2007/3540) |
| V2 | 0.0743 ± 0.0046 (263/3540) | 0.0319 ± 0.0035 (113/3540) |
| V3 | 0.0884 ± 0.0049 (313/3540) | 0.0486 ± 0.0049 (172/3540) |

V0 points charged by the week's cause: wages 101-110% 22132 (0.698), wages above 110% 9023 (0.285), cash 216 (0.007), both 322 (0.010)
V2 points charged by the week's cause: wages 101-110% 0 (0.000), wages above 110% 0 (0.000), cash 2662 (1.000), both 0 (0.000)
V3 points charged by the week's cause: wages 101-110% 0 (0.000), wages above 110% 2287 (0.651), cash 1074 (0.306), both 153 (0.044)
club-seasons with no weekly reading: {'V0': 0, 'V2': 0, 'V3': 0}

### holdout seeds 51-58: points of fall since last satisfied, over sacked spells (share)

| variant | sackings | results | finance | review | drift | largest: results/finance/review | stand-ins | on course | outside counted editions |
|---|---|---|---|---|---|---|---|---|---|
| V0 | 321 | 7816 (0.526) | 4494 (0.302) | 2550 (0.172) | 1299 | 258 / 61 / 2 | 0 | 0 | 0 |
| V2 | 144 | 4912 (0.712) | 337 (0.049) | 1646 (0.239) | 694 | 137 / 3 / 4 | 0 | 0 | 0 |
| V3 | 157 | 5278 (0.705) | 435 (0.058) | 1773 (0.237) | 771 | 151 / 5 / 1 | 0 | 0 | 0 |

### holdout seeds 51-58: share of club-seasons charged ± SE by seed

| variant | charged at all | charged to the full 15 |
|---|---|---|
| V0 | 0.5775 ± 0.0090 (1363/2360) | 0.5619 ± 0.0094 (1326/2360) |
| V2 | 0.0695 ± 0.0039 (164/2360) | 0.0305 ± 0.0052 (72/2360) |
| V3 | 0.0864 ± 0.0029 (204/2360) | 0.0496 ± 0.0041 (117/2360) |

V0 points charged by the week's cause: wages 101-110% 15018 (0.706), wages above 110% 5968 (0.280), cash 148 (0.007), both 152 (0.007)
V2 points charged by the week's cause: wages 101-110% 0 (0.000), wages above 110% 0 (0.000), cash 1650 (1.000), both 0 (0.000)
V3 points charged by the week's cause: wages 101-110% 0 (0.000), wages above 110% 1479 (0.642), cash 737 (0.320), both 88 (0.038)
club-seasons with no weekly reading: {'V0': 0, 'V2': 0, 'V3': 0}

## Q3. Clubs with a negative balance for a whole season, both seed sets pooled (seeds 21-32 and 51-58)

### Asked: highest daily balance since the previous close below zero

| variant | club-seasons in cohort | no weekly reading | manager charged the full 15 | manager sacked in that season or the next (seasons 1-4) | club charged at all |
|---|---|---|---|---|---|
| V0 | 2 of 5900 | 0 | 1.0000 (SE n/a) (2/2) | 0.0000 (SE n/a) (0/1) | 1.0000 (SE n/a) (2/2) |
| V2 | 1 of 5900 | 0 | 1.0000 (SE n/a) (1/1) | 1.0000 (SE n/a) (1/1) | 1.0000 (SE n/a) (1/1) |
| V3 | 1 of 5900 | 0 | 1.0000 (SE n/a) (1/1) | 0.0000 (SE n/a) (0/1) | 1.0000 (SE n/a) (1/1) |

### EXTRA, not asked: half or more of weekly readings below zero

| variant | club-seasons in cohort | no weekly reading | manager charged the full 15 | manager sacked in that season or the next (seasons 1-4) | club charged at all |
|---|---|---|---|---|---|
| V0 | 9 of 5900 | 0 | 0.8889 ± 0.0741 (8/9) | 0.0000 ± 0.0000 (0/7) | 1.0000 ± 0.0000 (9/9) |
| V2 | 8 of 5900 | 0 | 1.0000 ± 0.0000 (8/8) | 0.7143 ± 0.4082 (5/7) | 1.0000 ± 0.0000 (8/8) |
| V3 | 11 of 5900 | 0 | 1.0000 ± 0.0000 (11/11) | 0.3000 ± 0.1265 (3/10) | 1.0000 ± 0.0000 (11/11) |

### EXTRA, not asked: any weekly reading below zero

| variant | club-seasons in cohort | no weekly reading | manager charged the full 15 | manager sacked in that season or the next (seasons 1-4) | club charged at all |
|---|---|---|---|---|---|
| V0 | 107 of 5900 | 0 | 0.9346 ± 0.0219 (100/107) | 0.3736 ± 0.0752 (34/91) | 1.0000 ± 0.0000 (107/107) |
| V2 | 99 of 5900 | 0 | 0.9495 ± 0.0189 (94/99) | 0.3529 ± 0.0586 (30/85) | 1.0000 ± 0.0000 (99/99) |
| V3 | 106 of 5900 | 0 | 0.9434 ± 0.0214 (100/106) | 0.3218 ± 0.0429 (28/87) | 1.0000 ± 0.0000 (106/106) |

weekly rows checked against the variant definition and the charge sizes: {'V0': 299452, 'V2': 299755, 'V3': 299729}

## Q4. Seed 21: unedited build against V0 through the edited build

Compared without the WEEK lines (only the edited build prints them) and without the `test result ... finished in` timing line.

| build | lines compared | sha256 (first 16) | SACK | CLOSE | CLUB | WEEK lines |
|---|---|---|---|---|---|---|
| unedited | 683 | 4eefacf8b59e93b8 | 34 | 300 | 300 | 0 |
| edited, V0 | 683 | 4eefacf8b59e93b8 | 34 | 300 | 300 | 14978 |
