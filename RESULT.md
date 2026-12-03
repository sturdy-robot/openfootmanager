Cloud run green1535b: PARTIAL

Setup: worked. apt install (webkit2gtk-4.1, gtk-3, rsvg2, ayatana-appindicator3, patchelf, xdg-utils) exit 0; Rust 1.95.0 from rust-toolchain.toml. Started on ae5e94e7c56fd180c0873c07b9d51d42fc54c577 (claude/measure-pr-1535-renewal-e56h1s); measured branch jb (fix/renewal-price-follows-value):
```
47c2e4f9 test(contracts): fixtures carry the rating a worth-based ask reads; the harness prices each squad at its worth (#1535)
102a9f15 fix(contracts): a renewal ask is worked from what the player is worth now, not from the wage he has (#1535)
bafc2c2e test(contracts): a renewal ask is worked from what the player is worth, never from the wage he has (#1535)
```

## Step 1: cargo test --locked --workspace --no-fail-fast (exit 101) — NOT GREEN
113 "test result" lines, summed: 5670 passed; 1 failed; 74 ignored. No compile errors.
One failing test (ofm_core, tests/contracts_tests.rs; rerun `-p ofm_core --test contracts_tests`: 96 passed; 1 failed):
```
---- high_value_star_expects_more_than_fringe_player stdout ----

thread 'high_value_star_expects_more_than_fringe_player' (30324) panicked at crates/ofm_core/tests/contracts_tests.rs:671:5:
assertion failed: matches!(star_outcome.decision, RenewalDecision::CounterOffer)
```

## Step 2: OFM_MEASURE_SEASONS=12 release where_the_wage_bill_grows (exit 0)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 905.50s
Flow lines (verbatim):
```
      S1 end | div 0 ALL  | n 459 | bill/budget p10 0.93 p50 0.94 p90 0.95 | over budget   0.0% | over 110% cap   0.0% | worth bill/budget p50 0.95, bill/worth bill p50 0.99 | median bill  279218 (staff 16016) budget  297995 cash    6657388
    S2 start | div 0 ALL  | n 459 | bill/budget p10 0.98 p50 1.02 p90 1.06 | over budget  75.6% | over 110% cap   1.1% | worth bill/budget p50 1.08, bill/worth bill p50 0.95 | median bill  303739 (staff 16016) budget  297995 cash    7230141
      S2 end | div 0 ALL  | n 459 | bill/budget p10 1.01 p50 1.06 p90 1.12 | over budget  92.2% | over 110% cap  18.7% | worth bill/budget p50 1.07, bill/worth bill p50 1.00 | median bill  314417 (staff 16016) budget  297995 cash    4576003
    S3 start | div 0 ALL  | n 459 | bill/budget p10 1.03 p50 1.09 p90 1.16 | over budget  98.0% | over 110% cap  42.5% | worth bill/budget p50 1.16, bill/worth bill p50 0.94 | median bill  324945 (staff 16016) budget  297995 cash    5541063
      S3 end | div 0 ALL  | n 459 | bill/budget p10 1.12 p50 1.23 p90 1.35 | over budget 100.0% | over 110% cap  94.1% | worth bill/budget p50 1.13, bill/worth bill p50 1.08 | median bill  367709 (staff 16016) budget  297995 cash    2375618
    S4 start | div 0 ALL  | n 459 | bill/budget p10 1.14 p50 1.25 p90 1.37 | over budget 100.0% | over 110% cap  96.1% | worth bill/budget p50 1.20, bill/worth bill p50 1.03 | median bill  374012 (staff 16016) budget  297995 cash    3097108
      S4 end | div 0 ALL  | n 459 | bill/budget p10 1.28 p50 1.43 p90 1.57 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.18, bill/worth bill p50 1.21 | median bill  419803 (staff 16016) budget  297995 cash   -2304376
    S5 start | div 0 ALL  | n 459 | bill/budget p10 1.30 p50 1.45 p90 1.59 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.24, bill/worth bill p50 1.16 | median bill  426591 (staff 16016) budget  297995 cash   -1338543
      S5 end | div 0 ALL  | n 459 | bill/budget p10 1.43 p50 1.60 p90 1.79 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.20, bill/worth bill p50 1.33 | median bill  478098 (staff 16016) budget  297995 cash   -9469501
    S6 start | div 0 ALL  | n 459 | bill/budget p10 1.44 p50 1.63 p90 1.81 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.26, bill/worth bill p50 1.29 | median bill  486767 (staff 16016) budget  297995 cash   -8808643
      S6 end | div 0 ALL  | n 459 | bill/budget p10 1.47 p50 1.66 p90 1.88 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.21, bill/worth bill p50 1.37 | median bill  496778 (staff 16016) budget  297995 cash  -19566206
    S7 start | div 0 ALL  | n 459 | bill/budget p10 1.49 p50 1.70 p90 1.91 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.28, bill/worth bill p50 1.33 | median bill  504836 (staff 16016) budget  297995 cash  -19123401
      S7 end | div 0 ALL  | n 459 | bill/budget p10 1.47 p50 1.67 p90 1.89 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.21, bill/worth bill p50 1.37 | median bill  497691 (staff 16016) budget  297995 cash  -30731783
    S8 start | div 0 ALL  | n 459 | bill/budget p10 1.49 p50 1.69 p90 1.91 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.28, bill/worth bill p50 1.33 | median bill  506438 (staff 16016) budget  297995 cash  -30234542
      S8 end | div 0 ALL  | n 459 | bill/budget p10 1.47 p50 1.67 p90 1.89 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.21, bill/worth bill p50 1.38 | median bill  499230 (staff 16016) budget  297995 cash  -40702345
    S9 start | div 0 ALL  | n 459 | bill/budget p10 1.50 p50 1.70 p90 1.94 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.28, bill/worth bill p50 1.33 | median bill  507760 (staff 16016) budget  297995 cash  -40436283
      S9 end | div 0 ALL  | n 459 | bill/budget p10 1.46 p50 1.66 p90 1.91 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.21, bill/worth bill p50 1.38 | median bill  496127 (staff 16016) budget  297995 cash  -50506354
   S10 start | div 0 ALL  | n 459 | bill/budget p10 1.49 p50 1.69 p90 1.94 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.27, bill/worth bill p50 1.33 | median bill  504099 (staff 16016) budget  297995 cash  -50306354
     S10 end | div 0 ALL  | n 459 | bill/budget p10 1.43 p50 1.65 p90 1.91 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.20, bill/worth bill p50 1.38 | median bill  491264 (staff 16016) budget  297995 cash  -63710731
   S11 start | div 0 ALL  | n 459 | bill/budget p10 1.45 p50 1.67 p90 1.94 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.26, bill/worth bill p50 1.34 | median bill  500419 (staff 16016) budget  297995 cash  -61733048
     S11 end | div 0 ALL  | n 459 | bill/budget p10 1.44 p50 1.64 p90 1.87 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.19, bill/worth bill p50 1.38 | median bill  482473 (staff 16016) budget  297995 cash  -74536787
   S12 start | div 0 ALL  | n 459 | bill/budget p10 1.45 p50 1.67 p90 1.92 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.25, bill/worth bill p50 1.33 | median bill  492806 (staff 16016) budget  297995 cash  -73444629
     S12 end | div 0 ALL  | n 459 | bill/budget p10 1.44 p50 1.63 p90 1.89 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.18, bill/worth bill p50 1.39 | median bill  481944 (staff 16016) budget  297995 cash  -85100157
   S13 start | div 0 ALL  | n 459 | bill/budget p10 1.47 p50 1.67 p90 1.91 | over budget 100.0% | over 110% cap 100.0% | worth bill/budget p50 1.24, bill/worth bill p50 1.34 | median bill  492189 (staff 16016) budget  297995 cash  -82674374
FLOW S1 (weekly wage, all AI clubs summed)
  renewals      : within cap n 184 net +428200; over cap n 0 net +0; all n 184 net +428200
  signed (club) : within cap n 1 net +7000; over cap n 0 net +0; all n 1 net +7000
  signed (none) : within cap n 0 net +0; over cap n 0 net +0; all n 0 net +0
  left (to club): within cap n 1 net -5329; over cap n 0 net +0; all n 1 net -5329
  left (to none): within cap n 0 net +0; over cap n 0 net +0; all n 0 net +0
  renewals priced at 1.310 of the wage they replaced
FLOW S2 (weekly wage, all AI clubs summed)
  renewals      : within cap n 1934 net +6571821; over cap n 13 net +34261; all n 1947 net +6606082
  signed (club) : within cap n 13 net +132000; over cap n 0 net +0; all n 13 net +132000
  signed (none) : within cap n 113 net +1948000; over cap n 0 net +0; all n 113 net +1948000
  left (to club): within cap n 13 net -110640; over cap n 0 net +0; all n 13 net -110640
  left (to none): within cap n 215 net -1141840; over cap n 5 net -24858; all n 220 net -1166698
  renewals priced at 1.288 of the wage they replaced
FLOW S3 (weekly wage, all AI clubs summed)
  renewals      : within cap n 2456 net +15406298; over cap n 838 net +5520666; all n 3294 net +20926964
  signed (club) : within cap n 6 net +106000; over cap n 4 net +75000; all n 10 net +181000
  signed (none) : within cap n 25 net +374000; over cap n 3 net +54000; all n 28 net +428000
  left (to club): within cap n 9 net -90622; over cap n 1 net -9800; all n 10 net -100422
  left (to none): within cap n 135 net -1277681; over cap n 204 net -1922845; all n 339 net -3200526
  renewals priced at 1.514 of the wage they replaced
FLOW S4 (weekly wage, all AI clubs summed)
  renewals      : within cap n 218 net +1504503; over cap n 3261 net +21865561; all n 3479 net +23370064
  signed (club) : within cap n 0 net +0; over cap n 10 net +181000; all n 10 net +181000
  signed (none) : within cap n 2 net +43000; over cap n 13 net +187000; all n 15 net +230000
  left (to club): within cap n 1 net -6000; over cap n 9 net -114799; all n 10 net -120799
  left (to none): within cap n 2 net -17738; over cap n 133 net -1546363; all n 135 net -1564101
  renewals priced at 1.513 of the wage they replaced
FLOW S5 (weekly wage, all AI clubs summed)
  renewals      : within cap n 9 net +51614; over cap n 3633 net +23073018; all n 3642 net +23124632
  signed (club) : within cap n 0 net +0; over cap n 19 net +310000; all n 19 net +310000
  signed (none) : within cap n 0 net +0; over cap n 9 net +140000; all n 9 net +140000
  left (to club): within cap n 0 net +0; over cap n 19 net -233122; all n 19 net -233122
  left (to none): within cap n 0 net +0; over cap n 164 net -2098177; all n 164 net -2098177
  renewals priced at 1.447 of the wage they replaced
FLOW S6 (weekly wage, all AI clubs summed)
  renewals      : within cap n 0 net +0; over cap n 3460 net +9270850; all n 3460 net +9270850
  signed (club) : within cap n 0 net +0; over cap n 15 net +305000; all n 15 net +305000
  signed (none) : within cap n 0 net +0; over cap n 42 net +536000; all n 42 net +536000
  left (to club): within cap n 0 net +0; over cap n 15 net -320000; all n 15 net -320000
  left (to none): within cap n 0 net +0; over cap n 359 net -4835548; all n 359 net -4835548
  renewals priced at 1.148 of the wage they replaced
FLOW S7 (weekly wage, all AI clubs summed)
  renewals      : within cap n 0 net +0; over cap n 3239 net +3757378; all n 3239 net +3757378
  signed (club) : within cap n 0 net +0; over cap n 9 net +173000; all n 9 net +173000
  signed (none) : within cap n 0 net +0; over cap n 16 net +212000; all n 16 net +212000
  left (to club): within cap n 0 net +0; over cap n 9 net -208000; all n 9 net -208000
  left (to none): within cap n 0 net +0; over cap n 408 net -6510140; all n 408 net -6510140
  renewals priced at 1.061 of the wage they replaced
FLOW S8 (weekly wage, all AI clubs summed)
  renewals      : within cap n 0 net +0; over cap n 3490 net +2228106; all n 3490 net +2228106
  signed (club) : within cap n 0 net +0; over cap n 3 net +62000; all n 3 net +62000
  signed (none) : within cap n 0 net +0; over cap n 32 net +427000; all n 32 net +427000
  left (to club): within cap n 0 net +0; over cap n 3 net -78000; all n 3 net -78000
  left (to none): within cap n 0 net +0; over cap n 305 net -5393283; all n 305 net -5393283
  renewals priced at 1.032 of the wage they replaced
FLOW S9 (weekly wage, all AI clubs summed)
  renewals      : within cap n 0 net +0; over cap n 2883 net +2646925; all n 2883 net +2646925
  signed (club) : within cap n 0 net +0; over cap n 2 net +38000; all n 2 net +38000
  signed (none) : within cap n 0 net +0; over cap n 33 net +421000; all n 33 net +421000
  left (to club): within cap n 0 net +0; over cap n 2 net -46000; all n 2 net -46000
  left (to none): within cap n 0 net +0; over cap n 464 net -8420375; all n 464 net -8420375
  renewals priced at 1.048 of the wage they replaced
FLOW S10 (weekly wage, all AI clubs summed)
  renewals      : within cap n 4 net +31547; over cap n 3514 net +1188882; all n 3518 net +1220429
  signed (club) : within cap n 0 net +0; over cap n 4 net +85000; all n 4 net +85000
  signed (none) : within cap n 0 net +0; over cap n 40 net +479000; all n 40 net +479000
  left (to club): within cap n 0 net +0; over cap n 4 net -101000; all n 4 net -101000
  left (to none): within cap n 0 net +0; over cap n 417 net -7103000; all n 417 net -7103000
  renewals priced at 1.018 of the wage they replaced
FLOW S11 (weekly wage, all AI clubs summed)
  renewals      : within cap n 0 net +0; over cap n 3511 net +853362; all n 3511 net +853362
  signed (club) : within cap n 0 net +0; over cap n 2 net +45000; all n 2 net +45000
  signed (none) : within cap n 0 net +0; over cap n 42 net +501000; all n 42 net +501000
  left (to club): within cap n 0 net +0; over cap n 2 net -46000; all n 2 net -46000
  left (to none): within cap n 0 net +0; over cap n 416 net -7263000; all n 416 net -7263000
  renewals priced at 1.012 of the wage they replaced
FLOW S12 (weekly wage, all AI clubs summed)
  renewals      : within cap n 0 net +0; over cap n 3021 net +3712142; all n 3021 net +3712142
  signed (club) : within cap n 0 net +0; over cap n 2 net +41000; all n 2 net +41000
  signed (none) : within cap n 0 net +0; over cap n 23 net +373000; all n 23 net +373000
  left (to club): within cap n 0 net +0; over cap n 2 net -46000; all n 2 net -46000
  left (to none): within cap n 0 net +0; over cap n 453 net -7720000; all n 453 net -7720000
  renewals priced at 1.064 of the wage they replaced
```

## Step 3
Step 1 was NOT green: 1 failure (high_value_star_expects_more_than_fringe_player). Nothing was fixed.
