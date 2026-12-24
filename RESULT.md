Cloud run engine-natbook-late-23dec: DONE

A = f2e2ef7a4, B = a617f9572, each plus the same uncommitted probe. Release; runs one at a time, each mode in order A,B,B,A (A1,B1,B2,A2). No runs dropped.
Setup worked: apt exit 0, `npm ci` exit 0, rustc 1.95.0, 4 cores. `cargo test --release -p season-harness --test probe_806 --no-run`: A 0, B 0 (separate target dirs). Test binaries run directly; all 8 exit 0; seconds: every_match A1 1890, B1 1844, B2 1814, A2 1905; followed A1 1252, B1 1232, B2 1317, A2 1288.

**Same game: yes.** In each mode all four runs have equal matches applied, completed fixtures, fixture hash, players, career entries, retired, days and timer call counts, every season.

**Calendar** = outermost of `settle_friendlies`, `settle_marking`, `draw_friendlies`. It excludes national match playing (`due_match_play`, about 0.1 s a season). With two runs, median = mean.

**Nesting:** `process_national_team_fixtures_due` > `settle_tournaments`, `settle_friendlies`, match play. `settle_tournaments` > `tournament_plan` > `immutable_bookings`, `blocked`. `settle_friendlies` > `tournament_bookings` > `immutable_bookings`; and `blocked`. `immutable_bookings` > `book_immutable_club_appearances`. The turn also calls the settles outside `process_due`. The `settle_tournaments` timer sits on `settle_marking`, so rollover and drawn-round calls count.

## Answer

Calendar seconds, median of two runs, A → B (saved):

|mode|season 4|season 8|season 12|sum 1-12|
|-|-|-|-|-|
|every_match|44.193 → 27.918 (16.275)|53.445 → 32.350 (21.095)|53.749 → 30.139 (23.611)|300.871 → 191.722 (109.149)|
|followed|33.961 → 20.862 (13.100)|38.910 → 24.760 (14.150)|43.690 → 27.819 (15.871)|236.529 → 166.524 (70.005)|

Timer names: `process_due` = `process_national_team_fixtures_due`; `club_appearances` = `book_immutable_club_appearances`; `blocked` = `Bookings::blocked`.

## Game counts per season (identical in A1, A2, B1, B2)

|season|every_match: matches applied, players, career entries, retired|followed: matches applied, players, career entries, retired|fixtures completed (both modes; every_match / followed)|
|-|-|-|-|
|1|9399, 14375, 7721, 900|462, 14359, 643, 914|10385 / 10385|
|2|9239, 14279, 15009, 1752|422, 14253, 1214, 1764|9332 / 9332|
|3|9998, 14624, 21981, 2459|462, 14566, 1769, 2455|10400 / 10400|
|4|10000, 14724, 29013, 3116|462, 14650, 2308, 3103|10544 / 10544|
|5|9999, 14775, 35719, 3770|882, 14691, 2966, 3762|11366 / 11358|
|6|9239, 14778, 41844, 4452|802, 14680, 3517, 4443|9847 / 9847|
|7|9998, 15139, 47505, 5127|882, 15045, 4073, 5120|10919 / 10919|
|8|10000, 15286, 52947, 5849|882, 15180, 4648, 5847|11064 / 11064|
|9|9999, 15226, 58116, 6571|882, 15121, 5181, 6558|11902 / 11894|
|10|9239, 15140, 62831, 7272|802, 15046, 5525, 7256|10367 / 10367|
|11|9998, 15595, 66885, 7999|882, 15530, 5898, 7972|11443 / 11443|
|12|10000, 15645, 71012, 8778|882, 15580, 6323, 8749|11589 / 11589|

## every_match

### Calendar seconds (share of wall)

|season|days|A1|A2|B1|B2|
|-|-|-|-|-|-|
|1|291|12.854 (19.7%)|13.246 (19.8%)|8.460 (13.6%)|7.793 (13.6%)|
|2|365|2.158 (2.6%)|2.064 (2.6%)|1.904 (2.2%)|1.812 (2.2%)|
|3|365|20.732 (15.2%)|19.178 (14.4%)|12.644 (9.5%)|14.265 (9.4%)|
|4|366|44.099 (30.2%)|44.288 (30.0%)|25.157 (18.4%)|30.680 (18.7%)|
|5|365|27.231 (17.4%)|28.261 (17.2%)|18.976 (11.5%)|18.369 (11.5%)|
|6|365|2.628 (2.3%)|2.772 (2.3%)|2.473 (2.0%)|2.485 (2.1%)|
|7|365|22.378 (11.9%)|25.330 (12.3%)|16.604 (8.3%)|15.054 (8.2%)|
|8|366|49.657 (27.4%)|57.234 (27.4%)|33.770 (17.4%)|30.931 (17.3%)|
|9|365|30.034 (16.1%)|31.307 (16.1%)|20.332 (11.1%)|20.463 (11.0%)|
|10|365|3.460 (1.7%)|3.541 (1.9%)|2.946 (1.6%)|3.000 (1.7%)|
|11|365|27.373 (14.3%)|24.416 (14.2%)|18.564 (10.6%)|16.486 (10.5%)|
|12|366|55.012 (23.7%)|52.486 (23.6%)|31.052 (15.4%)|29.225 (15.2%)|

### Saving

Gap = min(A) − max(B); negative means within the spread of the repeats. Ratio = calendar ÷ that run's non-calendar time.

|seasons|median A s|median B s|saved s|calendar gap|wall share A → B|saved, % of A-mean wall|ratio A1, A2|ratio B1, B2|ratio saved|ratio gap|wall saved s|wall gap|
|-|-|-|-|-|-|-|-|-|-|-|-|-|
|4|44.193|27.918|16.275|13.419|30.09% → 18.53%|11.08%|0.4321, 0.4287|0.2248, 0.2302|0.2029|0.1986|-3.645|-17.827|
|8|53.445|32.350|21.095|15.887|27.40% → 17.36%|10.82%|0.3766, 0.3782|0.2109, 0.2092|0.1674|0.1657|8.703|-12.358|
|12|53.749|30.139|23.611|21.435|23.67% → 15.29%|10.40%|0.3113, 0.3089|0.1821, 0.1791|0.1295|0.1269|30.041|20.776|
|mean 10-12|27.715|16.879|10.836|9.294|13.77% → 9.29%|5.38%|0.1578, 0.1614|0.1036, 0.1013|0.0572|0.0542|19.851|6.289|
|sum 1-12|300.871|191.722|109.149|104.736|15.87% → 10.50%|5.76%|0.1871, 0.1903|0.1170, 0.1175|0.0714|0.0696|68.755|47.127|

### ms per average day

|season|measure|A1|A2|B1|B2|
|-|-|-|-|-|-|
|10|calendar|9.48|9.70|8.07|8.22|
|10|wall|564.73|504.95|503.79|491.58|
|12|calendar|150.31|143.41|84.84|79.85|
|12|wall|633.19|607.62|550.85|525.79|

### Wall and user CPU seconds (A1 / A2 / B1 / B2)

|season|wall|user CPU|
|-|-|-|
|1|65.380 / 66.813 / 62.342 / 57.357|65.25 / 66.68 / 62.16 / 57.24|
|2|84.244 / 80.735 / 85.894 / 82.813|84.01 / 80.65 / 85.69 / 82.58|
|3|136.812 / 133.450 / 133.565 / 152.506|136.56 / 133.33 / 133.38 / 152.17|
|4|146.150 / 147.588 / 137.052 / 163.977|146.02 / 147.45 / 136.81 / 163.65|
|5|156.656 / 164.038 / 164.898 / 159.841|156.56 / 163.92 / 164.54 / 159.32|
|6|113.806 / 122.043 / 121.364 / 117.649|113.73 / 121.65 / 121.09 / 117.33|
|7|187.509 / 206.606 / 199.768 / 184.237|187.35 / 206.19 / 199.27 / 183.89|
|8|181.504 / 208.548 / 193.862 / 178.785|181.31 / 208.07 / 193.42 / 178.41|
|9|186.261 / 193.893 / 182.360 / 185.363|186.09 / 193.47 / 182.06 / 184.86|
|10|206.126 / 184.307 / 183.885 / 179.425|205.43 / 184.13 / 183.62 / 179.08|
|11|191.887 / 172.021 / 174.353 / 157.653|191.24 / 171.84 / 174.05 / 157.48|
|12|231.747 / 222.388 / 201.612 / 192.440|231.40 / 222.28 / 201.25 / 192.24|

### Timers, seconds (A1 / A2 / B1 / B2), calls

|season|process_due|settle_friendlies|settle_tournaments|tournament_plan|
|-|-|-|-|-|
|1|4.062 / 4.168 / 2.671 / 2.442 (291)|0.001 / 0.001 / 0.002 / 0.002 (900)|12.853 / 13.245 / 8.458 / 7.791 (900)|12.852 / 13.244 / 8.457 / 7.790 (900)|
|2|0.637 / 0.618 / 0.582 / 0.548 (365)|0.035 / 0.024 / 0.013 / 0.014 (1130)|2.066 / 2.002 / 1.881 / 1.785 (1130)|2.065 / 2.002 / 1.880 / 1.785 (1130)|
|3|7.347 / 6.799 / 4.592 / 5.283 (365)|20.290 / 18.745 / 12.458 / 14.058 (1097)|0.442 / 0.433 / 0.187 / 0.207 (1097)|0.440 / 0.430 / 0.185 / 0.205 (1097)|
|4|14.385 / 14.453 / 8.279 / 10.166 (366)|4.376 / 4.339 / 2.448 / 3.055 (1119)|39.722 / 39.949 / 22.709 / 27.625 (1119)|39.720 / 39.947 / 22.707 / 27.622 (1119)|
|5|8.873 / 9.250 / 6.172 / 5.973 (365)|0.008 / 0.009 / 0.010 / 0.010 (1118)|27.223 / 28.253 / 18.966 / 18.359 (1118)|27.222 / 28.251 / 18.965 / 18.357 (1118)|
|6|0.776 / 0.818 / 0.751 / 0.743 (365)|0.029 / 0.030 / 0.019 / 0.020 (1130)|2.530 / 2.667 / 2.435 / 2.434 (1130)|2.530 / 2.666 / 2.434 / 2.433 (1130)|
|7|7.928 / 8.935 / 5.968 / 5.422 (365)|21.890 / 24.787 / 16.354 / 14.859 (1097)|0.488 / 0.543 / 0.251 / 0.195 (1097)|0.486 / 0.540 / 0.249 / 0.193 (1097)|
|8|16.201 / 18.871 / 11.197 / 10.274 (366)|5.312 / 5.987 / 3.464 / 3.058 (1119)|44.345 / 51.246 / 30.306 / 27.873 (1119)|44.342 / 51.244 / 30.304 / 27.871 (1119)|
|9|9.790 / 10.239 / 6.633 / 6.632 (365)|0.014 / 0.014 / 0.015 / 0.015 (1118)|30.020 / 31.293 / 20.317 / 20.448 (1118)|30.019 / 31.291 / 20.316 / 20.446 (1118)|
|10|1.024 / 1.037 / 0.887 / 0.899 (365)|0.035 / 0.036 / 0.022 / 0.022 (1130)|3.317 / 3.396 / 2.878 / 2.935 (1130)|3.316 / 3.395 / 2.877 / 2.934 (1130)|
|11|9.683 / 8.612 / 6.654 / 5.912 (365)|26.862 / 23.900 / 18.354 / 16.291 (1097)|0.511 / 0.517 / 0.210 / 0.195 (1097)|0.509 / 0.514 / 0.208 / 0.194 (1097)|
|12|17.910 / 17.153 / 10.245 / 9.631 (366)|5.603 / 5.519 / 3.400 / 2.938 (1119)|49.410 / 46.967 / 27.652 / 26.287 (1119)|49.406 / 46.964 / 27.650 / 26.285 (1119)|

### Timers, seconds (A1 / A2 / B1 / B2), calls

|season|tournament_bookings|immutable_bookings|club_appearances|blocked|
|-|-|-|-|-|
|1|0.000 / 0.000 / 0.000 / 0.000 (0)|5.637 / 5.782 / 5.682 / 5.240 (900)|5.510 / 5.653 / 5.522 / 5.094 (900)|3.504 / 3.632 / 1.011 / 0.922 (269093)|
|2|0.007 / 0.005 / 0.006 / 0.005 (1)|1.513 / 1.463 / 1.541 / 1.466 (287)|1.475 / 1.428 / 1.487 / 1.414 (287)|0.257 / 0.226 / 0.057 / 0.058 (15630)|
|3|7.670 / 7.373 / 8.125 / 8.970 (1097)|7.651 / 7.354 / 8.125 / 8.967 (1099)|7.515 / 7.215 / 7.898 / 8.708 (1099)|6.941 / 6.127 / 2.084 / 2.461 (386841)|
|4|3.393 / 3.349 / 2.116 / 2.603 (161)|9.730 / 9.822 / 10.957 / 12.258 (1280)|9.381 / 9.474 / 10.461 / 11.706 (1280)|17.175 / 17.309 / 7.071 / 9.427 (963173)|
|5|0.000 / 0.000 / 0.000 / 0.000 (0)|10.143 / 10.510 / 11.116 / 10.677 (1118)|8.888 / 9.194 / 10.033 / 9.587 (1118)|8.888 / 9.394 / 4.012 / 3.913 (459840)|
|6|0.007 / 0.007 / 0.008 / 0.009 (1)|1.971 / 2.079 / 2.075 / 2.080 (287)|1.870 / 1.972 / 1.950 / 1.956 (287)|0.254 / 0.266 / 0.068 / 0.078 (15659)|
|7|9.552 / 10.560 / 10.817 / 9.913 (1097)|9.532 / 10.540 / 10.807 / 9.914 (1099)|9.155 / 10.137 / 10.306 / 9.450 (1099)|6.792 / 8.060 / 2.924 / 2.598 (390612)|
|8|4.158 / 4.662 / 2.985 / 2.634 (161)|12.141 / 13.638 / 14.239 / 13.334 (1280)|11.448 / 12.862 / 13.316 / 12.470 (1280)|18.993 / 22.738 / 10.376 / 9.339 (981226)|
|9|0.000 / 0.000 / 0.000 / 0.000 (0)|12.126 / 12.523 / 12.456 / 12.583 (1118)|10.467 / 10.758 / 11.013 / 11.147 (1118)|9.390 / 10.042 / 4.136 / 4.095 (463328)|
|10|0.008 / 0.009 / 0.008 / 0.009 (1)|2.654 / 2.722 / 2.508 / 2.557 (287)|2.466 / 2.525 / 2.303 / 2.348 (287)|0.325 / 0.335 / 0.095 / 0.096 (15640)|
|11|12.132 / 11.098 / 12.107 / 11.011 (1097)|12.115 / 11.077 / 12.109 / 11.013 (1099)|11.415 / 10.441 / 11.314 / 10.294 (1099)|8.392 / 7.156 / 3.413 / 2.875 (394351)|
|12|4.413 / 4.338 / 2.945 / 2.551 (161)|14.407 / 13.857 / 14.001 / 13.392 (1280)|13.308 / 12.789 / 12.827 / 12.261 (1280)|20.932 / 19.678 / 9.135 / 8.550 (981392)|
## followed

### Calendar seconds (share of wall)

|season|days|A1|A2|B1|B2|
|-|-|-|-|-|-|
|1|291|11.900 (28.0%)|11.963 (28.2%)|7.972 (20.5%)|9.746 (20.7%)|
|2|365|1.914 (3.8%)|1.783 (3.5%)|1.657 (3.4%)|1.984 (3.5%)|
|3|365|16.056 (16.4%)|15.717 (16.8%)|9.180 (11.2%)|12.389 (11.5%)|
|4|366|32.945 (35.4%)|34.977 (35.2%)|17.183 (22.8%)|24.540 (23.8%)|
|5|365|20.604 (22.6%)|21.453 (22.7%)|13.810 (16.4%)|19.926 (17.2%)|
|6|365|2.453 (2.5%)|2.587 (2.5%)|2.751 (2.5%)|2.791 (2.6%)|
|7|365|18.714 (17.9%)|18.810 (17.9%)|12.840 (13.1%)|17.258 (13.4%)|
|8|366|38.387 (29.9%)|39.434 (29.5%)|23.413 (19.8%)|26.107 (20.1%)|
|9|365|24.667 (16.3%)|24.649 (16.6%)|19.176 (12.7%)|17.803 (12.5%)|
|10|365|3.117 (2.5%)|2.934 (2.3%)|3.103 (2.4%)|2.814 (2.2%)|
|11|365|19.824 (16.5%)|20.789 (16.3%)|16.929 (12.6%)|14.036 (12.4%)|
|12|366|41.888 (28.3%)|45.492 (27.6%)|30.082 (18.7%)|25.556 (18.8%)|

### Saving

Gap = min(A) − max(B); negative means within the spread of the repeats. Ratio = calendar ÷ that run's non-calendar time.

|seasons|median A s|median B s|saved s|calendar gap|wall share A → B|saved, % of A-mean wall|ratio A1, A2|ratio B1, B2|ratio saved|ratio gap|wall saved s|wall gap|
|-|-|-|-|-|-|-|-|-|-|-|-|-|
|4|33.961|20.862|13.100|8.405|35.30% → 23.28%|13.62%|0.5474, 0.5439|0.2952, 0.3119|0.2421|0.2320|6.904|-10.097|
|8|38.910|24.760|14.150|12.280|29.72% → 19.94%|10.80%|0.4268, 0.4188|0.2472, 0.2510|0.1737|0.1677|6.839|-1.782|
|12|43.690|27.819|15.871|11.806|27.94% → 18.77%|10.14%|0.3942, 0.3814|0.2305, 0.2317|0.1567|0.1497|8.246|-12.418|
|mean 10-12|22.341|15.420|6.921|4.905|16.55% → 11.55%|5.13%|0.1979, 0.1987|0.1336, 0.1275|0.0677|0.0643|1.647|-10.917|
|sum 1-12|236.529|166.524|70.005|57.519|18.64% → 13.08%|5.52%|0.2282, 0.2300|0.1476, 0.1533|0.0787|0.0749|-4.068|-65.111|

### ms per average day

|season|measure|A1|A2|B1|B2|
|-|-|-|-|-|-|
|10|calendar|8.54|8.04|8.50|7.71|
|10|wall|340.04|342.18|357.46|346.04|
|12|calendar|114.45|124.30|82.19|69.83|
|12|wall|404.79|450.20|438.72|371.22|

### Wall and user CPU seconds (A1 / A2 / B1 / B2)

|season|wall|user CPU|
|-|-|-|
|1|42.433 / 42.488 / 38.794 / 47.062|42.32 / 42.36 / 38.62 / 46.79|
|2|50.579 / 50.516 / 48.727 / 57.113|50.48 / 50.46 / 48.54 / 56.88|
|3|98.018 / 93.720 / 81.970 / 107.995|97.88 / 93.65 / 81.89 / 107.81|
|4|93.134 / 99.290 / 75.385 / 103.231|93.09 / 99.21 / 75.33 / 102.66|
|5|91.099 / 94.634 / 84.457 / 115.715|91.01 / 94.56 / 84.31 / 115.34|
|6|99.107 / 101.565 / 108.509 / 108.515|98.75 / 101.45 / 108.24 / 108.12|
|7|104.483 / 105.005 / 97.974 / 128.602|104.26 / 104.95 / 97.90 / 128.16|
|8|128.325 / 133.600 / 118.139 / 130.107|128.13 / 133.45 / 118.00 / 129.97|
|9|151.409 / 148.086 / 150.424 / 142.790|151.08 / 147.92 / 150.06 / 142.63|
|10|124.114 / 124.894 / 130.474 / 126.305|123.90 / 124.82 / 130.29 / 126.21|
|11|120.115 / 127.913 / 134.089 / 112.779|119.86 / 127.73 / 133.70 / 112.63|
|12|148.152 / 164.775 / 160.570 / 135.865|147.83 / 164.36 / 159.73 / 135.64|

### Timers, seconds (A1 / A2 / B1 / B2), calls

|season|process_due|settle_friendlies|settle_tournaments|tournament_plan|
|-|-|-|-|-|
|1|3.884 / 3.868 / 2.508 / 3.119 (291)|0.001 / 0.001 / 0.002 / 0.003 (900)|11.899 / 11.962 / 7.970 / 9.744 (900)|11.898 / 11.961 / 7.969 / 9.742 (900)|
|2|0.574 / 0.530 / 0.499 / 0.601 (365)|0.018 / 0.018 / 0.010 / 0.014 (1128)|1.871 / 1.738 / 1.640 / 1.960 (1128)|1.870 / 1.737 / 1.640 / 1.959 (1128)|
|3|5.773 / 5.668 / 3.424 / 4.625 (365)|15.801 / 15.461 / 9.061 / 12.235 (1097)|0.255 / 0.256 / 0.119 / 0.154 (1097)|0.253 / 0.254 / 0.118 / 0.152 (1097)|
|4|10.949 / 11.625 / 5.693 / 8.267 (366)|2.861 / 3.172 / 1.516 / 2.090 (1119)|30.084 / 31.806 / 15.667 / 22.450 (1119)|30.081 / 31.803 / 15.665 / 22.448 (1119)|
|5|6.770 / 7.044 / 4.464 / 6.554 (365)|0.007 / 0.008 / 0.008 / 0.012 (1118)|20.596 / 21.445 / 13.802 / 19.914 (1118)|20.595 / 21.443 / 13.801 / 19.912 (1118)|
|6|0.717 / 0.770 / 0.825 / 0.835 (365)|0.036 / 0.025 / 0.017 / 0.018 (1130)|2.334 / 2.511 / 2.718 / 2.753 (1130)|2.333 / 2.510 / 2.717 / 2.752 (1130)|
|7|6.735 / 6.728 / 4.693 / 6.396 (365)|18.411 / 18.493 / 12.694 / 17.079 (1097)|0.303 / 0.317 / 0.146 / 0.179 (1097)|0.301 / 0.315 / 0.145 / 0.177 (1097)|
|8|12.764 / 13.104 / 7.828 / 8.767 (366)|3.600 / 3.647 / 2.170 / 2.717 (1119)|34.788 / 35.787 / 21.243 / 23.390 (1119)|34.785 / 35.785 / 21.241 / 23.388 (1119)|
|9|8.135 / 8.113 / 6.254 / 5.805 (365)|0.014 / 0.013 / 0.017 / 0.015 (1118)|24.653 / 24.636 / 19.159 / 17.788 (1118)|24.651 / 24.634 / 19.157 / 17.787 (1118)|
|10|0.930 / 0.862 / 0.934 / 0.846 (365)|0.030 / 0.032 / 0.022 / 0.022 (1130)|3.008 / 2.815 / 3.051 / 2.759 (1130)|3.007 / 2.814 / 3.050 / 2.758 (1130)|
|11|7.089 / 7.449 / 6.241 / 5.128 (365)|19.536 / 20.473 / 16.742 / 13.893 (1097)|0.287 / 0.316 / 0.187 / 0.144 (1097)|0.285 / 0.314 / 0.185 / 0.142 (1097)|
|12|13.868 / 15.125 / 10.139 / 8.563 (366)|3.703 / 4.469 / 2.725 / 2.296 (1119)|38.185 / 41.023 / 27.357 / 23.260 (1119)|38.183 / 41.020 / 27.354 / 23.258 (1119)|

### Timers, seconds (A1 / A2 / B1 / B2), calls

|season|tournament_bookings|immutable_bookings|club_appearances|blocked|
|-|-|-|-|-|
|1|0.000 / 0.000 / 0.000 / 0.000 (0)|5.600 / 5.690 / 5.521 / 6.681 (900)|5.492 / 5.583 / 5.373 / 6.498 (900)|2.985 / 2.949 / 0.903 / 1.165 (269093)|
|2|0.005 / 0.005 / 0.005 / 0.007 (1)|1.454 / 1.360 / 1.431 / 1.692 (282)|1.433 / 1.340 / 1.396 / 1.647 (282)|0.178 / 0.159 / 0.039 / 0.049 (15494)|
|3|7.493 / 7.467 / 6.719 / 8.758 (1097)|7.484 / 7.459 / 6.723 / 8.759 (1099)|7.365 / 7.344 / 6.547 / 8.526 (1099)|4.253 / 4.043 / 0.963 / 1.453 (386825)|
|4|2.351 / 2.625 / 1.365 / 1.830 (161)|8.906 / 9.945 / 8.854 / 11.907 (1280)|8.621 / 9.634 / 8.472 / 11.392 (1280)|11.645 / 12.021 / 3.612 / 5.786 (954229)|
|5|0.000 / 0.000 / 0.000 / 0.000 (0)|9.166 / 9.708 / 9.166 / 12.163 (1118)|8.335 / 8.845 / 8.442 / 11.233 (1118)|5.569 / 5.707 / 1.952 / 3.570 (458054)|
|6|0.008 / 0.006 / 0.007 / 0.008 (1)|1.858 / 2.010 / 2.369 / 2.395 (287)|1.782 / 1.928 / 2.247 / 2.269 (287)|0.237 / 0.216 / 0.071 / 0.077 (15581)|
|7|9.145 / 9.370 / 9.350 / 12.076 (1097)|9.133 / 9.358 / 9.354 / 12.078 (1099)|8.816 / 9.037 / 8.930 / 11.538 (1099)|4.939 / 4.831 / 1.653 / 2.541 (390596)|
|8|2.955 / 3.008 / 1.929 / 2.413 (161)|11.224 / 11.888 / 12.126 / 13.384 (1280)|10.636 / 11.275 / 11.371 / 12.565 (1280)|13.367 / 13.529 / 5.486 / 6.137 (972285)|
|9|0.000 / 0.000 / 0.000 / 0.000 (0)|11.519 / 11.573 / 12.894 / 11.937 (1118)|10.271 / 10.299 / 11.582 / 10.729 (1118)|6.666 / 6.571 / 3.007 / 2.834 (461570)|
|10|0.008 / 0.009 / 0.008 / 0.009 (1)|2.446 / 2.305 / 2.686 / 2.426 (287)|2.294 / 2.162 / 2.486 / 2.244 (287)|0.271 / 0.249 / 0.085 / 0.081 (15606)|
|11|10.081 / 10.861 / 12.311 / 10.105 (1097)|10.069 / 10.848 / 12.317 / 10.110 (1099)|9.545 / 10.291 / 11.552 / 9.477 (1099)|5.071 / 5.140 / 2.327 / 1.990 (394351)|
|12|3.055 / 3.699 / 2.430 / 2.039 (161)|12.321 / 14.187 / 15.256 / 13.155 (1280)|11.483 / 13.194 / 14.033 / 12.103 (1280)|15.057 / 15.877 / 7.684 / 6.373 (981392)|

## What is left in B, season 12 (B1 / B2 seconds)

**every_match** (calendar 31.052 / 29.225; A1 / A2 shown for comparison)

|part|B1|B2|A1|A2|calls|
|-|-|-|-|-|-|
|settle_tournaments|27.652|26.287|49.410|46.967|1119|
|settle_friendlies|3.400|2.938|5.603|5.519|1119|
|tournament_plan|27.650|26.285|49.406|46.964|1119|
|plan_round_index|0.267|0.266|0.885|0.835|1119|
|plan_collect_sort|0.820|0.765|0.838|0.806|1119|
|plan_settled_history|0.036|0.036|0.050|0.049|1119|
|plan_loop_not_before|0.561|0.548|0.629|0.613|964487|
|plan_loop_blocked|9.086|8.523|20.666|19.284|964487|
|plan_loop_full_days|0.137|0.130|0.147|0.143|964487|
|plan_loop_date_search|0.079|0.074|0.085|0.080|964487|
|plan_loop_book_rest|3.661|3.437|12.414|12.052|964487|
|tournament_bookings|2.945|2.551|4.413|4.338|161|
|immutable_bookings|14.001|13.392|14.407|13.857|1280|
|imm_new|0.139|0.130|0.000|0.000|1280|
|imm_history_fixtures|1.034|1.000|1.097|1.066|1280|
|club_appearances|12.827|12.261|13.308|12.789|1280|
|club_player_scan|10.451|9.896|10.955|10.577|1280|
|club_fixture_loop|2.210|2.208|2.177|2.042|1280|
|blocked|9.135|8.550|20.932|19.678|981392|

**followed** (calendar 30.082 / 25.556; A1 / A2 shown for comparison)

|part|B1|B2|A1|A2|calls|
|-|-|-|-|-|-|
|settle_tournaments|27.357|23.260|38.185|41.023|1119|
|settle_friendlies|2.725|2.296|3.703|4.469|1119|
|tournament_plan|27.354|23.258|38.183|41.020|1119|
|plan_round_index|0.187|0.161|0.360|0.416|1119|
|plan_collect_sort|0.905|0.780|0.819|0.846|1119|
|plan_settled_history|0.043|0.035|0.045|0.049|1119|
|plan_loop_not_before|0.621|0.553|0.599|0.632|964487|
|plan_loop_blocked|7.733|6.374|14.880|15.589|964487|
|plan_loop_full_days|0.150|0.131|0.148|0.147|964487|
|plan_loop_date_search|0.085|0.074|0.084|0.085|964487|
|plan_loop_book_rest|3.454|2.919|9.729|10.108|964487|
|tournament_bookings|2.430|2.039|3.055|3.699|161|
|immutable_bookings|15.256|13.155|12.321|14.187|1280|
|imm_new|0.144|0.121|0.000|0.000|1280|
|imm_history_fixtures|1.077|0.931|0.837|0.991|1280|
|club_appearances|14.033|12.103|11.483|13.194|1280|
|club_player_scan|11.254|9.757|9.465|10.898|1280|
|club_fixture_loop|2.626|2.222|1.899|2.150|1280|
|blocked|7.684|6.373|15.057|15.877|981392|

- **Largest remaining loop: the player scan in `book_immutable_club_appearances`** (`club_player_scan`: collect called-up ids, scan `game.players` and their `movement_history`). It runs in every `immutable_bookings` build, 1280 a season (1119 from `tournament_plan`, 161 from `tournament_bookings`). Season 12, B: every_match 10.451 / 9.896 s of calendar 31.052 / 29.225; followed 11.254 / 9.757 s of 30.082 / 25.556. A is about the same.
- Next is the `tournament_plan` per-fixture loop: `blocked` (B every_match 9.086 / 8.523, followed 7.733 / 6.374 s), then `book` (every_match 3.661 / 3.437, followed 3.454 / 2.919 s). Nearly all of B's saving comes from these two.
- `plan_round_index` is also lower in B (every_match 0.267 / 0.266 vs 0.885 / 0.835 s) though its code is unchanged; cause not investigated.
- Sub-timers add overhead over about 964k fixtures a season, equally in A and B; `plan_loop_full_days` (about 0.15 s, timer included) indicates its size per lap.
- `draw_friendlies` (seasons 2, 6, 10 only; in the calendar total) over 12 seasons: every_match A 0.235 / 0.221, B 0.075 / 0.087 s; followed A 0.188 / 0.166, B 0.053 / 0.063 s.

## Reading it

- **Within the spread (judged on seconds and on the ratio):** followed seasons 2, 6 and 10: no saving. In followed season 6 B's seconds were higher (A 2.453 / 2.587, B 2.751 / 2.791), but the ratios overlap and B's non-calendar time was higher too.
- every_match seasons 2, 6, 10 do separate, but only by 0.253, 0.222 and 0.528 s; with followed showing none, treat them as no meaningful saving.
- Seasons 1, 3-5, 7-9, 11, 12 save clearly in both modes.
- **Wall:** it cannot show the saving in any season of followed, nor in its summary rows. In every_match it agrees in sign for season 12, mean 10-12 and the sum, but cannot size it (season 12 wall 30.041 vs calendar 23.611; sum 68.755 vs 109.149). Non-overlapping wall elsewhere is not evidence: season 10 wall differs by 13.561 s with 0.528 s of calendar saved.
- Untouched code also varied: every_match play+apply over 12 seasons was A1 200.821, A2 202.815, B1 212.247, B2 211.124 s. B's non-calendar time was higher (A 1590.464, 1598.305; B 1648.073, 1621.483), so wall understates the saving there. Two runs cannot say whether that is drift or something real.

## Timer diff (tree A; B gets the same edits)

Not shown: the uncommitted test `tests/probe_806.rs` (seed 1 shipped world; `every_match` and `followed`, 12 seasons; per season wall, user CPU from `/proc/self/stat`, counts, a hash of all fixtures whose own time is subtracted, and the timers). From the probe commits only the play/apply timers and the counts were kept; no save writes, clone, JSON, stats collection or new dependencies.

```diff
diff --git a/src-tauri/crates/ofm_core/src/national_team.rs b/src-tauri/crates/ofm_core/src/national_team.rs
index ff516f4f1..46c878009 100644
--- a/src-tauri/crates/ofm_core/src/national_team.rs
+++ b/src-tauri/crates/ofm_core/src/national_team.rs
@@ -182,2 +182,3 @@ pub fn schedule_national_team_friendlies(
 pub fn process_national_team_fixtures_due(game: &mut Game, today: &str) -> usize {
+    let _probe = crate::turn::probe::timer(crate::turn::probe::Slot::process_due);
     if let Ok(day) = chrono::NaiveDate::parse_from_str(today, "%Y-%m-%d") {
@@ -200,2 +201,3 @@ pub fn process_national_team_fixtures_due(game: &mut Game, today: &str) -> usize
 
+    let _probe_play = crate::turn::probe::timer(crate::turn::probe::Slot::due_match_play);
     let mut simulated = 0;
diff --git a/src-tauri/crates/ofm_core/src/national_team/calendar.rs b/src-tauri/crates/ofm_core/src/national_team/calendar.rs
index ab7099907..74046abbb 100644
--- a/src-tauri/crates/ofm_core/src/national_team/calendar.rs
+++ b/src-tauri/crates/ofm_core/src/national_team/calendar.rs
@@ -90,2 +90,3 @@ impl<'a> Bookings<'a> {
     fn blocked(&self, home: &str, away: &str) -> BTreeSet<NaiveDate> {
+        let _probe = crate::turn::probe::timer(crate::turn::probe::Slot::blocked);
         self.participants(home)
@@ -117,2 +118,3 @@ pub(super) fn draw_friendlies(
 ) -> Vec<(usize, Fixture)> {
+    let _probe = crate::turn::probe::entry(crate::turn::probe::Slot::draw_friendlies);
     let mut bookings = Bookings::new(teams);
@@ -177,2 +179,3 @@ pub(super) fn draw_friendlies(
 fn tournament_bookings(game: &Game, first_day: NaiveDate) -> Bookings<'_> {
+    let _probe = crate::turn::probe::timer(crate::turn::probe::Slot::tournament_bookings);
     let horizon = first_day
@@ -211,2 +214,3 @@ fn tournament_bookings(game: &Game, first_day: NaiveDate) -> Bookings<'_> {
 fn immutable_bookings(game: &Game, first_day: NaiveDate) -> Bookings<'_> {
+    let _probe = crate::turn::probe::timer(crate::turn::probe::Slot::immutable_bookings);
     let horizon = first_day
@@ -214,3 +218,5 @@ fn immutable_bookings(game: &Game, first_day: NaiveDate) -> Bookings<'_> {
         .unwrap_or(first_day);
+    let mut lap = crate::turn::probe::Lap::start();
     let mut bookings = Bookings::new(&game.national_teams);
+    lap.lap(crate::turn::probe::Slot::imm_new);
     for fixture in game
@@ -229,2 +235,3 @@ fn immutable_bookings(game: &Game, first_day: NaiveDate) -> Bookings<'_> {
     }
+    lap.lap(crate::turn::probe::Slot::imm_history_fixtures);
     book_immutable_club_appearances(game, first_day, &mut bookings);
@@ -237,2 +244,4 @@ fn immutable_bookings(game: &Game, first_day: NaiveDate) -> Bookings<'_> {
 fn book_immutable_club_appearances(game: &Game, first_day: NaiveDate, bookings: &mut Bookings<'_>) {
+    let _probe = crate::turn::probe::timer(crate::turn::probe::Slot::club_appearances);
+    let mut lap = crate::turn::probe::Lap::start();
     let horizon = first_day
@@ -281,2 +290,3 @@ fn book_immutable_club_appearances(game: &Game, first_day: NaiveDate, bookings:
     }
+    lap.lap(crate::turn::probe::Slot::club_player_scan);
     for fixture in game
@@ -300,2 +310,3 @@ fn book_immutable_club_appearances(game: &Game, first_day: NaiveDate, bookings:
     }
+    lap.lap(crate::turn::probe::Slot::club_fixture_loop);
 }
@@ -305,2 +316,3 @@ fn book_immutable_club_appearances(game: &Game, first_day: NaiveDate, bookings:
 pub(crate) fn settle_friendlies(game: &mut Game, first_day: NaiveDate) -> usize {
+    let _probe = crate::turn::probe::entry(crate::turn::probe::Slot::settle_friendlies);
     let moves = friendly_moves(game, first_day);
diff --git a/src-tauri/crates/ofm_core/src/national_team/calendar/tournaments.rs b/src-tauri/crates/ofm_core/src/national_team/calendar/tournaments.rs
index 08f4141c9..62f5a3bef 100644
--- a/src-tauri/crates/ofm_core/src/national_team/calendar/tournaments.rs
+++ b/src-tauri/crates/ofm_core/src/national_team/calendar/tournaments.rs
@@ -66,2 +66,3 @@ fn settle_marking(
 ) -> usize {
+    let _probe = crate::turn::probe::entry(crate::turn::probe::Slot::settle_tournaments);
     let plan = tournament_plan(game, first_day);
@@ -73,3 +74,6 @@ fn settle_marking(
 fn tournament_plan(game: &Game, first_day: NaiveDate) -> calendar_reconcile::Plan {
+    let _probe = crate::turn::probe::timer(crate::turn::probe::Slot::tournament_plan);
+    let mut lap = crate::turn::probe::Lap::start();
     let rounds = calendar_reconcile::round_index(&game.competitions);
+    lap.lap(crate::turn::probe::Slot::plan_round_index);
     let mut fixtures: Vec<_> = game
@@ -99,3 +103,5 @@ fn tournament_plan(game: &Game, first_day: NaiveDate) -> calendar_reconcile::Pla
     });
+    lap.lap(crate::turn::probe::Slot::plan_collect_sort);
     let mut bookings = immutable_bookings(game, first_day);
+    lap = crate::turn::probe::Lap::start();
     let mut settled = settled_history(game);
@@ -106,3 +112,5 @@ fn tournament_plan(game: &Game, first_day: NaiveDate) -> calendar_reconcile::Pla
     let mut plan = calendar_reconcile::Plan::default();
+    lap.lap(crate::turn::probe::Slot::plan_settled_history);
     for (competition, fixture) in fixtures {
+        lap = crate::turn::probe::Lap::start();
         let Ok(from) = NaiveDate::parse_from_str(&fixture.date, "%Y-%m-%d") else {
@@ -114,4 +122,7 @@ fn tournament_plan(game: &Game, first_day: NaiveDate) -> calendar_reconcile::Pla
             });
+        lap.lap(crate::turn::probe::Slot::plan_loop_not_before);
         let blocked = bookings.blocked(&fixture.home_team_id, &fixture.away_team_id);
+        lap.lap(crate::turn::probe::Slot::plan_loop_blocked);
         let full_days = full_calendar_days(competition, &fixture.id, &per_day);
+        lap.lap(crate::turn::probe::Slot::plan_loop_full_days);
         let Some(to) = knockout_dates::knockout_round_date(earliest, None, 0, &full_days, &blocked)
@@ -125,2 +136,3 @@ fn tournament_plan(game: &Game, first_day: NaiveDate) -> calendar_reconcile::Pla
         };
+        lap.lap(crate::turn::probe::Slot::plan_loop_date_search);
         bookings.book(&fixture.home_team_id, &fixture.away_team_id, to);
@@ -139,2 +151,3 @@ fn tournament_plan(game: &Game, first_day: NaiveDate) -> calendar_reconcile::Pla
         }
+        lap.lap(crate::turn::probe::Slot::plan_loop_book_rest);
     }
diff --git a/src-tauri/crates/ofm_core/src/turn/mod.rs b/src-tauri/crates/ofm_core/src/turn/mod.rs
index b5c8c422f..fcb32f586 100644
--- a/src-tauri/crates/ofm_core/src/turn/mod.rs
+++ b/src-tauri/crates/ofm_core/src/turn/mod.rs
@@ -795,4 +795,10 @@ fn simulate_single_match_with_capture<F>(
     // predicate inside `play_unwatched_fixture`.
-    match live_match_manager::play_unwatched_fixture_with(game, idx, lookups.as_deref_mut()) {
-        Ok(played) => post_match::apply_match_report_in(
+    let probe_started = std::time::Instant::now();
+    let probe_played =
+        live_match_manager::play_unwatched_fixture_with(game, idx, lookups.as_deref_mut());
+    probe::add(&probe::PLAY_NANOS, probe_started);
+    match probe_played {
+        Ok(played) => {
+            let probe_started = std::time::Instant::now();
+            post_match::apply_match_report_in(
             game,
@@ -804,3 +810,5 @@ fn simulate_single_match_with_capture<F>(
             on_capture,
-        ),
+            );
+            probe::add(&probe::APPLY_NANOS, probe_started);
+        }
         // A side nobody could field, after the kick-off gate found no academy
@@ -847 +855,87 @@ fn simulate_single_match_with_capture<F>(
 }
+
+/// Throwaway measurement counters.
+pub mod probe {
+    use std::cell::Cell;
+    use std::sync::atomic::{AtomicU64, Ordering};
+    use std::time::Instant;
+    pub static PLAY_NANOS: AtomicU64 = AtomicU64::new(0);
+    pub static APPLY_NANOS: AtomicU64 = AtomicU64::new(0);
+    pub fn add(counter: &AtomicU64, since: Instant) {
+        counter.fetch_add(since.elapsed().as_nanos() as u64, Ordering::Relaxed);
+    }
+    pub fn take(counter: &AtomicU64) -> f64 {
+        counter.swap(0, Ordering::Relaxed) as f64 / 1e9
+    }
+
+    macro_rules! slots {
+        ($($name:ident)*) => {
+            #[derive(Clone, Copy)]
+            #[allow(non_camel_case_types)]
+            pub enum Slot { $($name),* }
+            pub const NAMES: &[&str] = &[$(stringify!($name)),*];
+        };
+    }
+    slots!(calendar process_due due_match_play settle_friendlies settle_tournaments draw_friendlies
+        tournament_plan tournament_bookings immutable_bookings club_appearances blocked
+        plan_round_index plan_collect_sort plan_settled_history plan_loop_not_before plan_loop_blocked
+        plan_loop_full_days plan_loop_date_search plan_loop_book_rest
+        imm_new imm_history_fixtures club_player_scan club_fixture_loop);
+
+    const ZERO: AtomicU64 = AtomicU64::new(0);
+    static NANOS: [AtomicU64; NAMES.len()] = [ZERO; NAMES.len()];
+    static CALLS: [AtomicU64; NAMES.len()] = [ZERO; NAMES.len()];
+    thread_local!(static DEPTH: Cell<u32> = const { Cell::new(0) });
+
+    fn record(slot: Slot, nanos: u64) {
+        NANOS[slot as usize].fetch_add(nanos, Ordering::Relaxed);
+        CALLS[slot as usize].fetch_add(1, Ordering::Relaxed);
+    }
+    pub fn read(slot: usize) -> (f64, u64) {
+        (NANOS[slot].swap(0, Ordering::Relaxed) as f64 / 1e9, CALLS[slot].swap(0, Ordering::Relaxed))
+    }
+
+    /// Inclusive timer for one slot.
+    pub struct Timer(Slot, Instant);
+    impl Drop for Timer {
+        fn drop(&mut self) {
+            record(self.0, self.1.elapsed().as_nanos() as u64);
+        }
+    }
+    pub fn timer(slot: Slot) -> Timer {
+        Timer(slot, Instant::now())
+    }
+
+    /// A settlement entry point: the outermost one also adds to `calendar`.
+    pub struct Entry(Slot, Instant);
+    impl Drop for Entry {
+        fn drop(&mut self) {
+            let nanos = self.1.elapsed().as_nanos() as u64;
+            record(self.0, nanos);
+            let left = DEPTH.with(|d| {
+                d.set(d.get() - 1);
+                d.get()
+            });
+            if left == 0 {
+                record(Slot::calendar, nanos);
+            }
+        }
+    }
+    pub fn entry(slot: Slot) -> Entry {
+        DEPTH.with(|d| d.set(d.get() + 1));
+        Entry(slot, Instant::now())
+    }
+
+    /// Consecutive sections of one function.
+    pub struct Lap(Instant);
+    impl Lap {
+        pub fn start() -> Self {
+            Lap(Instant::now())
+        }
+        pub fn lap(&mut self, slot: Slot) {
+            let now = Instant::now();
+            record(slot, (now - self.0).as_nanos() as u64);
+            self.0 = now;
+        }
+    }
+}
```
