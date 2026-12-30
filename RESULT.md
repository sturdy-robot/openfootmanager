Cloud run histcost-measure-r1-30dec: DONE

Machine: nproc 4; Intel(R) Xeon(R) Processor @ 2.10GHz; memory 15Gi total (15Gi available at start), no swap.

Before = origin/wip/806-cost-before (9ed6556c1), after = origin/wip/806-cost-after (78aa1fdd5).

This supersedes the first push: it adds the split timing of query (b), a 2035 variant, the SQL with full plans, and captured exit codes for steps 3 and 4. No earlier number is changed.

## Setup: worked

- apt-get update and install (the four packages, plus sqlite3 3.45.1): exit 0. Rust 1.95.0 auto-installed; node v22.24.0.
- No source edits; both compiled as they are. `Cargo.lock` gained the `season-harness` line on each. Each worktree got an untracked placeholder `dist/index.html` for Tauri's `frontendDist`; the frontend was not built and `npm ci` was not needed (no npm command ran).

## Step 1: `cargo test --release --lib --no-run` (own target directory each, one after the other)

- before: exit 0, 10m 32s
- after: exit 0, 11m 53s

## Step 2: test binaries, one at a time, SEASONS=3, run from that branch's `src-tauri/`

| run | exit | wall s | test result |
|---|---|---|---|
| before SEED=1 | 0 | 283 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1097 filtered out; finished in 282.75s |
| after SEED=1 | 0 | 248 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1100 filtered out; finished in 247.78s |
| before SEED=7 | 0 | 266 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1097 filtered out; finished in 266.40s |
| after SEED=7 | 0 | 224 | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1100 filtered out; finished in 223.36s |

## Step 3: JSON.parse (fresh node process per file, `--expose-gc`)

| file | bytes | parse ms (3) | median ms | heap growth bytes |
|---|---|---|---|---|
| before-1-s1-late | 54446051 | 190.887862, 184.048492, 223.259756 | 190.887862 | 69102840 |
| before-1-s2-late | 56126182 | 178.485068, 172.403351, 259.973775 | 178.485068 | 71007896 |
| before-1-s3-late | 60080559 | 210.374874, 240.597509, 377.959065 | 240.597509 | 75984456 |
| before-7-s1-late | 54292604 | 208.526242, 194.181544, 212.857917 | 208.526242 | 68921824 |
| before-7-s2-late | 55891868 | 220.281642, 234.36218, 276.23483 | 234.36218 | 70672120 |
| before-7-s3-late | 60022845 | 210.467429, 197.591408, 334.372409 | 210.467429 | 75882536 |
| after-1-s1-late | 33886555 | 123.718471, 112.417605, 115.846703 | 115.846703 | 41627648 |
| after-1-s2-late | 36838123 | 128.04232, 114.680301, 167.119267 | 128.04232 | 45453648 |
| after-1-s3-late | 40259279 | 141.021727, 130.042004, 182.57161 | 141.021727 | 49876856 |
| after-7-s1-late | 33748172 | 116.833959, 114.08896, 105.714073 | 114.08896 | 41463920 |
| after-7-s2-late | 36712232 | 119.283717, 116.239314, 176.967348 | 119.283717 | 45265104 |
| after-7-s3-late | 40212782 | 156.410289, 129.869542, 155.183966 | 155.183966 | 49803288 |

Fixtures in `/tmp/after-1-s3-late.json` (node exit 0):

| list | fixtures | with a result | with a result and non-null report |
|---|---|---|---|
| .game.competitions[].fixtures | 9993 | 9605 | 43 |
| .game.league.fixtures | 420 | 400 | 40 |

## Step 4: SQLite, on a copy of the after seed 1 save (script exit 0)

File: 223571968 bytes (page_size 4096, 54583 pages, 0 free, journal_mode delete).

| table or index | bytes (dbstat) |
|---|---|
| match_stat_ids | 471040 |
| match_stat_matches | 2215936 |
| match_stat_players | 33271808 |
| match_stat_teams | 2203648 |
| sqlite_autoindex_match_stat_ids_1 | 507904 |
| sqlite_autoindex_match_stat_players_1 | 11988992 |
| sqlite_autoindex_match_stat_teams_1 | 876544 |
| idx_match_stat_matches_fixture (extra: outside the two prefixes) | 1429504 |

| season | rows in match_stat_players |
|---|---|
| 2033 | 248684 |
| 2034 | 241026 |
| 2035 | 258883 |
| 2036 | 3064 |

The "latest season" in (b) is therefore 2036, which has only 3064 rows. (a) is player af4963d6-47c1-41f4-9081-634374ff7cab, 128 rows. (b) returns 600 rows; its time includes choosing the 600.

| query | index | real s (3) | median s | plan |
|---|---|---|---|---|
| (a) player's rows with match | as the file is | 0.033, 0.032, 0.033 | 0.033 | SCAN p |
| (b) sums for 600 players | as the file is | 0.131, 0.131, 0.128 | 0.131 | SCAN match_stat_players |
| (a) | with probe | 0.001, 0.001, 0.000 | 0.001 | SEARCH p USING INDEX probe |
| (b) | with probe | 0.682, 0.682, 0.679 | 0.682 | SEARCH match_stat_players USING INDEX probe |

`CREATE INDEX probe`: real 0.326 s (user 0.204379, sys 0.031100); index size 8261632 bytes; file 223571968 -> 231833600 bytes.

Exit codes for steps 3 and 4 were captured on a rerun of the same scripts (12 parse runs, the fixture count and the SQL script: all 0). The step 3 and bundled step 4 figures above are from the first pass.

### (b) split: choosing the 600 and summing, timed separately (fresh copy, exit 0)

"sums" runs against a temp table holding the 600, built untimed. 2036 is the literal "latest season"; 2035 is an extra variant.

| index | season | part | rows | real s (3) | median s |
|---|---|---|---|---|---|
| as the file is | 2036 | selection | 600 | 0.005, 0.003, 0.003 | 0.003 |
| as the file is | 2036 | sums | 600 | 0.136, 0.121, 0.122 | 0.122 |
| as the file is | 2036 | bundled | 600 | 0.127, 0.126, 0.126 | 0.126 |
| as the file is | 2035 | selection | 600 | 0.062, 0.069, 0.067 | 0.067 |
| as the file is | 2035 | sums | 600 | 0.133, 0.128, 0.132 | 0.132 |
| as the file is | 2035 | bundled | 600 | 0.227, 0.223, 0.222 | 0.223 |
| with probe | 2036 | selection | 600 | 0.663, 0.656, 0.65 | 0.656 |
| with probe | 2036 | sums | 600 | 0.037, 0.036, 0.035 | 0.036 |
| with probe | 2036 | bundled | 600 | 0.667, 0.664, 0.655 | 0.664 |
| with probe | 2035 | selection | 600 | 0.7, 0.665, 0.663 | 0.665 |
| with probe | 2035 | sums | 600 | 0.065, 0.063, 0.063 | 0.063 |
| with probe | 2035 | bundled | 600 | 0.748, 0.74, 0.729 | 0.74 |

SQL (selection; `<season>` is 2036 or 2035):

```sql
SELECT p.player FROM match_stat_players p JOIN match_stat_matches m ON m.id=p.match_id WHERE m.season=<season> GROUP BY p.player ORDER BY COUNT(*) DESC, p.player LIMIT 600
```

SQL (sums):

```sql
SELECT player, SUM(minutes_played), SUM(goals), SUM(assists), SUM(shots), SUM(shots_on_target), SUM(passes_completed), SUM(passes_attempted), SUM(tackles_won), SUM(interceptions), SUM(fouls_committed), SUM(yellow_cards), SUM(red_cards) FROM match_stat_players WHERE player IN (SELECT player FROM temp.top600) GROUP BY player;
```

SQL (bundled): `WITH top AS (<selection>)` followed by the sums query with `SELECT player FROM top` in place of `SELECT player FROM temp.top600`. SQL (a):

```sql
SELECT p.*, m.* FROM match_stat_players p JOIN match_stat_matches m ON m.id=p.match_id WHERE p.player=(SELECT id FROM match_stat_ids WHERE text_id='af4963d6-47c1-41f4-9081-634374ff7cab');
```

Full plans:

```
-- as-is 2036 selection
QUERY PLAN
|--SCAN m
|--SEARCH p USING COVERING INDEX sqlite_autoindex_match_stat_players_1 (match_id=?)
|--USE TEMP B-TREE FOR GROUP BY
`--USE TEMP B-TREE FOR ORDER BY

-- as-is 2036 sums
QUERY PLAN
|--SCAN match_stat_players
|--LIST SUBQUERY 1
|  `--SCAN temp.top600
`--USE TEMP B-TREE FOR GROUP BY

-- as-is 2036 bundled
QUERY PLAN
|--SCAN match_stat_players
|--LIST SUBQUERY 2
|  |--MATERIALIZE top
|  |  |--SCAN m
|  |  |--SEARCH p USING COVERING INDEX sqlite_autoindex_match_stat_players_1 (match_id=?)
|  |  |--USE TEMP B-TREE FOR GROUP BY
|  |  `--USE TEMP B-TREE FOR ORDER BY
|  `--SCAN top
`--USE TEMP B-TREE FOR GROUP BY

-- as-is 2035 selection
QUERY PLAN
|--SCAN m
|--SEARCH p USING COVERING INDEX sqlite_autoindex_match_stat_players_1 (match_id=?)
|--USE TEMP B-TREE FOR GROUP BY
`--USE TEMP B-TREE FOR ORDER BY

-- as-is 2035 sums
QUERY PLAN
|--SCAN match_stat_players
|--LIST SUBQUERY 1
|  `--SCAN temp.top600
`--USE TEMP B-TREE FOR GROUP BY

-- as-is 2035 bundled
QUERY PLAN
|--SCAN match_stat_players
|--LIST SUBQUERY 2
|  |--MATERIALIZE top
|  |  |--SCAN m
|  |  |--SEARCH p USING COVERING INDEX sqlite_autoindex_match_stat_players_1 (match_id=?)
|  |  |--USE TEMP B-TREE FOR GROUP BY
|  |  `--USE TEMP B-TREE FOR ORDER BY
|  `--SCAN top
`--USE TEMP B-TREE FOR GROUP BY

-- probe 2036 selection
QUERY PLAN
|--SCAN p USING INDEX probe
|--SEARCH m USING INTEGER PRIMARY KEY (rowid=?)
`--USE TEMP B-TREE FOR ORDER BY

-- probe 2036 sums
QUERY PLAN
|--SEARCH match_stat_players USING INDEX probe (player=?)
`--LIST SUBQUERY 1
   `--SCAN temp.top600

-- probe 2036 bundled
QUERY PLAN
|--SEARCH match_stat_players USING INDEX probe (player=?)
`--LIST SUBQUERY 2
   |--MATERIALIZE top
   |  |--SCAN p USING INDEX probe
   |  |--SEARCH m USING INTEGER PRIMARY KEY (rowid=?)
   |  `--USE TEMP B-TREE FOR ORDER BY
   `--SCAN top

-- probe 2035 selection
QUERY PLAN
|--SCAN p USING INDEX probe
|--SEARCH m USING INTEGER PRIMARY KEY (rowid=?)
`--USE TEMP B-TREE FOR ORDER BY

-- probe 2035 sums
QUERY PLAN
|--SEARCH match_stat_players USING INDEX probe (player=?)
`--LIST SUBQUERY 1
   `--SCAN temp.top600

-- probe 2035 bundled
QUERY PLAN
|--SEARCH match_stat_players USING INDEX probe (player=?)
`--LIST SUBQUERY 2
   |--MATERIALIZE top
   |  |--SCAN p USING INDEX probe
   |  |--SEARCH m USING INTEGER PRIMARY KEY (rowid=?)
   |  `--USE TEMP B-TREE FOR ORDER BY
   `--SCAN top

-- (a) as-is
QUERY PLAN
|--SCAN p
|--SCALAR SUBQUERY 1
|  `--SEARCH match_stat_ids USING COVERING INDEX sqlite_autoindex_match_stat_ids_1 (text_id=?)
`--SEARCH m USING INTEGER PRIMARY KEY (rowid=?)

-- (a) indexed
QUERY PLAN
|--SEARCH p USING INDEX probe (player=?)
|--SCALAR SUBQUERY 1
|  `--SEARCH match_stat_ids USING COVERING INDEX sqlite_autoindex_match_stat_ids_1 (text_id=?)
`--SEARCH m USING INTEGER PRIMARY KEY (rowid=?)
```

## C lines

The first C line of each run is printed after the harness's `test ... ` prefix on the same line; the prefix is cut here.

### before SEED=1 (119 lines)

```
C opening build round=1 bytes=25383609 build_ms=339 to_text_ms=113 build_peak_mb=183 build_and_text_peak_mb=191
C opening build round=2 bytes=25383609 build_ms=191 to_text_ms=108 build_peak_mb=183 build_and_text_peak_mb=191
C opening build round=3 bytes=25383609 build_ms=182 to_text_ms=119 build_peak_mb=183 build_and_text_peak_mb=191
C opening build round=4 bytes=25383609 build_ms=190 to_text_ms=109 build_peak_mb=183 build_and_text_peak_mb=191
C opening build round=5 bytes=25383609 build_ms=198 to_text_ms=108 build_peak_mb=183 build_and_text_peak_mb=191
C s1-late seed=1 date=2034-04-04
C s1-late game_bytes=54445998 reports_of_others=19626035 (8972) reports_of_own=88356 (43) those_fixtures_without_report=7070557
C s1-late part competitions=27718408
C s1-late part players=22230643
C s1-late part league=1252000
C s1-late part staff=952517
C s1-late part news=846378
C s1-late part teams=713026
C s1-late part managers=307413
C s1-late part messages=208846
C s1-late build round=1 bytes=54446051 build_ms=381 to_text_ms=147 build_peak_mb=399 build_and_text_peak_mb=404
C s1-late build round=2 bytes=54446051 build_ms=386 to_text_ms=174 build_peak_mb=399 build_and_text_peak_mb=404
C s1-late build round=3 bytes=54446051 build_ms=351 to_text_ms=153 build_peak_mb=399 build_and_text_peak_mb=404
C s1-late build round=4 bytes=54446051 build_ms=348 to_text_ms=137 build_peak_mb=399 build_and_text_peak_mb=404
C s1-late build round=5 bytes=54446051 build_ms=325 to_text_ms=130 build_peak_mb=399 build_and_text_peak_mb=404
C s1-late copies game_mb=63 stats_mb=109
C s1-late held game_lock_ms=86.0 stats_lock_ms=165.584
C s1-late held game_lock_ms=89.6 stats_lock_ms=163.307
C s1-late held game_lock_ms=80.9 stats_lock_ms=143.870
C s1-late rows by_season={2033: (238258, 17798), 2034: (3031, 232)} player_row_inline_bytes=200 team_row_inline_bytes=176
C s1-late profile player=af4963d6-47c1-41f4-9081-634374ff7cab club=e39db9a5-d895-49f7-bc49-5234db47d4b4 player_sums_ms=184.2 player_last_ms=9.7 team_sums_ms=0.9
C s1-late save what=whole-season ms=1851 live_before_mb=255 extra_peak_mb=268 folder_mb=87
C s1-late continue action=advanced date=2034-04-04 bytes=54441030 total_ms=714 to_text_ms=206 peak_mb=395 to_text_peak_mb=67
C s1-late continue action=advanced date=2034-04-05 bytes=54444982 total_ms=591 to_text_ms=137 peak_mb=395 to_text_peak_mb=67
C s1-late continue action=advanced date=2034-04-06 bytes=54440888 total_ms=482 to_text_ms=155 peak_mb=395 to_text_peak_mb=67
C s1-late continue action=advanced date=2034-04-07 bytes=54441236 total_ms=470 to_text_ms=184 peak_mb=395 to_text_peak_mb=67
C s1-late continue action=advanced date=2034-04-08 bytes=54445651 total_ms=505 to_text_ms=149 peak_mb=395 to_text_peak_mb=67
C s1-late continue action=advanced date=2034-04-09 bytes=54447634 total_ms=422 to_text_ms=133 peak_mb=395 to_text_peak_mb=67
C s1-late continue action=match_day date=2034-04-10 bytes=54447635 total_ms=349 to_text_ms=140 peak_mb=395 to_text_peak_mb=67
C s1-late delegate action=advanced bytes=54883876 total_ms=522 to_text_ms=92 peak_mb=63
C s1-late save what=weekly ms=1054 live_before_mb=254 extra_peak_mb=261 folder_mb=88
C s1-late save what=nothing-new ms=1198 live_before_mb=254 extra_peak_mb=260 folder_mb=88
C s1-late save what=nothing-new-again ms=856 live_before_mb=254 extra_peak_mb=260 folder_mb=88
C season 1 over after 285 days
C s2-late seed=1 date=2035-04-11
C s2-late game_bytes=56126129 reports_of_others=18379726 (8997) reports_of_own=79709 (38) those_fixtures_without_report=7019323
C s2-late part competitions=25845406
C s2-late part players=25156618
C s2-late part league=1125531
C s2-late part news=974005
C s2-late part staff=953063
C s2-late part teams=846483
C s2-late part managers=714704
C s2-late part messages=255596
C s2-late build round=1 bytes=56126182 build_ms=409 to_text_ms=152 build_peak_mb=411 build_and_text_peak_mb=411
C s2-late build round=2 bytes=56126182 build_ms=383 to_text_ms=147 build_peak_mb=411 build_and_text_peak_mb=411
C s2-late build round=3 bytes=56126182 build_ms=375 to_text_ms=157 build_peak_mb=411 build_and_text_peak_mb=411
C s2-late build round=4 bytes=56126182 build_ms=389 to_text_ms=147 build_peak_mb=411 build_and_text_peak_mb=411
C s2-late build round=5 bytes=56126182 build_ms=367 to_text_ms=150 build_peak_mb=411 build_and_text_peak_mb=411
C s2-late copies game_mb=67 stats_mb=221
C s2-late held game_lock_ms=93.4 stats_lock_ms=310.155
C s2-late held game_lock_ms=93.1 stats_lock_ms=353.913
C s2-late held game_lock_ms=91.4 stats_lock_ms=320.002
C s2-late rows by_season={2033: (248684, 18558), 2034: (236062, 18098), 2035: (2973, 232)} player_row_inline_bytes=200 team_row_inline_bytes=176
C s2-late profile player=cc4b2153-67b2-4367-a6ca-f77d33647cbe club=e39db9a5-d895-49f7-bc49-5234db47d4b4 player_sums_ms=223.8 player_last_ms=12.1 team_sums_ms=1.1
C s2-late save what=whole-season ms=2187 live_before_mb=466 extra_peak_mb=409 folder_mb=150
C s2-late continue action=blocked date=2035-04-11 bytes=56125739 total_ms=449 to_text_ms=168 peak_mb=406 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=55912610 total_ms=251 to_text_ms=93 peak_mb=62
C s2-late continue action=blocked date=2035-04-12 bytes=56125210 total_ms=459 to_text_ms=149 peak_mb=406 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=55906485 total_ms=314 to_text_ms=104 peak_mb=62
C s2-late continue action=blocked date=2035-04-13 bytes=56119085 total_ms=422 to_text_ms=148 peak_mb=406 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=55906116 total_ms=245 to_text_ms=97 peak_mb=62
C s2-late continue action=blocked date=2035-04-14 bytes=56118716 total_ms=460 to_text_ms=172 peak_mb=406 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=55912030 total_ms=237 to_text_ms=97 peak_mb=62
C s2-late continue action=blocked date=2035-04-15 bytes=56124620 total_ms=396 to_text_ms=151 peak_mb=406 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=55915628 total_ms=253 to_text_ms=96 peak_mb=62
C s2-late continue action=blocked date=2035-04-16 bytes=56128230 total_ms=420 to_text_ms=150 peak_mb=406 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=55917858 total_ms=420 to_text_ms=101 peak_mb=62
C s2-late continue action=match_day date=2035-04-17 bytes=56130290 total_ms=448 to_text_ms=166 peak_mb=407 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=56479509 total_ms=544 to_text_ms=94 peak_mb=66
C s2-late save what=weekly ms=1449 live_before_mb=465 extra_peak_mb=399 folder_mb=151
C s2-late save what=nothing-new ms=1201 live_before_mb=465 extra_peak_mb=398 folder_mb=151
C s2-late save what=nothing-new-again ms=1248 live_before_mb=465 extra_peak_mb=398 folder_mb=151
C season 2 over after 359 days
C s3-late seed=1 date=2036-04-03
C s3-late game_bytes=60080506 reports_of_others=18838402 (9562) reports_of_own=80644 (43) those_fixtures_without_report=7198296
C s3-late part players=27784067
C s3-late part competitions=26499711
C s3-late part league=1143604
C s3-late part managers=980864
C s3-late part teams=970501
C s3-late part staff=953171
C s3-late part news=941539
C s3-late part national_teams=466367
C s3-late build round=1 bytes=60080559 build_ms=449 to_text_ms=228 build_peak_mb=437 build_and_text_peak_mb=437
C s3-late build round=2 bytes=60080559 build_ms=636 to_text_ms=224 build_peak_mb=437 build_and_text_peak_mb=437
C s3-late build round=3 bytes=60080559 build_ms=618 to_text_ms=191 build_peak_mb=437 build_and_text_peak_mb=437
C s3-late build round=4 bytes=60080559 build_ms=411 to_text_ms=154 build_peak_mb=437 build_and_text_peak_mb=437
C s3-late build round=5 bytes=60080559 build_ms=442 to_text_ms=219 build_peak_mb=437 build_and_text_peak_mb=437
C s3-late copies game_mb=72 stats_mb=337
C s3-late held game_lock_ms=122.0 stats_lock_ms=616.397
C s3-late held game_lock_ms=121.1 stats_lock_ms=539.527
C s3-late held game_lock_ms=115.8 stats_lock_ms=540.894
C s3-late rows by_season={2033: (248684, 18558), 2034: (241026, 18478), 2035: (249032, 19238), 2036: (2981, 232)} player_row_inline_bytes=200 team_row_inline_bytes=176
C s3-late profile player=af4963d6-47c1-41f4-9081-634374ff7cab club=e39db9a5-d895-49f7-bc49-5234db47d4b4 player_sums_ms=296.2 player_last_ms=20.4 team_sums_ms=2.4
C s3-late save what=whole-season ms=2676 live_before_mb=563 extra_peak_mb=532 folder_mb=219
C s3-late continue action=blocked date=2036-04-03 bytes=60080170 total_ms=456 to_text_ms=170 peak_mb=432 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=59794820 total_ms=256 to_text_ms=106 peak_mb=68
C s3-late continue action=blocked date=2036-04-04 bytes=60074972 total_ms=421 to_text_ms=152 peak_mb=432 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=59794700 total_ms=279 to_text_ms=107 peak_mb=68
C s3-late continue action=blocked date=2036-04-05 bytes=60074852 total_ms=460 to_text_ms=157 peak_mb=432 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=59799495 total_ms=454 to_text_ms=155 peak_mb=68
C s3-late continue action=blocked date=2036-04-06 bytes=60079647 total_ms=662 to_text_ms=214 peak_mb=432 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=59800192 total_ms=469 to_text_ms=151 peak_mb=68
C s3-late continue action=advanced date=2036-04-07 bytes=60081830 total_ms=1168 to_text_ms=163 peak_mb=433 to_text_peak_mb=67
C s3-late continue action=advanced date=2036-04-08 bytes=60081325 total_ms=658 to_text_ms=167 peak_mb=432 to_text_peak_mb=67
C s3-late continue action=match_day date=2036-04-09 bytes=60081326 total_ms=425 to_text_ms=161 peak_mb=432 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=60337477 total_ms=654 to_text_ms=102 peak_mb=71
C s3-late save what=weekly ms=1776 live_before_mb=562 extra_peak_mb=511 folder_mb=220
C s3-late save what=nothing-new ms=1585 live_before_mb=562 extra_peak_mb=511 folder_mb=220
C s3-late save what=nothing-new-again ms=1618 live_before_mb=562 extra_peak_mb=511 folder_mb=220
C season 3 over after 359 days
C end save what=last ms=1890 live_before_mb=564 extra_peak_mb=471 folder_mb=224
C end load_history ms=1047 rows=751657
```

### after SEED=1 (119 lines)

```
C opening build round=1 bytes=25383609 build_ms=18 to_text_ms=49 build_peak_mb=26 build_and_text_peak_mb=59
C opening build round=2 bytes=25383609 build_ms=16 to_text_ms=52 build_peak_mb=26 build_and_text_peak_mb=59
C opening build round=3 bytes=25383609 build_ms=20 to_text_ms=58 build_peak_mb=26 build_and_text_peak_mb=59
C opening build round=4 bytes=25383609 build_ms=20 to_text_ms=39 build_peak_mb=26 build_and_text_peak_mb=59
C opening build round=5 bytes=25383609 build_ms=16 to_text_ms=39 build_peak_mb=26 build_and_text_peak_mb=59
C s1-late seed=1 date=2034-04-04
C s1-late game_bytes=34030466 reports_of_others=19626035 (8972) reports_of_own=88356 (43) those_fixtures_without_report=7070557
C s1-late part players=22230643
C s1-late part competitions=8128261
C s1-late part staff=952517
C s1-late part news=846378
C s1-late part teams=713026
C s1-late part league=426615
C s1-late part managers=307413
C s1-late part messages=208846
C s1-late build round=1 bytes=33886555 build_ms=123 to_text_ms=77 build_peak_mb=63 build_and_text_peak_mb=130
C s1-late build round=2 bytes=33886555 build_ms=120 to_text_ms=80 build_peak_mb=63 build_and_text_peak_mb=130
C s1-late build round=3 bytes=33886555 build_ms=137 to_text_ms=79 build_peak_mb=63 build_and_text_peak_mb=130
C s1-late build round=4 bytes=33886555 build_ms=142 to_text_ms=86 build_peak_mb=63 build_and_text_peak_mb=130
C s1-late build round=5 bytes=33886555 build_ms=137 to_text_ms=86 build_peak_mb=63 build_and_text_peak_mb=130
C s1-late copies game_mb=63 stats_mb=109
C s1-late held game_lock_ms=87.6 stats_lock_ms=0.001
C s1-late held game_lock_ms=86.8 stats_lock_ms=0.001
C s1-late held game_lock_ms=87.4 stats_lock_ms=0.001
C s1-late rows by_season={2033: (238258, 17798), 2034: (3031, 232)} player_row_inline_bytes=200 team_row_inline_bytes=176
C s1-late profile player=af4963d6-47c1-41f4-9081-634374ff7cab club=e39db9a5-d895-49f7-bc49-5234db47d4b4 player_sums_ms=171.5 player_last_ms=6.7 team_sums_ms=0.6
C s1-late save what=whole-season ms=1421 live_before_mb=255 extra_peak_mb=155 folder_mb=87
C s1-late continue action=advanced date=2034-04-04 bytes=33881534 total_ms=230 to_text_ms=75 peak_mb=59 to_text_peak_mb=67
C s1-late continue action=advanced date=2034-04-05 bytes=33885486 total_ms=210 to_text_ms=71 peak_mb=59 to_text_peak_mb=67
C s1-late continue action=advanced date=2034-04-06 bytes=33881392 total_ms=220 to_text_ms=72 peak_mb=59 to_text_peak_mb=67
C s1-late continue action=advanced date=2034-04-07 bytes=33881740 total_ms=221 to_text_ms=81 peak_mb=59 to_text_peak_mb=67
C s1-late continue action=advanced date=2034-04-08 bytes=33886155 total_ms=207 to_text_ms=71 peak_mb=59 to_text_peak_mb=67
C s1-late continue action=advanced date=2034-04-09 bytes=33888138 total_ms=206 to_text_ms=71 peak_mb=59 to_text_peak_mb=67
C s1-late continue action=match_day date=2034-04-10 bytes=33888139 total_ms=94 to_text_ms=73 peak_mb=59 to_text_peak_mb=67
C s1-late delegate action=advanced bytes=34038758 total_ms=644 to_text_ms=69 peak_mb=63
C s1-late save what=weekly ms=847 live_before_mb=254 extra_peak_mb=149 folder_mb=88
C s1-late save what=nothing-new ms=721 live_before_mb=254 extra_peak_mb=149 folder_mb=88
C s1-late save what=nothing-new-again ms=756 live_before_mb=254 extra_peak_mb=149 folder_mb=88
C season 1 over after 285 days
C s2-late seed=1 date=2035-04-11
C s2-late game_bytes=37050621 reports_of_others=18379726 (8997) reports_of_own=79709 (38) those_fixtures_without_report=7019323
C s2-late part players=25156618
C s2-late part competitions=7501668
C s2-late part news=974005
C s2-late part staff=953063
C s2-late part teams=846483
C s2-late part managers=714704
C s2-late part league=393761
C s2-late part messages=255596
C s2-late build round=1 bytes=36838123 build_ms=162 to_text_ms=103 build_peak_mb=67 build_and_text_peak_mb=134
C s2-late build round=2 bytes=36838123 build_ms=160 to_text_ms=106 build_peak_mb=67 build_and_text_peak_mb=134
C s2-late build round=3 bytes=36838123 build_ms=170 to_text_ms=106 build_peak_mb=67 build_and_text_peak_mb=134
C s2-late build round=4 bytes=36838123 build_ms=172 to_text_ms=107 build_peak_mb=67 build_and_text_peak_mb=134
C s2-late build round=5 bytes=36838123 build_ms=169 to_text_ms=107 build_peak_mb=67 build_and_text_peak_mb=134
C s2-late copies game_mb=67 stats_mb=221
C s2-late held game_lock_ms=154.6 stats_lock_ms=0.001
C s2-late held game_lock_ms=155.3 stats_lock_ms=0.001
C s2-late held game_lock_ms=159.2 stats_lock_ms=0.001
C s2-late rows by_season={2033: (248684, 18558), 2034: (236062, 18098), 2035: (2973, 232)} player_row_inline_bytes=200 team_row_inline_bytes=176
C s2-late profile player=cc4b2153-67b2-4367-a6ca-f77d33647cbe club=e39db9a5-d895-49f7-bc49-5234db47d4b4 player_sums_ms=302.9 player_last_ms=16.7 team_sums_ms=1.8
C s2-late save what=whole-season ms=1965 live_before_mb=466 extra_peak_mb=183 folder_mb=150
C s2-late continue action=blocked date=2035-04-11 bytes=36837680 total_ms=106 to_text_ms=76 peak_mb=62 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=36837102 total_ms=245 to_text_ms=78 peak_mb=62
C s2-late continue action=blocked date=2035-04-12 bytes=36837151 total_ms=103 to_text_ms=75 peak_mb=62 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=36830977 total_ms=244 to_text_ms=80 peak_mb=62
C s2-late continue action=blocked date=2035-04-13 bytes=36831026 total_ms=125 to_text_ms=77 peak_mb=62 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=36830608 total_ms=256 to_text_ms=75 peak_mb=62
C s2-late continue action=blocked date=2035-04-14 bytes=36830657 total_ms=102 to_text_ms=79 peak_mb=62 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=36836522 total_ms=209 to_text_ms=76 peak_mb=62
C s2-late continue action=blocked date=2035-04-15 bytes=36836561 total_ms=102 to_text_ms=76 peak_mb=62 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=36838575 total_ms=237 to_text_ms=76 peak_mb=62
C s2-late continue action=blocked date=2035-04-16 bytes=36838617 total_ms=99 to_text_ms=74 peak_mb=62 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=36839824 total_ms=573 to_text_ms=116 peak_mb=62
C s2-late continue action=match_day date=2035-04-17 bytes=36839708 total_ms=170 to_text_ms=114 peak_mb=62 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=36988291 total_ms=752 to_text_ms=106 peak_mb=66
C s2-late save what=weekly ms=1052 live_before_mb=465 extra_peak_mb=175 folder_mb=151
C s2-late save what=nothing-new ms=778 live_before_mb=465 extra_peak_mb=175 folder_mb=151
C s2-late save what=nothing-new-again ms=792 live_before_mb=465 extra_peak_mb=175 folder_mb=151
C season 2 over after 359 days
C s3-late seed=1 date=2036-04-03
C s3-late game_bytes=40539332 reports_of_others=18838402 (9562) reports_of_own=80644 (43) those_fixtures_without_report=7198296
C s3-late part players=27784067
C s3-late part competitions=7699557
C s3-late part managers=980864
C s3-late part teams=970501
C s3-late part staff=953171
C s3-late part news=941539
C s3-late part national_teams=466367
C s3-late part league=402584
C s3-late build round=1 bytes=40259279 build_ms=117 to_text_ms=80 build_peak_mb=72 build_and_text_peak_mb=140
C s3-late build round=2 bytes=40259279 build_ms=115 to_text_ms=79 build_peak_mb=72 build_and_text_peak_mb=140
C s3-late build round=3 bytes=40259279 build_ms=116 to_text_ms=78 build_peak_mb=72 build_and_text_peak_mb=140
C s3-late build round=4 bytes=40259279 build_ms=114 to_text_ms=77 build_peak_mb=72 build_and_text_peak_mb=140
C s3-late build round=5 bytes=40259279 build_ms=114 to_text_ms=77 build_peak_mb=72 build_and_text_peak_mb=140
C s3-late copies game_mb=72 stats_mb=337
C s3-late held game_lock_ms=116.0 stats_lock_ms=0.001
C s3-late held game_lock_ms=114.5 stats_lock_ms=0.001
C s3-late held game_lock_ms=113.7 stats_lock_ms=0.001
C s3-late rows by_season={2033: (248684, 18558), 2034: (241026, 18478), 2035: (249032, 19238), 2036: (2981, 232)} player_row_inline_bytes=200 team_row_inline_bytes=176
C s3-late profile player=af4963d6-47c1-41f4-9081-634374ff7cab club=e39db9a5-d895-49f7-bc49-5234db47d4b4 player_sums_ms=285.9 player_last_ms=19.3 team_sums_ms=1.9
C s3-late save what=whole-season ms=2060 live_before_mb=563 extra_peak_mb=191 folder_mb=218
C s3-late continue action=blocked date=2036-04-03 bytes=40258890 total_ms=114 to_text_ms=81 peak_mb=68 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=40253646 total_ms=281 to_text_ms=86 peak_mb=68
C s3-late continue action=blocked date=2036-04-04 bytes=40253692 total_ms=120 to_text_ms=82 peak_mb=68 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=40253526 total_ms=279 to_text_ms=82 peak_mb=68
C s3-late continue action=blocked date=2036-04-05 bytes=40253572 total_ms=114 to_text_ms=84 peak_mb=68 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=40258321 total_ms=328 to_text_ms=83 peak_mb=68
C s3-late continue action=blocked date=2036-04-06 bytes=40258367 total_ms=120 to_text_ms=84 peak_mb=68 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=40259018 total_ms=308 to_text_ms=85 peak_mb=68
C s3-late continue action=advanced date=2036-04-07 bytes=40260550 total_ms=490 to_text_ms=85 peak_mb=68 to_text_peak_mb=67
C s3-late continue action=advanced date=2036-04-08 bytes=40260045 total_ms=325 to_text_ms=82 peak_mb=68 to_text_peak_mb=67
C s3-late continue action=match_day date=2036-04-09 bytes=40260046 total_ms=120 to_text_ms=87 peak_mb=68 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=40407950 total_ms=641 to_text_ms=84 peak_mb=71
C s3-late save what=weekly ms=1136 live_before_mb=562 extra_peak_mb=172 folder_mb=220
C s3-late save what=nothing-new ms=953 live_before_mb=562 extra_peak_mb=172 folder_mb=220
C s3-late save what=nothing-new-again ms=976 live_before_mb=562 extra_peak_mb=172 folder_mb=220
C season 3 over after 359 days
C end save what=last ms=1234 live_before_mb=564 extra_peak_mb=130 folder_mb=224
C end load_history ms=884 rows=751657
```

### before SEED=7 (126 lines)

```
C opening build round=1 bytes=25295165 build_ms=234 to_text_ms=67 build_peak_mb=183 build_and_text_peak_mb=191
C opening build round=2 bytes=25295165 build_ms=140 to_text_ms=66 build_peak_mb=183 build_and_text_peak_mb=191
C opening build round=3 bytes=25295165 build_ms=142 to_text_ms=66 build_peak_mb=183 build_and_text_peak_mb=191
C opening build round=4 bytes=25295165 build_ms=142 to_text_ms=67 build_peak_mb=183 build_and_text_peak_mb=191
C opening build round=5 bytes=25295165 build_ms=140 to_text_ms=65 build_peak_mb=183 build_and_text_peak_mb=191
C s1-late seed=7 date=2034-04-04
C s1-late game_bytes=54292551 reports_of_others=19624623 (8972) reports_of_own=95921 (43) those_fixtures_without_report=7085836
C s1-late part competitions=27724397
C s1-late part players=22136561
C s1-late part league=1242136
C s1-late part staff=952283
C s1-late part news=824798
C s1-late part teams=708737
C s1-late part managers=307703
C s1-late part national_teams=194845
C s1-late build round=1 bytes=54292604 build_ms=363 to_text_ms=139 build_peak_mb=398 build_and_text_peak_mb=403
C s1-late build round=2 bytes=54292604 build_ms=350 to_text_ms=144 build_peak_mb=398 build_and_text_peak_mb=403
C s1-late build round=3 bytes=54292604 build_ms=329 to_text_ms=132 build_peak_mb=398 build_and_text_peak_mb=403
C s1-late build round=4 bytes=54292604 build_ms=331 to_text_ms=136 build_peak_mb=398 build_and_text_peak_mb=403
C s1-late build round=5 bytes=54292604 build_ms=341 to_text_ms=139 build_peak_mb=398 build_and_text_peak_mb=403
C s1-late copies game_mb=62 stats_mb=109
C s1-late held game_lock_ms=81.8 stats_lock_ms=144.725
C s1-late held game_lock_ms=83.5 stats_lock_ms=141.542
C s1-late held game_lock_ms=83.2 stats_lock_ms=137.383
C s1-late rows by_season={2033: (237789, 17798), 2034: (2958, 232)} player_row_inline_bytes=200 team_row_inline_bytes=176
C s1-late profile player=1897b221-ff5e-4188-ac21-6a8d4f423d29 club=5c748f29-5264-4b33-a8b8-6f43f4bd4a1f player_sums_ms=164.2 player_last_ms=7.0 team_sums_ms=0.8
C s1-late save what=whole-season ms=1405 live_before_mb=241 extra_peak_mb=268 folder_mb=87
C s1-late continue action=blocked date=2034-04-04 bytes=54292330 total_ms=385 to_text_ms=149 peak_mb=394 to_text_peak_mb=67
C s1-late delegate action=advanced bytes=54144395 total_ms=203 to_text_ms=98 peak_mb=59
C s1-late continue action=blocked date=2034-04-05 bytes=54288110 total_ms=387 to_text_ms=146 peak_mb=394 to_text_peak_mb=67
C s1-late delegate action=advanced bytes=54151151 total_ms=209 to_text_ms=95 peak_mb=59
C s1-late continue action=blocked date=2034-04-06 bytes=54294862 total_ms=388 to_text_ms=136 peak_mb=394 to_text_peak_mb=67
C s1-late delegate action=advanced bytes=54146932 total_ms=200 to_text_ms=92 peak_mb=59
C s1-late continue action=blocked date=2034-04-07 bytes=54290647 total_ms=382 to_text_ms=138 peak_mb=394 to_text_peak_mb=67
C s1-late delegate action=advanced bytes=54146738 total_ms=217 to_text_ms=90 peak_mb=59
C s1-late continue action=blocked date=2034-04-08 bytes=54290450 total_ms=389 to_text_ms=142 peak_mb=394 to_text_peak_mb=67
C s1-late delegate action=advanced bytes=54151344 total_ms=178 to_text_ms=91 peak_mb=59
C s1-late continue action=blocked date=2034-04-09 bytes=54295059 total_ms=382 to_text_ms=136 peak_mb=394 to_text_peak_mb=67
C s1-late delegate action=advanced bytes=54152443 total_ms=211 to_text_ms=93 peak_mb=59
C s1-late continue action=match_day date=2034-04-10 bytes=54296002 total_ms=381 to_text_ms=147 peak_mb=394 to_text_peak_mb=67
C s1-late delegate action=advanced bytes=54741622 total_ms=483 to_text_ms=88 peak_mb=62
C s1-late save what=weekly ms=966 live_before_mb=241 extra_peak_mb=260 folder_mb=88
C s1-late save what=nothing-new ms=914 live_before_mb=241 extra_peak_mb=260 folder_mb=88
C s1-late save what=nothing-new-again ms=884 live_before_mb=241 extra_peak_mb=260 folder_mb=88
C season 1 over after 285 days
C s2-late seed=7 date=2035-04-11
C s2-late game_bytes=55891815 reports_of_others=18299005 (8997) reports_of_own=78948 (38) those_fixtures_without_report=6985071
C s2-late part competitions=25725741
C s2-late part players=25143123
C s2-late part league=1094464
C s2-late part staff=952607
C s2-late part news=934957
C s2-late part teams=841139
C s2-late part managers=715745
C s2-late part messages=232876
C s2-late build round=1 bytes=55891868 build_ms=389 to_text_ms=181 build_peak_mb=410 build_and_text_peak_mb=410
C s2-late build round=2 bytes=55891868 build_ms=511 to_text_ms=198 build_peak_mb=410 build_and_text_peak_mb=410
C s2-late build round=3 bytes=55891868 build_ms=361 to_text_ms=138 build_peak_mb=410 build_and_text_peak_mb=410
C s2-late build round=4 bytes=55891868 build_ms=356 to_text_ms=141 build_peak_mb=410 build_and_text_peak_mb=410
C s2-late build round=5 bytes=55891868 build_ms=363 to_text_ms=143 build_peak_mb=410 build_and_text_peak_mb=410
C s2-late copies game_mb=67 stats_mb=221
C s2-late held game_lock_ms=90.1 stats_lock_ms=314.713
C s2-late held game_lock_ms=94.2 stats_lock_ms=318.693
C s2-late held game_lock_ms=95.0 stats_lock_ms=329.107
C s2-late rows by_season={2033: (248123, 18558), 2034: (235529, 18098), 2035: (2979, 232)} player_row_inline_bytes=200 team_row_inline_bytes=176
C s2-late profile player=ef2e1187-673f-422b-87d5-599b89bb3101 club=5c748f29-5264-4b33-a8b8-6f43f4bd4a1f player_sums_ms=231.2 player_last_ms=14.5 team_sums_ms=1.2
C s2-late save what=whole-season ms=2260 live_before_mb=439 extra_peak_mb=406 folder_mb=150
C s2-late continue action=blocked date=2035-04-11 bytes=55891505 total_ms=507 to_text_ms=146 peak_mb=405 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=55678375 total_ms=254 to_text_ms=99 peak_mb=62
C s2-late continue action=blocked date=2035-04-12 bytes=55891699 total_ms=453 to_text_ms=147 peak_mb=405 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=55672055 total_ms=263 to_text_ms=87 peak_mb=62
C s2-late continue action=blocked date=2035-04-13 bytes=55885379 total_ms=405 to_text_ms=140 peak_mb=405 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=55671213 total_ms=272 to_text_ms=90 peak_mb=62
C s2-late continue action=blocked date=2035-04-14 bytes=55884537 total_ms=404 to_text_ms=142 peak_mb=405 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=55677724 total_ms=218 to_text_ms=85 peak_mb=62
C s2-late continue action=blocked date=2035-04-15 bytes=55891045 total_ms=403 to_text_ms=141 peak_mb=405 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=55680090 total_ms=245 to_text_ms=84 peak_mb=62
C s2-late continue action=advanced date=2035-04-16 bytes=55903156 total_ms=654 to_text_ms=145 peak_mb=405 to_text_peak_mb=67
C s2-late continue action=match_day date=2035-04-17 bytes=55903153 total_ms=343 to_text_ms=145 peak_mb=405 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=56260775 total_ms=488 to_text_ms=90 peak_mb=66
C s2-late save what=weekly ms=1394 live_before_mb=438 extra_peak_mb=381 folder_mb=151
C s2-late save what=nothing-new ms=1258 live_before_mb=438 extra_peak_mb=380 folder_mb=151
C s2-late save what=nothing-new-again ms=1263 live_before_mb=438 extra_peak_mb=380 folder_mb=151
C season 2 over after 359 days
C s3-late seed=7 date=2036-04-03
C s3-late game_bytes=60022792 reports_of_others=18825581 (9564) reports_of_own=85532 (41) those_fixtures_without_report=7158389
C s3-late part players=27750328
C s3-late part competitions=26448810
C s3-late part league=1155096
C s3-late part managers=996542
C s3-late part teams=964756
C s3-late part staff=952709
C s3-late part news=948441
C s3-late part national_teams=456954
C s3-late build round=1 bytes=60022845 build_ms=417 to_text_ms=159 build_peak_mb=436 build_and_text_peak_mb=436
C s3-late build round=2 bytes=60022845 build_ms=413 to_text_ms=153 build_peak_mb=436 build_and_text_peak_mb=436
C s3-late build round=3 bytes=60022845 build_ms=393 to_text_ms=152 build_peak_mb=436 build_and_text_peak_mb=436
C s3-late build round=4 bytes=60022845 build_ms=391 to_text_ms=155 build_peak_mb=436 build_and_text_peak_mb=436
C s3-late build round=5 bytes=60022845 build_ms=401 to_text_ms=153 build_peak_mb=436 build_and_text_peak_mb=436
C s3-late copies game_mb=72 stats_mb=336
C s3-late held game_lock_ms=104.3 stats_lock_ms=474.396
C s3-late held game_lock_ms=107.3 stats_lock_ms=461.483
C s3-late held game_lock_ms=109.9 stats_lock_ms=501.482
C s3-late rows by_season={2033: (248123, 18558), 2034: (240520, 18478), 2035: (249004, 19238), 2036: (2996, 232)} player_row_inline_bytes=200 team_row_inline_bytes=176
C s3-late profile player=97412db9-5c3d-49bc-8cef-c73d4ce8385d club=5c748f29-5264-4b33-a8b8-6f43f4bd4a1f player_sums_ms=290.3 player_last_ms=19.8 team_sums_ms=2.3
C s3-late save what=whole-season ms=2598 live_before_mb=537 extra_peak_mb=527 folder_mb=218
C s3-late continue action=blocked date=2036-04-03 bytes=60022470 total_ms=440 to_text_ms=162 peak_mb=432 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=59736787 total_ms=319 to_text_ms=105 peak_mb=68
C s3-late continue action=blocked date=2036-04-04 bytes=60018179 total_ms=422 to_text_ms=148 peak_mb=432 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=59735891 total_ms=312 to_text_ms=105 peak_mb=68
C s3-late continue action=blocked date=2036-04-05 bytes=60017283 total_ms=451 to_text_ms=155 peak_mb=432 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=59740386 total_ms=280 to_text_ms=107 peak_mb=68
C s3-late continue action=blocked date=2036-04-06 bytes=60021778 total_ms=539 to_text_ms=217 peak_mb=432 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=59741379 total_ms=300 to_text_ms=96 peak_mb=68
C s3-late continue action=blocked date=2036-04-07 bytes=60022768 total_ms=406 to_text_ms=140 peak_mb=432 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=59744040 total_ms=411 to_text_ms=100 peak_mb=68
C s3-late continue action=blocked date=2036-04-08 bytes=60025430 total_ms=417 to_text_ms=147 peak_mb=432 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=59742656 total_ms=292 to_text_ms=104 peak_mb=68
C s3-late continue action=match_day date=2036-04-09 bytes=60023872 total_ms=429 to_text_ms=158 peak_mb=432 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=60274699 total_ms=547 to_text_ms=85 peak_mb=71
C s3-late save what=weekly ms=1746 live_before_mb=535 extra_peak_mb=510 folder_mb=219
C s3-late save what=nothing-new ms=1540 live_before_mb=535 extra_peak_mb=510 folder_mb=219
C s3-late save what=nothing-new-again ms=1580 live_before_mb=535 extra_peak_mb=510 folder_mb=219
C season 3 over after 359 days
C end save what=last ms=1833 live_before_mb=537 extra_peak_mb=470 folder_mb=223
C end load_history ms=977 rows=750529
```

### after SEED=7 (126 lines)

```
C opening build round=1 bytes=25295165 build_ms=18 to_text_ms=47 build_peak_mb=26 build_and_text_peak_mb=59
C opening build round=2 bytes=25295165 build_ms=15 to_text_ms=43 build_peak_mb=26 build_and_text_peak_mb=59
C opening build round=3 bytes=25295165 build_ms=15 to_text_ms=43 build_peak_mb=26 build_and_text_peak_mb=59
C opening build round=4 bytes=25295165 build_ms=15 to_text_ms=43 build_peak_mb=26 build_and_text_peak_mb=59
C opening build round=5 bytes=25295165 build_ms=18 to_text_ms=42 build_peak_mb=26 build_and_text_peak_mb=59
C s1-late seed=7 date=2034-04-04
C s1-late game_bytes=33891792 reports_of_others=19624623 (8972) reports_of_own=95921 (43) those_fixtures_without_report=7085836
C s1-late part players=22136561
C s1-late part competitions=8135662
C s1-late part staff=952283
C s1-late part news=824798
C s1-late part teams=708737
C s1-late part league=430112
C s1-late part managers=307703
C s1-late part national_teams=194845
C s1-late build round=1 bytes=33748172 build_ms=78 to_text_ms=57 build_peak_mb=62 build_and_text_peak_mb=130
C s1-late build round=2 bytes=33748172 build_ms=78 to_text_ms=57 build_peak_mb=62 build_and_text_peak_mb=130
C s1-late build round=3 bytes=33748172 build_ms=77 to_text_ms=54 build_peak_mb=62 build_and_text_peak_mb=130
C s1-late build round=4 bytes=33748172 build_ms=77 to_text_ms=52 build_peak_mb=62 build_and_text_peak_mb=130
C s1-late build round=5 bytes=33748172 build_ms=77 to_text_ms=53 build_peak_mb=62 build_and_text_peak_mb=130
C s1-late copies game_mb=62 stats_mb=109
C s1-late held game_lock_ms=77.6 stats_lock_ms=0.001
C s1-late held game_lock_ms=78.5 stats_lock_ms=0.001
C s1-late held game_lock_ms=82.7 stats_lock_ms=0.002
C s1-late rows by_season={2033: (237789, 17798), 2034: (2958, 232)} player_row_inline_bytes=200 team_row_inline_bytes=176
C s1-late profile player=1897b221-ff5e-4188-ac21-6a8d4f423d29 club=5c748f29-5264-4b33-a8b8-6f43f4bd4a1f player_sums_ms=160.0 player_last_ms=6.7 team_sums_ms=0.6
C s1-late save what=whole-season ms=1200 live_before_mb=241 extra_peak_mb=155 folder_mb=87
C s1-late continue action=blocked date=2034-04-04 bytes=33747898 total_ms=85 to_text_ms=61 peak_mb=59 to_text_peak_mb=67
C s1-late delegate action=advanced bytes=33743636 total_ms=187 to_text_ms=71 peak_mb=59
C s1-late continue action=blocked date=2034-04-05 bytes=33743678 total_ms=89 to_text_ms=71 peak_mb=59 to_text_peak_mb=67
C s1-late delegate action=advanced bytes=33750392 total_ms=205 to_text_ms=71 peak_mb=59
C s1-late continue action=blocked date=2034-04-06 bytes=33750430 total_ms=90 to_text_ms=71 peak_mb=59 to_text_peak_mb=67
C s1-late delegate action=advanced bytes=33746173 total_ms=217 to_text_ms=71 peak_mb=59
C s1-late continue action=blocked date=2034-04-07 bytes=33746215 total_ms=89 to_text_ms=71 peak_mb=59 to_text_peak_mb=67
C s1-late delegate action=advanced bytes=33745979 total_ms=217 to_text_ms=72 peak_mb=59
C s1-late continue action=blocked date=2034-04-08 bytes=33746018 total_ms=89 to_text_ms=72 peak_mb=59 to_text_peak_mb=67
C s1-late delegate action=advanced bytes=33750585 total_ms=190 to_text_ms=71 peak_mb=59
C s1-late continue action=blocked date=2034-04-09 bytes=33750627 total_ms=89 to_text_ms=71 peak_mb=59 to_text_peak_mb=67
C s1-late delegate action=advanced bytes=33751684 total_ms=200 to_text_ms=68 peak_mb=59
C s1-late continue action=match_day date=2034-04-10 bytes=33751570 total_ms=83 to_text_ms=70 peak_mb=59 to_text_peak_mb=67
C s1-late delegate action=advanced bytes=33906337 total_ms=504 to_text_ms=70 peak_mb=62
C s1-late save what=weekly ms=803 live_before_mb=241 extra_peak_mb=148 folder_mb=88
C s1-late save what=nothing-new ms=661 live_before_mb=241 extra_peak_mb=148 folder_mb=88
C s1-late save what=nothing-new-again ms=639 live_before_mb=241 extra_peak_mb=148 folder_mb=88
C season 1 over after 285 days
C s2-late seed=7 date=2035-04-11
C s2-late game_bytes=36925462 reports_of_others=18299005 (8997) reports_of_own=78948 (38) those_fixtures_without_report=6985071
C s2-late part players=25143123
C s2-late part competitions=7462724
C s2-late part staff=952607
C s2-late part news=934957
C s2-late part teams=841139
C s2-late part managers=715745
C s2-late part league=391128
C s2-late part messages=232876
C s2-late build round=1 bytes=36712232 build_ms=97 to_text_ms=69 build_peak_mb=67 build_and_text_peak_mb=134
C s2-late build round=2 bytes=36712232 build_ms=92 to_text_ms=72 build_peak_mb=67 build_and_text_peak_mb=134
C s2-late build round=3 bytes=36712232 build_ms=91 to_text_ms=69 build_peak_mb=67 build_and_text_peak_mb=134
C s2-late build round=4 bytes=36712232 build_ms=90 to_text_ms=70 build_peak_mb=67 build_and_text_peak_mb=134
C s2-late build round=5 bytes=36712232 build_ms=96 to_text_ms=70 build_peak_mb=67 build_and_text_peak_mb=134
C s2-late copies game_mb=67 stats_mb=221
C s2-late held game_lock_ms=90.8 stats_lock_ms=0.002
C s2-late held game_lock_ms=90.8 stats_lock_ms=0.002
C s2-late held game_lock_ms=91.2 stats_lock_ms=0.001
C s2-late rows by_season={2033: (248123, 18558), 2034: (235529, 18098), 2035: (2979, 232)} player_row_inline_bytes=200 team_row_inline_bytes=176
C s2-late profile player=ef2e1187-673f-422b-87d5-599b89bb3101 club=5c748f29-5264-4b33-a8b8-6f43f4bd4a1f player_sums_ms=218.2 player_last_ms=12.1 team_sums_ms=1.3
C s2-late save what=whole-season ms=1821 live_before_mb=439 extra_peak_mb=181 folder_mb=150
C s2-late continue action=blocked date=2035-04-11 bytes=36711869 total_ms=107 to_text_ms=80 peak_mb=62 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=36712022 total_ms=264 to_text_ms=79 peak_mb=62
C s2-late continue action=blocked date=2035-04-12 bytes=36712063 total_ms=111 to_text_ms=82 peak_mb=62 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=36705702 total_ms=282 to_text_ms=81 peak_mb=62
C s2-late continue action=blocked date=2035-04-13 bytes=36705743 total_ms=109 to_text_ms=78 peak_mb=62 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=36704860 total_ms=284 to_text_ms=80 peak_mb=62
C s2-late continue action=blocked date=2035-04-14 bytes=36704901 total_ms=108 to_text_ms=79 peak_mb=62 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=36711371 total_ms=235 to_text_ms=78 peak_mb=62
C s2-late continue action=blocked date=2035-04-15 bytes=36711409 total_ms=108 to_text_ms=79 peak_mb=62 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=36712545 total_ms=240 to_text_ms=74 peak_mb=62
C s2-late continue action=advanced date=2035-04-16 bytes=36719668 total_ms=367 to_text_ms=76 peak_mb=62 to_text_peak_mb=67
C s2-late continue action=match_day date=2035-04-17 bytes=36719665 total_ms=102 to_text_ms=76 peak_mb=62 to_text_peak_mb=67
C s2-late delegate action=advanced bytes=36871494 total_ms=509 to_text_ms=76 peak_mb=66
C s2-late save what=weekly ms=912 live_before_mb=438 extra_peak_mb=157 folder_mb=151
C s2-late save what=nothing-new ms=769 live_before_mb=438 extra_peak_mb=157 folder_mb=151
C s2-late save what=nothing-new-again ms=793 live_before_mb=438 extra_peak_mb=157 folder_mb=151
C season 2 over after 359 days
C s3-late seed=7 date=2036-04-03
C s3-late game_bytes=40494059 reports_of_others=18825581 (9564) reports_of_own=85532 (41) those_fixtures_without_report=7158389
C s3-late part players=27750328
C s3-late part competitions=7661485
C s3-late part managers=996542
C s3-late part teams=964756
C s3-late part staff=952709
C s3-late part news=948441
C s3-late part national_teams=456954
C s3-late part league=413688
C s3-late build round=1 bytes=40212782 build_ms=111 to_text_ms=80 build_peak_mb=72 build_and_text_peak_mb=139
C s3-late build round=2 bytes=40212782 build_ms=112 to_text_ms=80 build_peak_mb=72 build_and_text_peak_mb=139
C s3-late build round=3 bytes=40212782 build_ms=112 to_text_ms=81 build_peak_mb=72 build_and_text_peak_mb=139
C s3-late build round=4 bytes=40212782 build_ms=113 to_text_ms=82 build_peak_mb=72 build_and_text_peak_mb=139
C s3-late build round=5 bytes=40212782 build_ms=109 to_text_ms=69 build_peak_mb=72 build_and_text_peak_mb=139
C s3-late copies game_mb=72 stats_mb=336
C s3-late held game_lock_ms=105.7 stats_lock_ms=0.001
C s3-late held game_lock_ms=108.6 stats_lock_ms=0.001
C s3-late held game_lock_ms=108.7 stats_lock_ms=0.002
C s3-late rows by_season={2033: (248123, 18558), 2034: (240520, 18478), 2035: (249004, 19238), 2036: (2996, 232)} player_row_inline_bytes=200 team_row_inline_bytes=176
C s3-late profile player=97412db9-5c3d-49bc-8cef-c73d4ce8385d club=5c748f29-5264-4b33-a8b8-6f43f4bd4a1f player_sums_ms=282.3 player_last_ms=19.5 team_sums_ms=1.8
C s3-late save what=whole-season ms=1975 live_before_mb=537 extra_peak_mb=186 folder_mb=218
C s3-late continue action=blocked date=2036-04-03 bytes=40212407 total_ms=113 to_text_ms=83 peak_mb=68 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=40208054 total_ms=312 to_text_ms=82 peak_mb=68
C s3-late continue action=blocked date=2036-04-04 bytes=40208116 total_ms=114 to_text_ms=82 peak_mb=68 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=40207158 total_ms=307 to_text_ms=77 peak_mb=68
C s3-late continue action=blocked date=2036-04-05 bytes=40207220 total_ms=121 to_text_ms=76 peak_mb=68 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=40211653 total_ms=288 to_text_ms=82 peak_mb=68
C s3-late continue action=blocked date=2036-04-06 bytes=40211715 total_ms=115 to_text_ms=99 peak_mb=68 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=40212646 total_ms=278 to_text_ms=84 peak_mb=68
C s3-late continue action=blocked date=2036-04-07 bytes=40212705 total_ms=115 to_text_ms=85 peak_mb=68 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=40215307 total_ms=459 to_text_ms=83 peak_mb=68
C s3-late continue action=blocked date=2036-04-08 bytes=40215367 total_ms=134 to_text_ms=122 peak_mb=68 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=40213923 total_ms=326 to_text_ms=81 peak_mb=68
C s3-late continue action=match_day date=2036-04-09 bytes=40213809 total_ms=111 to_text_ms=83 peak_mb=68 to_text_peak_mb=67
C s3-late delegate action=advanced bytes=40362450 total_ms=605 to_text_ms=82 peak_mb=71
C s3-late save what=weekly ms=1110 live_before_mb=535 extra_peak_mb=172 folder_mb=219
C s3-late save what=nothing-new ms=891 live_before_mb=535 extra_peak_mb=171 folder_mb=219
C s3-late save what=nothing-new-again ms=956 live_before_mb=535 extra_peak_mb=171 folder_mb=219
C season 3 over after 359 days
C end save what=last ms=1168 live_before_mb=537 extra_peak_mb=129 folder_mb=223
C end load_history ms=996 rows=750529
```
