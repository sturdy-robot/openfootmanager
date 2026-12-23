Cloud run worldgen-1524-parity-23dec: DONE

**Finding:** seeds 1-2 read high. One-division spread / two/one: seeds 1-2 2.7486 / 0.8681; 1-12 2.5945 / 0.9399; 21-32 (extra run) 2.5161 / 0.9730. The test's Followed scope is not the cause. At this commit, 21-32 gives one-division 2.5161 and two-division 2.4482: if the earlier 2.45 meant one-division, it is **not reproduced**; I don't know which figure or commit it came from.

**Setup:** worked (apt exit 0, Rust 1.95.0, numpy 2.5.3, scipy 1.18.1). Commit b645b33433be7829f4435cd0d554bad61c8f9687. BEFORE adds the one uncommitted `divisions < usize::MAX` edit. All edits restored.

**Step 1** (seeds 1-12): AFTER exit 0, BEFORE exit 0; 1 passed and 5280 DIVISION_CLUB rows each; wall 219s / 222s with build, tests 4.84s / 7.88s.

**Steps 3-4.** Wall times exclude compiling; "debug" is the dev profile (opt-level 1, dependencies 3).

| Run | exit | SPREAD line | release wall | debug wall |
|---|---|---|---|---|
| AFTER, committed seeds 1,2 | 101 (FAILS) | one-division 2.749 two-division 2.386 share 0.868 | 1.01s | not run |
| AFTER, 1-6, Scope::Everything | 0 (passes) | one-division 2.609 two-division 2.481 share 0.951 | 3.21s | 3.78s |
| AFTER, 1-6, no with_scope | 0 (passes) | one-division 2.609 two-division 2.481 share 0.951 | 3.39s | 4.16s |
| BEFORE, 1-6, no with_scope | 101 (FAILS) | one-division 2.609 two-division 2.097 share 0.804 | 3.29s | not run |

Failing test in both FAILS rows: `a_division_is_as_spread_in_a_two_division_nation_as_in_a_one_division_nation`.

Seeds 1-2 match step 2 (2.7486, 2.3860) to 0.001: **yes**.

## Step 2, AFTER (verbatim)

```
rows with ovr '-': 0; max tier 2
seed 1: one 2.5586 (divisions 10, clubs 200) two 2.4379 (divisions 12, clubs 240) two/one 0.9528
seed 2: one 2.9263 (divisions 10, clubs 200) two 2.3329 (divisions 12, clubs 240) two/one 0.7972
seed 3: one 2.4396 (divisions 10, clubs 200) two 2.3922 (divisions 12, clubs 240) two/one 0.9806
seed 4: one 2.6075 (divisions 10, clubs 200) two 2.4943 (divisions 12, clubs 240) two/one 0.9566
seed 5: one 2.3487 (divisions 10, clubs 200) two 2.7078 (divisions 12, clubs 240) two/one 1.1529
seed 6: one 2.7308 (divisions 10, clubs 200) two 2.5027 (divisions 12, clubs 240) two/one 0.9165
seed 7: one 2.6167 (divisions 10, clubs 200) two 2.2488 (divisions 12, clubs 240) two/one 0.8594
seed 8: one 2.5012 (divisions 10, clubs 200) two 2.4594 (divisions 12, clubs 240) two/one 0.9833
seed 9: one 2.6593 (divisions 10, clubs 200) two 2.1869 (divisions 12, clubs 240) two/one 0.8224
seed 10: one 2.5555 (divisions 10, clubs 200) two 2.6012 (divisions 12, clubs 240) two/one 1.0179
seed 11: one 2.6832 (divisions 10, clubs 200) two 2.3945 (divisions 12, clubs 240) two/one 0.8924
seed 12: one 2.4571 (divisions 10, clubs 200) two 2.4583 (divisions 12, clubs 240) two/one 1.0005
seeds 1-2: one 2.7486 (divisions 20, clubs 400) two 2.3860 (divisions 24, clubs 480) two/one 0.8681
seeds 1-6: one 2.6088 (divisions 60, clubs 1200) two 2.4808 (divisions 72, clubs 1440) two/one 0.9509
seeds 7-12: one 2.5801 (divisions 60, clubs 1200) two 2.3955 (divisions 72, clubs 1440) two/one 0.9284
seeds 1-12: one 2.5945 (divisions 120, clubs 2400) two 2.4385 (divisions 144, clubs 2880) two/one 0.9399
seed 1 one-division nation AR: 1.9690 (clubs 20)
seed 1 one-division nation BE: 3.1090 (clubs 20)
seed 1 one-division nation HR: 2.5737 (clubs 20)
seed 1 one-division nation IE: 2.6423 (clubs 20)
seed 1 one-division nation NIR: 3.0382 (clubs 20)
seed 1 one-division nation NL: 2.5244 (clubs 20)
seed 1 one-division nation PT: 2.7350 (clubs 20)
seed 1 one-division nation SCO: 2.4984 (clubs 20)
seed 1 one-division nation SE: 1.9787 (clubs 20)
seed 1 one-division nation WAL: 2.2533 (clubs 20)
seed 2 one-division nation AR: 3.4985 (clubs 20)
seed 2 one-division nation BE: 3.1431 (clubs 20)
seed 2 one-division nation HR: 2.7504 (clubs 20)
seed 2 one-division nation IE: 2.2707 (clubs 20)
seed 2 one-division nation NIR: 2.9448 (clubs 20)
seed 2 one-division nation NL: 2.6002 (clubs 20)
seed 2 one-division nation PT: 3.0519 (clubs 20)
seed 2 one-division nation SCO: 2.4590 (clubs 20)
seed 2 one-division nation SE: 3.2165 (clubs 20)
seed 2 one-division nation WAL: 3.1069 (clubs 20)
```

## Step 2, BEFORE (verbatim)

```
rows with ovr '-': 0; max tier 2
seed 1: one 2.5586 (divisions 10, clubs 200) two 2.0410 (divisions 12, clubs 240) two/one 0.7977
seed 2: one 2.9263 (divisions 10, clubs 200) two 1.9608 (divisions 12, clubs 240) two/one 0.6701
seed 3: one 2.4396 (divisions 10, clubs 200) two 2.0716 (divisions 12, clubs 240) two/one 0.8491
seed 4: one 2.6075 (divisions 10, clubs 200) two 2.0398 (divisions 12, clubs 240) two/one 0.7823
seed 5: one 2.3487 (divisions 10, clubs 200) two 2.3127 (divisions 12, clubs 240) two/one 0.9847
seed 6: one 2.7308 (divisions 10, clubs 200) two 2.1408 (divisions 12, clubs 240) two/one 0.7839
seed 7: one 2.6167 (divisions 10, clubs 200) two 1.8890 (divisions 12, clubs 240) two/one 0.7219
seed 8: one 2.5012 (divisions 10, clubs 200) two 2.0795 (divisions 12, clubs 240) two/one 0.8314
seed 9: one 2.6593 (divisions 10, clubs 200) two 1.9382 (divisions 12, clubs 240) two/one 0.7288
seed 10: one 2.5555 (divisions 10, clubs 200) two 2.1921 (divisions 12, clubs 240) two/one 0.8578
seed 11: one 2.6832 (divisions 10, clubs 200) two 1.9771 (divisions 12, clubs 240) two/one 0.7369
seed 12: one 2.4571 (divisions 10, clubs 200) two 2.0633 (divisions 12, clubs 240) two/one 0.8397
seeds 1-2: one 2.7486 (divisions 20, clubs 400) two 2.0013 (divisions 24, clubs 480) two/one 0.7281
seeds 1-6: one 2.6088 (divisions 60, clubs 1200) two 2.0974 (divisions 72, clubs 1440) two/one 0.8040
seeds 7-12: one 2.5801 (divisions 60, clubs 1200) two 2.0257 (divisions 72, clubs 1440) two/one 0.7851
seeds 1-12: one 2.5945 (divisions 120, clubs 2400) two 2.0619 (divisions 144, clubs 2880) two/one 0.7947
seed 1 one-division nation AR: 1.9690 (clubs 20)
seed 1 one-division nation BE: 3.1090 (clubs 20)
seed 1 one-division nation HR: 2.5737 (clubs 20)
seed 1 one-division nation IE: 2.6423 (clubs 20)
seed 1 one-division nation NIR: 3.0382 (clubs 20)
seed 1 one-division nation NL: 2.5244 (clubs 20)
seed 1 one-division nation PT: 2.7350 (clubs 20)
seed 1 one-division nation SCO: 2.4984 (clubs 20)
seed 1 one-division nation SE: 1.9787 (clubs 20)
seed 1 one-division nation WAL: 2.2533 (clubs 20)
seed 2 one-division nation AR: 3.4985 (clubs 20)
seed 2 one-division nation BE: 3.1431 (clubs 20)
seed 2 one-division nation HR: 2.7504 (clubs 20)
seed 2 one-division nation IE: 2.2707 (clubs 20)
seed 2 one-division nation NIR: 2.9448 (clubs 20)
seed 2 one-division nation NL: 2.6002 (clubs 20)
seed 2 one-division nation PT: 3.0519 (clubs 20)
seed 2 one-division nation SCO: 2.4590 (clubs 20)
seed 2 one-division nation SE: 3.2165 (clubs 20)
seed 2 one-division nation WAL: 3.1069 (clubs 20)
```

## Extra, not in the job: AFTER, seeds 21-32 (exit 0, verbatim)

```
rows with ovr '-': 0; max tier 2
seed 21: one 2.4702 (divisions 10, clubs 200) two 2.4541 (divisions 12, clubs 240) two/one 0.9935
seed 22: one 2.5314 (divisions 10, clubs 200) two 2.4983 (divisions 12, clubs 240) two/one 0.9869
seed 23: one 2.3461 (divisions 10, clubs 200) two 2.4636 (divisions 12, clubs 240) two/one 1.0501
seed 24: one 2.6086 (divisions 10, clubs 200) two 2.5328 (divisions 12, clubs 240) two/one 0.9709
seed 25: one 2.4543 (divisions 10, clubs 200) two 2.5339 (divisions 12, clubs 240) two/one 1.0325
seed 26: one 2.3819 (divisions 10, clubs 200) two 2.4554 (divisions 12, clubs 240) two/one 1.0309
seed 27: one 2.4898 (divisions 10, clubs 200) two 2.3556 (divisions 12, clubs 240) two/one 0.9461
seed 28: one 2.4406 (divisions 10, clubs 200) two 2.4786 (divisions 12, clubs 240) two/one 1.0156
seed 29: one 2.5862 (divisions 10, clubs 200) two 2.3294 (divisions 12, clubs 240) two/one 0.9007
seed 30: one 2.5513 (divisions 10, clubs 200) two 2.3782 (divisions 12, clubs 240) two/one 0.9321
seed 31: one 2.5055 (divisions 10, clubs 200) two 2.3603 (divisions 12, clubs 240) two/one 0.9421
seed 32: one 2.7966 (divisions 10, clubs 200) two 2.5257 (divisions 12, clubs 240) two/one 0.9032
seeds 21-32: one 2.5161 (divisions 120, clubs 2400) two 2.4482 (divisions 144, clubs 2880) two/one 0.9730
```
