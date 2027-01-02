Cloud run wboard-6-q2-30dec: PARTIAL

Setup OK; release build OK (3m 41s). Seeds 21-32 done (24/24 jobs rc 0) on wip/board-refit 78e6d8fe2; seeds 33-44 running.


### Q1 marks, seeds 21-32, all seasons

| mark | target | V2 | V3 |
|---|---|---|---|
| sacked while on course (share of sackings) | 0 | 0.0000 ± 0.0000 (0/63) PASS | 0.0000 ± 0.0000 (0/57) PASS |
| met every mandate (incl. sacking season) and still sacked | ≤0.03 | 0.0000 ± 0.0000 (0/94) PASS | 0.0000 ± 0.0000 (0/90) PASS |
|   variant: met every completed season before any sacking, and sacked | ≤0.03 | 0.0105 ± 0.0106 (1/95) PASS | 0.0110 ± 0.0112 (1/91) PASS |
| one season >=13 under: sacked by end of the next | 0.35-0.55 | 0.3208 ± 0.0280 (51/159) MISS low | 0.2654 ± 0.0324 (43/162) MISS low |
| two >=13-under seasons in a row: sacked by end of the second | 0.78-0.92 | 0.6500 ± 0.1070 (13/20) MISS low | 0.3636 ± 0.1348 (8/22) MISS low |
|   variant: pairs from seasons <=3+4, sacked by end of the season after | 0.78-0.92 | 0.7692 ± 0.0913 (10/13) MISS low | 0.6364 ± 0.1159 (7/11) MISS low |

### Q1 marks, seeds 21-32, only seasons with 18+ seniors

| mark | target | V2 | V3 |
|---|---|---|---|
| sacked while on course (share of sackings) | 0 | 0.0000 ± 0.0000 (0/45) PASS | 0.0000 ± 0.0000 (0/41) PASS |
| met every mandate (incl. sacking season) and still sacked | ≤0.03 | 0.0000 ± 0.0000 (0/13) PASS | 0.0000 ± 0.0000 (0/9) PASS |
|   variant: met every completed season before any sacking, and sacked | ≤0.03 | 0.0714 ± 0.0693 (1/14) MISS high | 0.1000 ± 0.0920 (1/10) MISS high |
| one season >=13 under: sacked by end of the next | 0.35-0.55 | 0.4348 ± 0.0461 (40/92) PASS | 0.3804 ± 0.0465 (35/92) PASS |
| two >=13-under seasons in a row: sacked by end of the second | 0.78-0.92 | 0.8333 ± 0.1757 (5/6) PASS | 0.6000 ± 0.2449 (3/5) MISS low |
|   variant: pairs from seasons <=3+4, sacked by end of the season after | 0.78-0.92 | 1.0000 ± 0.0000 (5/5) MISS high | 1.0000 ± 0.0000 (3/3) MISS high |

### Q2 sackings within 5 seasons, seeds 21-32

| measure | V2 | V3 |
|---|---|---|
| sacked within 5 seasons | 0.1750 ± 0.0175 (63/360) | 0.1583 ± 0.0170 (57/360) |
| sacked in season 1 (share of careers) | 0.0444 ± 0.0075 (16/360) | 0.0444 ± 0.0075 (16/360) |
| sacked in season 2 (share of careers) | 0.0583 ± 0.0102 (21/360) | 0.0528 ± 0.0096 (19/360) |
| sacked in season 3 (share of careers) | 0.0278 ± 0.0069 (10/360) | 0.0250 ± 0.0073 (9/360) |
| sacked in season 4 (share of careers) | 0.0250 ± 0.0060 (9/360) | 0.0167 ± 0.0050 (6/360) |
| sacked in season 5 (share of careers) | 0.0194 ± 0.0076 (7/360) | 0.0194 ± 0.0064 (7/360) |
| results: share of points fallen since last satisfied | 0.6408 ± 0.0131 (1980/3090) | 0.6355 ± 0.0109 (1752/2757) |
| largest cause is results (ties: results, finance, review) | 0.8730 ± 0.0321 (55/63) | 0.8246 ± 0.0416 (47/57) |
| finance: share of points fallen since last satisfied | 0.0395 ± 0.0167 (122/3090) | 0.0225 ± 0.0118 (62/2757) |
| largest cause is finance (ties: results, finance, review) | 0.0476 ± 0.0286 (3/63) | 0.0175 ± 0.0182 (1/57) |
| review: share of points fallen since last satisfied | 0.3197 ± 0.0152 (988/3090) | 0.3420 ± 0.0112 (943/2757) |
| largest cause is review (ties: results, finance, review) | 0.0794 ± 0.0256 (5/63) | 0.1579 ± 0.0415 (9/57) |
| drift, sum of points | 327 | 280 |

### Q3 under 18 seniors, seeds 21-32


V2: how common (share of seasons in post with < 18 seniors at first match)

| group | share < 18 ± SE | median seniors |
|---|---|---|
| all | 0.4300 ± 0.0100 (707/1644) | 18.0 |
| season 1 | 0.0000 ± 0.0000 (0/360) | 19.0 |
| season 2 | 0.0843 ± 0.0128 (29/344) | 19.0 |
| season 3 | 0.4706 ± 0.0280 (152/323) | 18 |
| season 4 | 0.7891 ± 0.0162 (247/313) | 16 |
| season 5 | 0.9178 ± 0.0160 (279/304) | 15.0 |
| deciles 1-3 | 0.3860 ± 0.0272 (188/487) | 18 |
| deciles 4-7 | 0.4355 ± 0.0107 (287/659) | 18 |
| deciles 8-10 | 0.4659 ± 0.0166 (232/498) | 18.0 |

V2: under 18 against 18+

| measure | < 18 | 18+ |
|---|---|---|
| seasons | 707 | 937 |
| sacked in this season | 0.0255 ± 0.0077 (18/707) | 0.0480 ± 0.0047 (45/937) |
| mandate met (final table) | 0.7652 ± 0.0174 (541/707) | 0.7343 ± 0.0152 (688/937) |
| >= 13 points under request | 0.1556 ± 0.0178 (110/707) | 0.1398 ± 0.0091 (131/937) |
| mean shortfall, points | 0.983 ± 0.596 (n 707) | -0.377 ± 0.419 (n 937) |
| mean requested points | 48.336 ± 0.492 (n 707) | 53.077 ± 0.406 (n 937) |
| mean points won | 47.352 ± 0.704 (n 707) | 53.455 ± 0.672 (n 937) |
| mean place | 12.238 ± 0.249 (n 707) | 10.305 ± 0.260 (n 937) |
| mean satisfaction at season close | 69.617 ± 0.302 (n 689) | 64.126 ± 0.752 (n 895) |
| sackings in this group: mean results | 30.333 ± 1.669 (n 18) | 31.867 ± 1.030 (n 45) |
| sackings in this group: mean finance | 2.000 ± 1.393 (n 18) | 1.911 ± 0.956 (n 45) |
| sackings in this group: mean review | 20.444 ± 1.407 (n 18) | 13.778 ± 1.078 (n 45) |
| sackings in this group: mean drift | 6.611 ± 1.051 (n 18) | 4.622 ± 0.593 (n 45) |

V2: sacked in the season, by season number

| season | < 18 | 18+ |
|---|---|---|
| 1 | - (0/0) | 0.0444 ± 0.0075 (16/360) |
| 2 | 0.0345 ± 0.0341 (1/29) | 0.0635 ± 0.0104 (20/315) |
| 3 | 0.0329 ± 0.0131 (5/152) | 0.0292 ± 0.0109 (5/171) |
| 4 | 0.0202 ± 0.0071 (5/247) | 0.0606 ± 0.0274 (4/66) |
| 5 | 0.0251 ± 0.0101 (7/279) | 0.0000 ± 0.0000 (0/25) |

V3: how common (share of seasons in post with < 18 seniors at first match)

| group | share < 18 ± SE | median seniors |
|---|---|---|
| all | 0.4278 ± 0.0088 (708/1655) | 18 |
| season 1 | 0.0000 ± 0.0000 (0/360) | 19.0 |
| season 2 | 0.0843 ± 0.0128 (29/344) | 19.0 |
| season 3 | 0.4677 ± 0.0270 (152/325) | 18 |
| season 4 | 0.7816 ± 0.0168 (247/316) | 16.0 |
| season 5 | 0.9032 ± 0.0123 (280/310) | 15.0 |
| deciles 1-3 | 0.3811 ± 0.0258 (186/488) | 18.0 |
| deciles 4-7 | 0.4337 ± 0.0096 (288/664) | 18.0 |
| deciles 8-10 | 0.4652 ± 0.0162 (234/503) | 18 |

V3: under 18 against 18+

| measure | < 18 | 18+ |
|---|---|---|
| seasons | 708 | 947 |
| sacked in this season | 0.0226 ± 0.0051 (16/708) | 0.0433 ± 0.0051 (41/947) |
| mandate met (final table) | 0.7542 ± 0.0207 (534/708) | 0.7286 ± 0.0139 (690/947) |
| >= 13 points under request | 0.1596 ± 0.0165 (113/708) | 0.1457 ± 0.0085 (138/947) |
| mean shortfall, points | 1.617 ± 0.538 (n 708) | -0.420 ± 0.353 (n 947) |
| mean requested points | 48.200 ± 0.468 (n 708) | 53.217 ± 0.375 (n 947) |
| mean points won | 46.583 ± 0.666 (n 708) | 53.637 ± 0.557 (n 947) |
| mean place | 12.644 ± 0.242 (n 708) | 10.237 ± 0.221 (n 947) |
| mean satisfaction at season close | 67.794 ± 0.456 (n 694) | 63.798 ± 0.660 (n 908) |
| sackings in this group: mean results | 26.125 ± 1.687 (n 16) | 32.537 ± 0.935 (n 41) |
| sackings in this group: mean finance | 2.250 ± 1.692 (n 16) | 0.634 ± 0.391 (n 41) |
| sackings in this group: mean review | 22.188 ± 2.456 (n 16) | 14.341 ± 0.904 (n 41) |
| sackings in this group: mean drift | 6.625 ± 1.466 (n 16) | 4.244 ± 0.660 (n 41) |

V3: sacked in the season, by season number

| season | < 18 | 18+ |
|---|---|---|
| 1 | - (0/0) | 0.0444 ± 0.0075 (16/360) |
| 2 | 0.0000 ± 0.0000 (0/29) | 0.0603 ± 0.0106 (19/315) |
| 3 | 0.0395 ± 0.0164 (6/152) | 0.0173 ± 0.0126 (3/173) |
| 4 | 0.0121 ± 0.0062 (3/247) | 0.0435 ± 0.0226 (3/69) |
| 5 | 0.0250 ± 0.0086 (7/280) | 0.0000 ± 0.0000 (0/30) |

weekly rows checked against the variant definition: {'V2': 81538, 'V3': 82146}
