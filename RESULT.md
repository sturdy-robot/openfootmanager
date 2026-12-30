Cloud run w1652-measure-r1-30dec: DONE

**Findings**
- **Branch bug (Brazil-user career): Argentina players develop and retire only every other year.** br-s1-BR, days AR clubs developed: 2033-10-21, 2035-11-02, 2037-11-28 (then each year but only part of them); develop: every 12-06 rollover. 1988 pass gaps over 550 days (develop 0); 2151 player-seasons skipped; AR retirements 25,0,17,0,20,0,13,0,11,0. Also from a develop save loaded on the branch. My reading of `aging/calendar.rs`: on 2034-11-15 clausura 2033 finishes, `began` comes from archived apertura 2033 (2033-02-01), the last pass 2033-10-21 is not before it, so `due` skips; on 2035-11-02 `began` is 2034-02-01, so it runs.
- Item 1 is 0 on **both** versions in the plain runs: no league was mid-season at any rollover, so they can't show the fix. With Brazil's first season forced 150 days later: develop 14/29/18, branch 0/0/0.

**Setup / steps**
- apt install: exit 0. Rust 1.95.0 auto-installed. npm not used.
- `cargo test --release --no-run -p season-harness --test zz_measure`, both versions: exit 0. Branch compiles unchanged.
- All 22 measurement runs passed (`test result: ok. 1 passed` / exit 0).

**Method**
- Head 92813ddc9 vs merge base 3fa5d4cfb. Generated ENG+BR+AR world, default scope, 2033, 10 seasons (= user rollovers). Harness manager signs nobody.
- Scratch only: a log line in `develop_one_season` and in `restore_minimum_squad`; `db` dependency in season-harness; one test file.
- Item 2: "season" = club's first league fixture of season k to first of k+1; only players at one club from first to last fixture; 0/1/2+ development passes. Movers counted separately.


**1, 2: retiring mid-season; passes per player-season**

| run | retired | mid-season | 0 / 1 / 2+ | movers 0/1/2+ |
|---|---|---|---|---|
| base-s1-ENG | 2692 | 0 | [0, 22542, 0] | [0, 116, 0] |
| br-s1-ENG | 2684 | 0 | [0, 22516, 0] | [0, 170, 0] |
| base-s2-ENG | 2756 | 0 | [0, 22693, 0] | [0, 117, 0] |
| br-s2-ENG | 2752 | 0 | [0, 22602, 0] | [0, 159, 0] |
| base-s3-ENG | 2648 | 0 | [0, 22700, 0] | [0, 82, 0] |
| br-s3-ENG | 2672 | 0 | [0, 22802, 0] | [0, 118, 0] |
| base-s1-BR | 2763 | 0 | [0, 22064, 0] | [312, 124, 0] |
| br-s1-BR | 2746 | 0 | [2151, 19959, 0] | [313, 163, 0] |

Skipped examples, br-s1-BR: 8d1f4927, 34e8b7b9, e763ead0, 32dac986; each passed 2033-10-21, 2035-11-02, 2037-11-28. No double passes in any plain run. The 312/313 mover zeros in BR-user rows appear on both versions.

**Forced straddle (3 seasons, BR first season +150 days)**

| run | mid-season retirements | 0 / 1 / 2+ | passes <200d apart | pass gaps >550d |
|---|---|---|---|---|
| shift-base-s1 | 14 | [0, 5049, 532] | 0 | 0 |
| shift-br-s1 | 0 | [0, 5508, 90] | 0 | 502 |
| shift-base-s2 | 29 | [0, 5013, 523] | 0 | 0 |
| shift-br-s2 | 0 | [0, 5471, 94] | 0 | 489 |
| shift-base-s3 | 18 | [0, 5024, 532] | 0 | 0 |
| shift-br-s3 | 0 | [0, 5490, 93] | 0 | 498 |

Mid-season ones are all BR second tier at the 2034-04-18 rollover (e.g. 50976870, 33; d5e6629b, 35). No two passes are under 200 days apart. BR/3 "2+" (86/93/90, both versions) comes from my window merging same-numbered tables after the second tier skips a year. The branch's BR/4 "2+" (4/2/3) moved to English clubs after the BR season ended; the second pass is the English season's. Branch gaps >550d: seen with the second tier idle for a year after the forced straddle; not traced player by player.

**3: retirements per league per season (s1..s10), age p10/median/p90**
```
base-s1-ENG
  AR/0      29,14,19,15,12,18,8,17,10,7  age 33/34/36
  BR/3      22,15,9,16,12,14,4,14,17,17  age 33/34/36
  BR/4      14,9,13,12,19,18,16,18,17,16  age 33/35/36
  ENG/10    13,18,9,15,7,14,15,13,14,9  age 33/34/36
  ENG/11    31,25,13,11,11,9,17,18,9,11  age 33/34/36
  no-league 215,220,178,163,169,189,175,222,234,204  age 33/34/36
  all age 33/34/36
br-s1-ENG
  AR/0      30,14,19,14,12,13,7,14,11,7  age 33/34/36
  BR/3      20,15,10,12,12,14,10,15,15,13  age 33/34/36
  BR/4      11,9,14,12,18,17,10,13,9,16  age 33/34/36
  ENG/10    13,17,8,13,11,13,13,11,9,5  age 33/34/36
  ENG/11    31,24,16,11,12,11,19,17,13,11  age 33/34/36
  no-league 212,219,180,163,166,200,171,234,239,216  age 33/34/36
  all age 33/34/36
base-s2-ENG
  AR/0      32,24,13,11,18,15,17,12,8,5  age 33/34/36
  BR/3      18,21,19,21,15,11,6,12,13,16  age 33/34/36
  BR/4      29,13,8,16,15,7,22,10,17,15  age 33/34/36
  ENG/10    26,21,10,19,15,11,12,5,12,7  age 33/34/36
  ENG/11    28,23,13,12,17,14,11,16,10,18  age 33/35/36
  no-league 225,177,171,188,178,174,163,236,264,221  age 33/34/36
  all age 33/34/36
br-s2-ENG
  AR/0      30,25,13,11,18,13,15,10,8,6  age 33/34/36
  BR/3      11,22,19,15,14,13,12,16,7,14  age 33/34/36
  BR/4      25,13,8,14,11,7,17,20,18,21  age 33/34/36
  ENG/10    26,21,9,14,16,11,12,13,6,8  age 33/34/36
  ENG/11    28,25,17,16,13,12,12,11,13,15  age 33/34.5/36
  no-league 223,179,180,202,178,171,160,233,260,222  age 33/34/36
  all age 33/34/36
base-s3-ENG
  AR/0      25,17,20,13,11,19,11,10,9,7  age 33/34/36
  BR/3      23,19,18,10,13,13,16,13,12,19  age 33/34/36
  BR/4      18,12,10,15,15,11,13,15,19,13  age 33/35/36
  ENG/10    25,26,11,7,9,7,12,11,7,11  age 33/34/36
  ENG/11    25,21,14,10,9,10,14,14,15,14  age 33/34/36
  no-league 234,167,160,184,177,181,156,231,229,218  age 33/34/36
  all age 33/34/36
br-s3-ENG
  AR/0      26,18,17,9,12,18,10,10,11,7  age 33/34/36
  BR/3      15,18,18,7,15,15,13,12,13,10  age 33/34/36
  BR/4      17,14,10,16,14,12,16,14,14,18  age 33/35/36
  ENG/10    25,26,11,6,12,8,11,13,9,10  age 33/35/36
  ENG/11    25,22,15,12,7,9,18,11,19,8  age 33/34/36
  no-league 233,167,163,190,174,178,161,244,245,221  age 33/34/36
  all age 33/34/36
base-s1-BR
  AR/0      26,11,18,12,12,16,10,8,8,8  age 33/34/35.2
  BR/3      17,14,9,11,22,14,7,9,6,10  age 33/34/36
  BR/4      13,10,13,12,12,16,11,11,24,17  age 33/34/36
  ENG/10    11,17,22,8,9,15,14,17,6,9  age 33/34/36
  ENG/11    21,19,9,12,16,13,13,12,14,9  age 33/35/36
  no-league 185,216,188,205,191,212,216,236,222,239  age 33/34/36
  all age 33/34/36
br-s1-BR
  AR/0      25,0,17,0,20,0,13,0,11,0  age 33/34/35
  BR/3      18,12,11,14,18,8,9,12,13,8  age 33/34/36
  BR/4      13,10,13,16,12,17,7,7,21,15  age 33/34/36
  ENG/10    10,11,17,8,6,10,12,13,17,8  age 33/34/36
  ENG/11    15,8,11,12,18,10,9,15,14,10  age 33/34/36
  no-league 183,224,209,204,189,221,230,250,227,235  age 33/34/36
  all age 33/34/36
```
BR/3, BR/4 = Brazil tiers; ENG/10, ENG/11 = England; no-league = free agents.

**4: players after seasons 1, 5, 10**

| run | s | n | age mean | age sd | share 34+ | ovr mean | ovr sd | ovr 85+ |
|---|---|---|---|---|---|---|---|---|
| base-s1-ENG | 1 | 4347 | 24.025 | 5.618 | 0.0444 | 64.548 | 8.586 | 6 |
| base-s1-ENG | 5 | 4570 | 24.763 | 5.02 | 0.0287 | 66.834 | 6.623 | 1 |
| base-s1-ENG | 10 | 4747 | 25.611 | 5.074 | 0.0204 | 66.692 | 6.68 | 1 |
| br-s1-ENG | 1 | 4354 | 24.044 | 5.63 | 0.0452 | 64.559 | 8.585 | 8 |
| br-s1-ENG | 5 | 4567 | 24.796 | 5.032 | 0.0304 | 66.862 | 6.624 | 1 |
| br-s1-ENG | 10 | 4768 | 25.633 | 5.099 | 0.0227 | 66.755 | 6.68 | 0 |
| base-s2-ENG | 1 | 4294 | 24.117 | 5.576 | 0.0473 | 64.612 | 8.681 | 6 |
| base-s2-ENG | 5 | 4546 | 24.705 | 5.029 | 0.0244 | 66.643 | 6.674 | 1 |
| base-s2-ENG | 10 | 4751 | 25.59 | 5.149 | 0.0293 | 66.549 | 6.64 | 0 |
| br-s2-ENG | 1 | 4308 | 24.161 | 5.605 | 0.049 | 64.642 | 8.652 | 5 |
| br-s2-ENG | 5 | 4522 | 24.729 | 5.011 | 0.0252 | 66.697 | 6.634 | 1 |
| br-s2-ENG | 10 | 4713 | 25.627 | 5.165 | 0.0297 | 66.532 | 6.657 | 0 |
| base-s3-ENG | 1 | 4265 | 23.962 | 5.55 | 0.0413 | 64.464 | 8.793 | 3 |
| base-s3-ENG | 5 | 4528 | 24.673 | 5.032 | 0.0239 | 66.716 | 6.811 | 2 |
| base-s3-ENG | 10 | 4710 | 25.555 | 5.147 | 0.0236 | 66.609 | 6.567 | 1 |
| br-s3-ENG | 1 | 4274 | 23.984 | 5.565 | 0.0426 | 64.492 | 8.803 | 3 |
| br-s3-ENG | 5 | 4550 | 24.696 | 5.052 | 0.0259 | 66.727 | 6.839 | 2 |
| br-s3-ENG | 10 | 4757 | 25.566 | 5.148 | 0.025 | 66.643 | 6.505 | 1 |
| base-s1-BR | 1 | 4504 | 23.911 | 5.581 | 0.0429 | 64.817 | 8.521 | 7 |
| base-s1-BR | 5 | 4712 | 24.805 | 4.887 | 0.0287 | 66.684 | 6.929 | 1 |
| base-s1-BR | 10 | 4974 | 25.823 | 4.837 | 0.0265 | 66.471 | 6.759 | 3 |
| br-s1-BR | 1 | 4511 | 23.931 | 5.597 | 0.0448 | 64.827 | 8.512 | 7 |
| br-s1-BR | 5 | 4711 | 24.857 | 4.923 | 0.0323 | 66.526 | 6.977 | 3 |
| br-s1-BR | 10 | 5018 | 25.738 | 4.89 | 0.0265 | 66.324 | 6.853 | 2 |

**5: squad floor (checked every day)**

| run | smallest senior squad | emergency top-ups calls/signed/promoted | clubs ever below | club-days below | of which user club |
|---|---|---|---|---|---|
| base-s1-ENG | 6 | [6, 17, 20] | 1 | 814 | 814 |
| br-s1-ENG | 7 | [7, 19, 20] | 1 | 674 | 674 |
| base-s2-ENG | 5 | [5, 16, 22] | 1 | 1297 | 1297 |
| br-s2-ENG | 5 | [6, 17, 23] | 1 | 1036 | 1036 |
| base-s3-ENG | 4 | [5, 15, 25] | 1 | 1586 | 1586 |
| br-s3-ENG | 4 | [5, 15, 27] | 1 | 2284 | 2284 |
| base-s1-BR | 4 | [6, 24, 27] | 1 | 1528 | 1528 |
| br-s1-BR | 3 | [6, 23, 26] | 1 | 1161 | 1161 |

AI clubs: 0 club-days below the floor and 0 top-ups in all 8 runs. Every top-up and below-floor day is the user's club (the harness manager signs nobody), so the smallest squad is its.

**6: youth players signed per league per season (s1..s10)**
```
base-s1-ENG
  AR/0    60,32,28,26,27,33,29,31,29,32
  BR/3    60,24,29,30,32,35,31,29,29,23
  BR/4    60,21,30,18,26,27,33,38,29,26
  ENG/10  59,32,26,25,28,36,31,37,31,25
  ENG/11  60,36,28,30,27,30,32,47,42,27
br-s1-ENG
  AR/0    60,33,27,26,28,34,30,30,28,28
  BR/3    60,24,25,22,30,36,43,30,31,25
  BR/4    60,20,28,21,23,29,29,31,27,35
  ENG/10  59,33,27,30,31,33,27,35,36,27
  ENG/11  60,35,27,27,28,31,33,40,32,38
base-s2-ENG
  AR/0    60,34,25,26,30,31,31,32,28,23
  BR/3    60,28,31,30,31,32,29,34,35,32
  BR/4    60,27,29,25,25,39,35,37,31,29
  ENG/10  59,34,27,35,33,33,28,34,30,33
  ENG/11  60,36,33,25,30,34,43,29,30,33
br-s2-ENG
  AR/0    60,34,25,25,32,31,32,31,26,24
  BR/3    60,27,31,30,34,30,33,32,24,32
  BR/4    60,24,30,26,21,30,31,33,34,39
  ENG/10  59,32,27,33,21,30,30,32,28,32
  ENG/11  60,38,31,27,26,35,31,37,35,33
base-s3-ENG
  AR/0    60,34,30,23,25,31,30,25,28,28
  BR/3    60,30,35,29,33,30,29,34,31,38
  BR/4    60,26,23,35,33,29,38,29,36,32
  ENG/10  60,34,30,25,34,30,21,33,28,27
  ENG/11  60,43,27,24,28,27,31,38,38,33
br-s3-ENG
  AR/0    60,34,28,24,26,36,27,23,25,28
  BR/3    60,33,31,23,26,34,37,35,37,28
  BR/4    60,23,30,39,29,32,34,30,35,32
  ENG/10  60,37,28,26,38,26,33,35,30,31
  ENG/11  60,39,27,27,36,25,37,37,35,28
base-s1-BR
  AR/0    60,25,27,23,28,33,33,27,31,25
  BR/3    59,22,23,33,29,36,29,29,36,30
  BR/4    60,21,28,45,40,39,28,40,39,33
  ENG/10  60,19,29,23,33,44,46,28,30,27
  ENG/11  60,12,33,27,42,39,33,35,20,25
br-s1-BR
  AR/0    60,23,24,22,33,28,40,28,31,22
  BR/3    59,22,23,30,31,37,27,32,27,30
  BR/4    60,20,28,45,44,42,37,44,38,30
  ENG/10  60,13,29,23,32,43,39,27,34,28
  ENG/11  60,9,35,25,39,40,48,36,44,36
```

**7: awards**

| run | editions/records | no winner at all | winner retired before record date | retired same rollover | winner unknown |
|---|---|---|---|---|---|
| base-s1-ENG | 60/60 | 45 | 0 | 0 | 0 |
| br-s1-ENG | 60/60 | 46 | 0 | 0 | 0 |
| base-s2-ENG | 60/60 | 46 | 0 | 1 | 0 |
| br-s2-ENG | 60/60 | 46 | 0 | 0 | 0 |
| base-s3-ENG | 60/60 | 46 | 0 | 0 | 0 |
| br-s3-ENG | 60/60 | 45 | 0 | 0 | 0 |
| base-s1-BR | 60/60 | 46 | 0 | 0 | 0 |
| br-s1-BR | 60/60 | 44 | 1 | 2 | 0 |

No winner at all, per league (of 10); no record was ever rewritten:

| run | eng-d1 | eng-d2 | br-d1 | br-d2 | ar-apertura | ar-clausura |
|---|---|---|---|---|---|---|
| base/br s1-ENG | 0/0 | 5/6 | 10/10 | 10/10 | 10/10 | 10/10 |
| base/br s2-ENG | 0/0 | 6/6 | 10/10 | 10/10 | 10/10 | 10/10 |
| base/br s3-ENG | 0/0 | 6/5 | 10/10 | 10/10 | 10/10 | 10/10 |
| base/br s1-BR | 10/10 | 10/10 | 0/0 | 6/4 | 10/10 | 10/10 |

Leagues the user doesn't follow name none; why the followed second tier names none in 4-6 seasons I did not trace. The one winner retired before the record (br-s1-BR): br-d1 2042 golden boot, retired 2042-10-19, recorded 2042-12-06 (kept contender).

**8: develop save (real SaveManager), season 2 day 160, then loaded and played to the end of season 4**


**counts include the passes before the save**

| run | 0 / 1 / 2+ | pass gaps <200d | gaps >550d | mid-season retirements |
|---|---|---|---|---|
| cont-base-s1 | [0, 8256, 0] | 0 | 0 | 0 |
| cont-br-s1 | [0, 8243, 0] | 0 | 0 | 0 |
| cont-base-s2 | [0, 8244, 0] | 0 | 0 | 0 |
| cont-br-s2 | [0, 8238, 0] | 0 | 0 | 0 |
| cont-base-s3 | [0, 8228, 0] | 0 | 0 | 0 |
| cont-br-s3 | [0, 8224, 0] | 0 | 0 | 0 |
| cont-base-BR | [0, 8544, 0] | 0 | 0 | 0 |
| cont-br-BR | [935, 7628, 0] | 0 | 431 | 0 |

Nobody retired twice. ENG saves: nobody developed twice or skipped. BR save on branch: the AR bug above. ENG saves taken 2034-09-24, BR save 2034-05-14.

**9: seconds per season (s1..s10; observer time excluded; 4 runs side by side on 4 cores), save size after season 10**

| run | secs | mean | save bytes | match-stat rows |
|---|---|---|---|---|
| base-s1-ENG | 5.02, 4.96, 8.7, 14.41, 13.05, 10.54, 15.43, 21.88, 19.19, 11.6 | 12.478 | 189513728 | 172452 |
| br-s1-ENG | 4.93, 4.88, 7.52, 12.38, 11.02, 8.26, 12.78, 17.86, 15.8, 12.33 | 10.775 | 183037952 | 161597 |
| base-s2-ENG | 4.95, 4.87, 7.43, 12.06, 11.0, 8.29, 12.63, 18.11, 15.6, 12.23 | 10.716 | 183771136 | 162411 |
| br-s2-ENG | 4.92, 4.92, 7.51, 12.18, 13.01, 9.83, 14.92, 20.36, 18.41, 11.79 | 11.786 | 184692736 | 163301 |
| base-s3-ENG | 4.8, 4.72, 7.48, 11.98, 10.61, 7.8, 12.19, 17.57, 15.13, 11.98 | 10.427 | 183922688 | 162945 |
| br-s3-ENG | 4.72, 4.74, 7.45, 11.99, 10.72, 8.36, 12.53, 17.43, 15.01, 11.92 | 10.487 | 190119936 | 172872 |
| base-s1-BR | 6.0, 4.62, 5.32, 11.93, 11.82, 9.32, 9.47, 17.22, 15.69, 12.9 | 10.429 | 186011648 | 166379 |
| br-s1-BR | 5.86, 4.54, 5.21, 11.64, 11.95, 9.92, 9.64, 17.35, 15.97, 13.83 | 10.591 | 199254016 | 188165 |

Same-version runs differ more than the versions do (means 10.427-12.478 develop, 10.487-11.786 branch), so no time difference is shown.
