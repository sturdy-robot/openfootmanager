Cloud run wboard-3-q1-30dec: DONE

## Marks in plain words

- **Charged today:** 2058/3540 computer club-seasons are charged, 2017/3540 reach the full 15. Wages 101-110% carry 0.697 of the points.
- **Computer clubs, 0.03-0.08 in every decile:** no variant passes. Best: V2 λ0.3 (9/10; decile 10 low) and V3 λ0.3 (8/10). On holdout seeds 51-58 both fall to 6/10. V0 is 1/10 on both.
- **User, on course / met every mandate:** V1-V3 pass. The stricter "every completed season before any sacking" reading passes on all seasons and misses high on 18+ seniors.
- **User, one bad season and two in a row:** V1-V3 MISS both marks (low) on all careers, 12 and 24 seeds. The earlier run's 18+ seniors cut passes both, but its two-in-a-row samples are only 5-6 careers (12 seeds) and 7-9 (24).
- **Badly run clubs:** cannot be answered as asked: 1 of 3540 club-seasons stayed negative all season. Wider cohort, not the asked one (any weekly balance below zero), V0/V1/V2/V3: full 15 0.885/0.892/0.910/0.912, sacked that season or next 0.269/0.309/0.255/0.193.

## Steps

- `apt-get update && apt-get install` of the listed libraries: exit 0. Rust 1.95.0. No npm command was used.
- `cargo test --release -p season-harness --test measure_board_sack --no-run`, unedited and scratch trees: (CARGO_INCREMENTAL=0, debug=0): exit 0; this job's unedited build 55.06s, scratch build 55.87s.
- Seed 21, unedited, variant unset, and V0 traced: identical CLUB/SACK rows (md5 3d39e0f5fa2e6505f36d2157c6ae7006).
- V0 seeds 21-32 equal the earlier run's rows, computer and user.
- 228 runs (144 computer, 84 user): all exit 0, `1 passed; 0 failed`. Seed 21 V0: computer 43.48s, user 1542.11s. A container restart stopped the queue; unfinished runs were run again.
- Each variant's weekly rows were checked against its definition: V0 454457, V1 787955, V2 908926, V3 909265.

## Q1. What is charged today (V0, λ0.3)

Computer clubs, ENG+PT, seeds 21-32: 3540 club-seasons with weekly readings

| group | share of club-seasons ± SE | reach the full 15, share of all ± SE | median balance | median weekly net |
|---|---|---|---|---|
| all | 1.0000 ± 0.0000 (3540/3540) | 0.5698 ± 0.0045 (2017/3540) | 12123838 | -263797 |
| not charged | 0.4186 ± 0.0049 (1482/3540) | 0.0000 ± 0.0000 (0/3540) | 13174875 | -262213 |
| charged at all | 0.5814 ± 0.0049 (2058/3540) | 0.5698 ± 0.0045 (2017/3540) | 11359023 | -264931 |
| charged: wages 101-110% | 0.3980 ± 0.0064 (1409/3540) | 0.3927 ± 0.0060 (1390/3540) | 12805646 | -269731 |
| charged: wages above 110% | 0.1627 ± 0.0050 (576/3540) | 0.1624 ± 0.0050 (575/3540) | 9353353 | -253459 |
| charged: cash | 0.0076 ± 0.0008 (27/3540) | 0.0017 ± 0.0007 (6/3540) | 4808293 | -255736 |
| charged: both | 0.0130 ± 0.0011 (46/3540) | 0.0130 ± 0.0011 (46/3540) | 6420130 | -260866 |

points charged by the week's cause: wages 101-110% 22422 (0.697), wages above 110% 9215 (0.286), cash 177 (0.006), both 367 (0.011)

User's clubs, seeds 21-32, seasons he was in post: 1585 club-seasons with weekly readings

| group | share of club-seasons ± SE | reach the full 15, share of all ± SE | median balance | median weekly net |
|---|---|---|---|---|
| all | 1.0000 ± 0.0000 (1585/1585) | 0.3678 ± 0.0100 (583/1585) | 13517505 | -228986 |
| not charged | 0.6183 ± 0.0093 (980/1585) | 0.0000 ± 0.0000 (0/1585) | 13059228 | -223972 |
| charged at all | 0.3817 ± 0.0093 (605/1585) | 0.3678 ± 0.0100 (583/1585) | 14264932 | -235538 |
| charged: wages 101-110% | 0.3022 ± 0.0079 (479/1585) | 0.2946 ± 0.0084 (467/1585) | 16235356 | -237617 |
| charged: wages above 110% | 0.0732 ± 0.0080 (116/1585) | 0.0732 ± 0.0080 (116/1585) | 7203305 | -225470 |
| charged: cash | 0.0063 ± 0.0016 (10/1585) | 0.0000 ± 0.0000 (0/1585) | 5108525 | -244019 |
| charged: both | 0.0000 ± 0.0000 (0/1585) | 0.0000 ± 0.0000 (0/1585) | - | - |

points charged by the week's cause: wages 101-110% 7117 (0.801), wages above 110% 1740 (0.196), cash 26 (0.003), both 0 (0.000)

## Q2. Computer clubs

### Computer clubs, seeds 21-32: sackings per club-season ± SE by seed (sacks/club-seasons); ✗ = outside 0.03-0.08

| decile (1 strongest) | V0 λ0.3 | V1 λ0.2 | V1 λ0.3 | V1 λ0.5 | V2 λ0.2 | V2 λ0.3 | V2 λ0.5 | V3 λ0.2 | V3 λ0.3 | V3 λ0.5 |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 0.1068±0.0141 36/337 ✗ | 0.0909±0.0124 31/341 ✗ | 0.0828±0.0135 28/338 ✗ | 0.0621±0.0117 21/338 | 0.0651±0.0111 22/338 | 0.0651±0.0125 22/338 | 0.0592±0.0113 20/338 | 0.0562±0.0101 19/338 | 0.0651±0.0166 22/338 | 0.0680±0.0147 23/338 |
| 2 | 0.1810±0.0204 63/348 ✗ | 0.0941±0.0149 32/340 ✗ | 0.0758±0.0117 26/343 | 0.0959±0.0166 33/344 ✗ | 0.0872±0.0107 30/344 ✗ | 0.0758±0.0123 26/343 | 0.0959±0.0146 33/344 ✗ | 0.0816±0.0144 28/343 ✗ | 0.0760±0.0138 26/342 | 0.0843±0.0142 29/344 ✗ |
| 3 | 0.1761±0.0210 62/352 ✗ | 0.1067±0.0191 38/356 ✗ | 0.1039±0.0191 37/356 ✗ | 0.0812±0.0126 29/357 ✗ | 0.0698±0.0105 25/358 | 0.0728±0.0176 26/357 | 0.0534±0.0097 19/356 | 0.0810±0.0151 29/358 ✗ | 0.0782±0.0157 28/358 | 0.0562±0.0105 20/356 |
| 4 | 0.1573±0.0162 56/356 ✗ | 0.0843±0.0144 30/356 ✗ | 0.0871±0.0128 31/356 ✗ | 0.0648±0.0141 23/355 | 0.0761±0.0156 27/355 | 0.0676±0.0084 24/355 | 0.0650±0.0123 23/354 | 0.0819±0.0176 29/354 ✗ | 0.0815±0.0152 29/356 ✗ | 0.0535±0.0122 19/355 |
| 5 | 0.1253±0.0166 45/359 ✗ | 0.0944±0.0168 34/360 ✗ | 0.0833±0.0133 30/360 ✗ | 0.0950±0.0125 34/358 ✗ | 0.0559±0.0121 20/358 | 0.0780±0.0103 28/359 | 0.0641±0.0133 23/359 | 0.0669±0.0138 24/359 | 0.0641±0.0112 23/359 | 0.0669±0.0123 24/359 |
| 6 | 0.1389±0.0242 50/360 ✗ | 0.0780±0.0132 28/359 | 0.0836±0.0127 30/359 ✗ | 0.0833±0.0105 30/360 ✗ | 0.0670±0.0148 24/358 | 0.0559±0.0133 20/358 | 0.0556±0.0111 20/360 | 0.0894±0.0118 32/358 ✗ | 0.0613±0.0147 22/359 | 0.0639±0.0119 23/360 |
| 7 | 0.1648±0.0173 59/358 ✗ | 0.0812±0.0156 29/357 ✗ | 0.1173±0.0200 42/358 ✗ | 0.0754±0.0143 27/358 | 0.0613±0.0090 22/359 | 0.0615±0.0116 22/358 | 0.0476±0.0113 17/357 | 0.0669±0.0071 24/359 | 0.0532±0.0105 19/357 | 0.0418±0.0083 15/359 |
| 8 | 0.1061±0.0210 38/358 ✗ | 0.0750±0.0175 27/360 | 0.0641±0.0127 23/359 | 0.0588±0.0111 21/357 | 0.0504±0.0120 18/357 | 0.0417±0.0102 15/360 | 0.0390±0.0108 14/359 | 0.0557±0.0119 20/359 | 0.0444±0.0118 16/360 | 0.0420±0.0094 15/357 |
| 9 | 0.1173±0.0214 42/358 ✗ | 0.0504±0.0089 18/357 | 0.0672±0.0150 24/357 | 0.0615±0.0196 22/358 | 0.0308±0.0097 11/357 | 0.0446±0.0119 16/359 | 0.0281±0.0101 10/356 ✗ | 0.0365±0.0098 13/356 | 0.0474±0.0120 17/359 | 0.0337±0.0102 12/356 |
| 10 | 0.0339±0.0083 12/354 | 0.0367±0.0107 13/354 | 0.0508±0.0121 18/354 | 0.0394±0.0070 14/355 | 0.0197±0.0050 7/356 ✗ | 0.0113±0.0049 4/353 ✗ | 0.0084±0.0044 3/357 ✗ | 0.0253±0.0095 9/356 ✗ | 0.0199±0.0066 7/352 ✗ | 0.0112±0.0048 4/356 ✗ |
| season 1 | 0.0749±0.0087 53/708 | 0.0537±0.0088 38/708 | 0.0537±0.0088 38/708 | 0.0537±0.0088 38/708 | 0.0537±0.0088 38/708 | 0.0537±0.0088 38/708 | 0.0537±0.0088 38/708 | 0.0537±0.0088 38/708 | 0.0537±0.0088 38/708 | 0.0537±0.0088 38/708 |
| season 2 | 0.1384±0.0108 98/708 | 0.1045±0.0100 74/708 | 0.1045±0.0093 74/708 | 0.0805±0.0109 57/708 | 0.1003±0.0090 71/708 | 0.1017±0.0083 72/708 | 0.0763±0.0103 54/708 | 0.1003±0.0090 71/708 | 0.1031±0.0090 73/708 | 0.0805±0.0109 57/708 |
| season 3 | 0.1497±0.0128 106/708 | 0.0763±0.0133 54/708 | 0.0777±0.0101 55/708 | 0.0636±0.0086 45/708 | 0.0480±0.0075 34/708 | 0.0494±0.0074 35/708 | 0.0381±0.0070 27/708 | 0.0551±0.0081 39/708 | 0.0508±0.0089 36/708 | 0.0410±0.0079 29/708 |
| season 4 | 0.1215±0.0112 86/708 | 0.0847±0.0106 60/708 | 0.0890±0.0100 63/708 | 0.0918±0.0074 65/708 | 0.0480±0.0065 34/708 | 0.0395±0.0060 28/708 | 0.0424±0.0057 30/708 | 0.0692±0.0085 49/708 | 0.0480±0.0069 34/708 | 0.0537±0.0062 38/708 |
| season 5 | 0.1695±0.0123 120/708 | 0.0763±0.0107 54/708 | 0.0833±0.0090 59/708 | 0.0692±0.0064 49/708 | 0.0410±0.0067 29/708 | 0.0424±0.0092 30/708 | 0.0466±0.0047 33/708 | 0.0424±0.0074 30/708 | 0.0395±0.0070 28/708 | 0.0311±0.0069 22/708 |
| all | 0.1308±0.0057 463/3540 | 0.0791±0.0049 280/3540 | 0.0816±0.0041 289/3540 | 0.0718±0.0029 254/3540 | 0.0582±0.0034 206/3540 | 0.0573±0.0039 203/3540 | 0.0514±0.0042 182/3540 | 0.0641±0.0040 227/3540 | 0.0590±0.0042 209/3540 | 0.0520±0.0039 184/3540 |
| deciles inside | 1/10 | 4/10 | 4/10 | 6/10 | 8/10 | 9/10 | 7/10 | 5/10 | 8/10 | 8/10 |

### Computer clubs, seeds 21-32: causes in sacked spells (points of fall since last satisfied, share)

| variant | sackings | results | finance | review | drift | largest: results/finance/review | stand-ins | on course | outside counted editions | seeds |
|---|---|---|---|---|---|---|---|---|---|---|
| V0 λ0.3 | 463 | 10953 (0.507) | 6609 (0.306) | 4058 (0.188) | 1981 | 372 / 86 / 5 | 0 | 0 | 0 | 12 |
| V1 λ0.2 | 280 | 7677 (0.595) | 2204 (0.171) | 3025 (0.234) | 916 | 256 / 22 / 2 | 0 | 0 | 0 | 12 |
| V1 λ0.3 | 289 | 8262 (0.599) | 2476 (0.180) | 3044 (0.221) | 1493 | 258 / 26 / 5 | 0 | 0 | 0 | 12 |
| V1 λ0.5 | 254 | 7702 (0.620) | 1946 (0.157) | 2779 (0.224) | 1507 | 239 / 13 / 2 | 0 | 0 | 0 | 12 |
| V2 λ0.2 | 206 | 6409 (0.676) | 568 (0.060) | 2502 (0.264) | 697 | 197 / 7 / 2 | 0 | 0 | 0 | 12 |
| V2 λ0.3 | 203 | 6723 (0.692) | 544 (0.056) | 2447 (0.252) | 1039 | 196 / 4 / 3 | 0 | 0 | 0 | 12 |
| V2 λ0.5 | 182 | 6255 (0.685) | 430 (0.047) | 2443 (0.268) | 1240 | 180 / 0 / 2 | 0 | 0 | 0 | 12 |
| V3 λ0.2 | 227 | 7015 (0.672) | 819 (0.079) | 2599 (0.249) | 766 | 218 / 7 / 2 | 0 | 0 | 0 | 12 |
| V3 λ0.3 | 209 | 6828 (0.683) | 682 (0.068) | 2492 (0.249) | 1108 | 198 / 7 / 4 | 0 | 0 | 0 | 12 |
| V3 λ0.5 | 184 | 6098 (0.667) | 591 (0.065) | 2452 (0.268) | 1105 | 175 / 3 / 6 | 0 | 0 | 0 | 12 |

rule scores (-deciles inside, worst distance, summed distance): {'V0 λ0.3': (-1, 0.101034, 0.553804), 'V1 λ0.2': (-4, 0.026742, 0.071715), 'V1 λ0.3': (-4, 0.037318, 0.078069), 'V1 λ0.5': (-6, 0.01593, 0.035468), 'V2 λ0.2': (-8, 0.010337, 0.017546), 'V2 λ0.3': (-9, 0.018669, 0.018669), 'V2 λ0.5': (-7, 0.021597, 0.039437), 'V3 λ0.2': (-5, 0.009385, 0.018664), 'V3 λ0.3': (-8, 0.010114, 0.011574), 'V3 λ0.5': (-8, 0.018764, 0.023066)}

### Computer clubs, holdout seeds 51-58: sackings per club-season ± SE by seed (sacks/club-seasons); ✗ = outside 0.03-0.08

| decile (1 strongest) | V0 λ0.3 | V2 λ0.3 | V3 λ0.3 |
|---|---|---|---|
| 1 | 0.1681±0.0320 39/232 ✗ | 0.0991±0.0215 23/232 ✗ | 0.0996±0.0206 23/231 ✗ |
| 2 | 0.1330±0.0323 31/233 ✗ | 0.0847±0.0191 20/236 ✗ | 0.0720±0.0216 17/236 |
| 3 | 0.1957±0.0261 45/230 ✗ | 0.0655±0.0182 15/229 | 0.0746±0.0124 17/228 |
| 4 | 0.1660±0.0331 39/235 ✗ | 0.0593±0.0155 14/236 | 0.0678±0.0143 16/236 |
| 5 | 0.1660±0.0176 39/235 ✗ | 0.0678±0.0158 16/236 | 0.0593±0.0155 14/236 |
| 6 | 0.1266±0.0160 30/237 ✗ | 0.0551±0.0180 13/236 | 0.0508±0.0169 12/236 |
| 7 | 0.1292±0.0160 31/240 ✗ | 0.0420±0.0105 10/238 | 0.0458±0.0108 11/240 |
| 8 | 0.1083±0.0164 26/240 ✗ | 0.0294±0.0076 7/238 ✗ | 0.0211±0.0089 5/237 ✗ |
| 9 | 0.0879±0.0109 21/239 ✗ | 0.0333±0.0109 8/240 | 0.0292±0.0098 7/240 ✗ |
| 10 | 0.0586±0.0187 14/239 | 0.0042±0.0042 1/239 ✗ | 0.0083±0.0055 2/240 ✗ |
| season 1 | 0.0911±0.0084 43/472 | 0.0614±0.0106 29/472 | 0.0614±0.0106 29/472 |
| season 2 | 0.1271±0.0143 60/472 | 0.0763±0.0085 36/472 | 0.0805±0.0089 38/472 |
| season 3 | 0.1314±0.0169 62/472 | 0.0466±0.0077 22/472 | 0.0593±0.0101 28/472 |
| season 4 | 0.1547±0.0168 73/472 | 0.0466±0.0062 22/472 | 0.0403±0.0132 19/472 |
| season 5 | 0.1631±0.0101 77/472 | 0.0381±0.0077 18/472 | 0.0212±0.0100 10/472 |
| all | 0.1335±0.0067 315/2360 | 0.0538±0.0031 127/2360 | 0.0525±0.0034 124/2360 |
| deciles inside | 1/10 | 6/10 | 6/10 |

### Computer clubs, holdout seeds 51-58: causes in sacked spells (points of fall since last satisfied, share)

| variant | sackings | results | finance | review | drift | largest: results/finance/review | stand-ins | on course | outside counted editions | seeds |
|---|---|---|---|---|---|---|---|---|---|---|
| V0 λ0.3 | 315 | 7476 (0.511) | 4516 (0.309) | 2639 (0.180) | 1299 | 249 / 63 / 3 | 0 | 0 | 0 | 8 |
| V2 λ0.3 | 127 | 4179 (0.693) | 202 (0.033) | 1651 (0.274) | 569 | 124 / 0 / 3 | 0 | 0 | 0 | 8 |
| V3 λ0.3 | 124 | 4055 (0.690) | 301 (0.051) | 1517 (0.258) | 534 | 123 / 1 / 0 | 0 | 0 | 0 | 8 |

rule scores (-deciles inside, worst distance, summed distance): {'V0 λ0.3': (-1, 0.115652, 0.560666), 'V2 λ0.3': (-6, 0.025816, 0.050288), 'V3 λ0.3': (-6, 0.021667, 0.05097)}

### Charges under each variant (computer clubs, seeds 21-32)
| variant | charged at all | full 15 |
|---|---|---|
| V0 λ0.3 | 0.5814 ± 0.0049 (2058/3540) | 0.5698 ± 0.0045 (2017/3540) |
| V1 λ0.2 | 0.2325 ± 0.0050 (823/3540) | 0.2020 ± 0.0050 (715/3540) |
| V1 λ0.3 | 0.2263 ± 0.0051 (801/3540) | 0.1980 ± 0.0047 (701/3540) |
| V1 λ0.5 | 0.2308 ± 0.0051 (817/3540) | 0.2034 ± 0.0060 (720/3540) |
| V2 λ0.2 | 0.0718 ± 0.0038 (254/3540) | 0.0328 ± 0.0025 (116/3540) |
| V2 λ0.3 | 0.0754 ± 0.0040 (267/3540) | 0.0347 ± 0.0028 (123/3540) |
| V2 λ0.5 | 0.0754 ± 0.0042 (267/3540) | 0.0342 ± 0.0031 (121/3540) |
| V3 λ0.2 | 0.0853 ± 0.0030 (302/3540) | 0.0492 ± 0.0032 (174/3540) |
| V3 λ0.3 | 0.0881 ± 0.0032 (312/3540) | 0.0517 ± 0.0029 (183/3540) |
| V3 λ0.5 | 0.0876 ± 0.0036 (310/3540) | 0.0520 ± 0.0034 (184/3540) |

## Q3. User's manager

### User's manager, λ0.3, seeds 21-32, all seasons

| mark | target | V0 | V1 | V2 | V3 |
|---|---|---|---|---|---|
| sacked while on course (share of sackings) | 0 | 0.0000 ± 0.0000 (0/93) PASS | 0.0000 ± 0.0000 (0/53) PASS | 0.0000 ± 0.0000 (0/49) PASS | 0.0000 ± 0.0000 (0/45) PASS |
| met every mandate (incl. sacking season) and still sacked | ≤0.03 | 0.0114 ± 0.0112 (1/88) PASS | 0.0000 ± 0.0000 (0/79) PASS | 0.0000 ± 0.0000 (0/92) PASS | 0.0000 ± 0.0000 (0/87) PASS |
|   variant: met every completed season before any sacking, and sacked | ≤0.03 | 0.1212 ± 0.0297 (12/99) MISS high | 0.0247 ± 0.0166 (2/81) PASS | 0.0213 ± 0.0151 (2/94) PASS | 0.0225 ± 0.0154 (2/89) PASS |
| one season >=13 under: sacked by end of the next | 0.35-0.55 | 0.4510 ± 0.0307 (69/153) PASS | 0.2727 ± 0.0406 (42/154) MISS low | 0.2635 ± 0.0341 (39/148) MISS low | 0.2533 ± 0.0403 (38/150) MISS low |
| two >=13-under seasons in a row: sacked by end of the second | 0.78-0.92 | 0.9444 ± 0.0581 (17/18) MISS high | 0.4286 ± 0.1195 (6/14) MISS low | 0.5385 ± 0.1595 (7/13) MISS low | 0.4000 ± 0.1070 (6/15) MISS low |
|   variant: pairs from seasons <=3+4, sacked by end of the season after | 0.78-0.92 | 0.9333 ± 0.0706 (14/15) MISS high | 0.5556 ± 0.1749 (5/9) MISS low | 0.6250 ± 0.1830 (5/8) MISS low | 0.7143 ± 0.1844 (5/7) MISS low |

### User's manager, λ0.3, seeds 21-32, only seasons with 18+ seniors

| mark | target | V0 | V1 | V2 | V3 |
|---|---|---|---|---|---|
| met every mandate (incl. sacking season) and still sacked | ≤0.03 | 0.0000 ± 0.0000 (0/10) PASS | 0.0000 ± 0.0000 (0/9) PASS | 0.0000 ± 0.0000 (0/7) PASS | 0.0000 ± 0.0000 (0/11) PASS |
|   variant: met every completed season before any sacking, and sacked | ≤0.03 | 0.4444 ± 0.1317 (8/18) MISS high | 0.1818 ± 0.1143 (2/11) MISS high | 0.2222 ± 0.1528 (2/9) MISS high | 0.1538 ± 0.1133 (2/13) MISS high |
| one season >=13 under: sacked by end of the next | 0.35-0.55 | 0.5556 ± 0.0543 (50/90) MISS high | 0.4198 ± 0.0588 (34/81) PASS | 0.3951 ± 0.0637 (32/81) PASS | 0.3924 ± 0.0578 (31/79) PASS |
| two >=13-under seasons in a row: sacked by end of the second | 0.78-0.92 | 1.0000 ± 0.0000 (9/9) MISS high | 0.8333 ± 0.1757 (5/6) PASS | 0.8333 ± 0.1667 (5/6) PASS | 0.8000 ± 0.2000 (4/5) PASS |
|   variant: pairs from seasons <=3+4, sacked by end of the season after | 0.78-0.92 | 1.0000 ± 0.0000 (9/9) MISS high | 0.8333 ± 0.1757 (5/6) PASS | 0.8000 ± 0.2000 (4/5) PASS | 0.8000 ± 0.2000 (4/5) PASS |

sacked within 5 seasons, seeds 21-32: {'V0': '0.2583 ± 0.0210 (93/360)', 'V1': '0.1472 ± 0.0194 (53/360)', 'V2': '0.1361 ± 0.0181 (49/360)', 'V3': '0.1250 ± 0.0184 (45/360)'}
careers: {'V0': 360, 'V1': 360, 'V2': 360, 'V3': 360}
fall since last satisfied over user sackings (results/finance/review): {'V0': (2410, 903, 1184), 'V1': (1756, 79, 779), 'V2': (1629, 25, 750), 'V3': (1478, 25, 700)}

### User's manager, λ0.3, pooled seeds 21-44, all seasons

| mark | target | V1 | V2 | V3 |
|---|---|---|---|---|
| sacked while on course (share of sackings) | 0 | 0.0000 ± 0.0000 (0/105) PASS | 0.0000 ± 0.0000 (0/98) PASS | 0.0000 ± 0.0000 (0/99) PASS |
| met every mandate (incl. sacking season) and still sacked | ≤0.03 | 0.0000 ± 0.0000 (0/165) PASS | 0.0000 ± 0.0000 (0/177) PASS | 0.0000 ± 0.0000 (0/165) PASS |
|   variant: met every completed season before any sacking, and sacked | ≤0.03 | 0.0120 ± 0.0083 (2/167) PASS | 0.0112 ± 0.0079 (2/179) PASS | 0.0120 ± 0.0083 (2/167) PASS |
| one season >=13 under: sacked by end of the next | 0.35-0.55 | 0.2727 ± 0.0235 (81/297) MISS low | 0.2730 ± 0.0200 (80/293) MISS low | 0.2682 ± 0.0238 (81/302) MISS low |
| two >=13-under seasons in a row: sacked by end of the second | 0.78-0.92 | 0.5417 ± 0.0951 (13/24) MISS low | 0.5769 ± 0.1120 (15/26) MISS low | 0.5714 ± 0.0894 (16/28) MISS low |
|   variant: pairs from seasons <=3+4, sacked by end of the season after | 0.78-0.92 | 0.7333 ± 0.1171 (11/15) MISS low | 0.6875 ± 0.1233 (11/16) MISS low | 0.7333 ± 0.0960 (11/15) MISS low |

### User's manager, λ0.3, pooled seeds 21-44, only seasons with 18+ seniors

| mark | target | V1 | V2 | V3 |
|---|---|---|---|---|
| met every mandate (incl. sacking season) and still sacked | ≤0.03 | 0.0000 ± 0.0000 (0/13) PASS | 0.0000 ± 0.0000 (0/13) PASS | 0.0000 ± 0.0000 (0/15) PASS |
|   variant: met every completed season before any sacking, and sacked | ≤0.03 | 0.1333 ± 0.0897 (2/15) MISS high | 0.1333 ± 0.0932 (2/15) MISS high | 0.1176 ± 0.0854 (2/17) MISS high |
| one season >=13 under: sacked by end of the next | 0.35-0.55 | 0.4204 ± 0.0364 (66/157) PASS | 0.4118 ± 0.0405 (63/153) PASS | 0.4172 ± 0.0397 (63/151) PASS |
| two >=13-under seasons in a row: sacked by end of the second | 0.78-0.92 | 0.8889 ± 0.1135 (8/9) PASS | 0.8750 ± 0.1250 (7/8) PASS | 0.8571 ± 0.1429 (6/7) PASS |
|   variant: pairs from seasons <=3+4, sacked by end of the season after | 0.78-0.92 | 0.8889 ± 0.1135 (8/9) PASS | 0.8571 ± 0.1429 (6/7) PASS | 0.8571 ± 0.1429 (6/7) PASS |

sacked within 5 seasons, pooled seeds 21-44: {'V1': '0.1458 ± 0.0106 (105/720)', 'V2': '0.1361 ± 0.0102 (98/720)', 'V3': '0.1375 ± 0.0124 (99/720)'}
careers: {'V1': 720, 'V2': 720, 'V3': 720}
fall since last satisfied over user sackings (results/finance/review): {'V1': (3368, 247, 1520), 'V2': (3177, 29, 1550), 'V3': (3211, 29, 1575)}

## Q4. Are badly run clubs still punished?

SE shows nan where the cohort is one club-season.

That club-season (seed 32, pt-d1, season 3): under V1-V3 the manager counted (in post at the first weekly post) left after four uncharged weeks. His replacement reached 15 that season, and was sacked in the next under V1 only. Under V0 one manager served throughout. The extra cohorts use the same rule for whose charge and sacking count.

### Computer clubs negative for a whole season (highest daily balance < 0), seeds 21-32

| variant | club-seasons in cohort | no weekly reading | manager charged the full 15 | club charged at all | manager sacked in that season or the next (seasons 1-4) | same, seasons 1-5 (season 5 has no next) |
|---|---|---|---|---|---|---|
| V0 λ0.3 | 1 of 3540 | 0 | 1.0000 ± nan (1/1) | 1.0000 ± nan (1/1) | 1.0000 ± nan (1/1) | 1.0000 ± nan (1/1) |
| V1 λ0.3 | 1 of 3540 | 0 | 0.0000 ± nan (0/1) | 1.0000 ± nan (1/1) | 0.0000 ± nan (0/1) | 0.0000 ± nan (0/1) |
| V2 λ0.3 | 1 of 3540 | 0 | 0.0000 ± nan (0/1) | 1.0000 ± nan (1/1) | 0.0000 ± nan (0/1) | 0.0000 ± nan (0/1) |
| V3 λ0.3 | 1 of 3540 | 0 | 0.0000 ± nan (0/1) | 1.0000 ± nan (1/1) | 0.0000 ± nan (0/1) | 0.0000 ± nan (0/1) |

### Extra cohort: any weekly reading below zero (same columns)

| variant | club-seasons in cohort | no weekly reading | manager charged the full 15 | club charged at all | manager sacked in that season or the next (seasons 1-4) | same, seasons 1-5 (season 5 has no next) |
|---|---|---|---|---|---|---|
| V0 λ0.3 | 61 of 3540 | 0 | 0.8852 ± 0.0342 (54/61) | 1.0000 ± 0.0000 (61/61) | 0.2692 ± 0.0569 (14/52) | 0.2459 ± 0.0500 (15/61) |
| V1 λ0.3 | 65 of 3540 | 0 | 0.8923 ± 0.0283 (58/65) | 1.0000 ± 0.0000 (65/65) | 0.3091 ± 0.0773 (17/55) | 0.2923 ± 0.0764 (19/65) |
| V2 λ0.3 | 67 of 3540 | 0 | 0.9104 ± 0.0243 (61/67) | 1.0000 ± 0.0000 (67/67) | 0.2545 ± 0.0692 (14/55) | 0.2537 ± 0.0759 (17/67) |
| V3 λ0.3 | 68 of 3540 | 0 | 0.9118 ± 0.0229 (62/68) | 1.0000 ± 0.0000 (68/68) | 0.1930 ± 0.0624 (11/57) | 0.1912 ± 0.0677 (13/68) |

### Extra cohort: half or more of weekly readings below zero (same columns)

| variant | club-seasons in cohort | no weekly reading | manager charged the full 15 | club charged at all | manager sacked in that season or the next (seasons 1-4) | same, seasons 1-5 (season 5 has no next) |
|---|---|---|---|---|---|---|
| V0 λ0.3 | 7 of 3540 | 0 | 0.8571 ± 0.0816 (6/7) | 1.0000 ± 0.0000 (7/7) | 0.7500 ± 0.1250 (3/4) | 0.4286 ± 0.1453 (3/7) |
| V1 λ0.3 | 11 of 3540 | 0 | 0.9091 ± 0.0523 (10/11) | 1.0000 ± 0.0000 (11/11) | 0.5455 ± 0.1326 (6/11) | 0.5455 ± 0.1326 (6/11) |
| V2 λ0.3 | 14 of 3540 | 0 | 0.9286 ± 0.0433 (13/14) | 1.0000 ± 0.0000 (14/14) | 0.4545 ± 0.2095 (5/11) | 0.4286 ± 0.2362 (6/14) |
| V3 λ0.3 | 14 of 3540 | 0 | 0.9286 ± 0.0433 (13/14) | 1.0000 ± 0.0000 (14/14) | 0.4545 ± 0.2095 (5/11) | 0.4286 ± 0.2362 (6/14) |

## Limits

- SE is across seeds. England and Portugal only; the harness's kept-in-post club is excluded.
- Balances are mostly large (median about 12M) and debt is very rare, so these worlds say little about badly run clubs.
- "Weekly net" is the projected net. Causes are each spell's net fall in Stint.pressure since last satisfied.
- Q4's next season exists only for seasons 1-4. The two extra cohorts were not asked for.
- User careers only renew contracts (weekly delegation), sign nobody and lose seniors; hence the 18+ tables. Two-in-a-row samples are small.
- V0 was not run for the user on seeds 33-44.
- Variants also change the level named in the board's pressure letter.
- Raw rows: `board-sack/*.txt.gz`. V1-V3 computer weekly rows are kept only where charged or negative.
