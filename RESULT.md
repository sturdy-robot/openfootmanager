Cloud run board-pr6-g1: DONE

## Steps
- Setup: apt libs installed (exit 0); Rust 1.95.0 per rust-toolchain.toml worked; no npm. Workspace builds.
- Step 1: `grid` = origin/feat/board-match-judgement, HEAD f8b8be0e00369b0682c901f47dadcdd9a83db0b0 (as expected).
- Step 2: origin/measure/club-ovr at 7cbf785eda2adc3bb2848d6ac930f986d2af8e3a; /tmp/harness.patch = 1353 lines; `git apply --3way` clean (no conflicts); `cargo build --release -p season-harness --tests` exit 0 (10m02s).
- Step 3: `const ROLLOVER_DRIFT: f64 = 0.3;` matched exactly once. Restored to 0.3 afterwards.
- Step 4: `WARNING_CHARGE: u8 = 2;` and `CRITICAL_CHARGE: u8 = 4;` each matched exactly once; set to 0 for the finance-off runs; both dirs restored via git checkout.
- Result branch commits: the 10 .txt files (raw logs) and this RESULT.md. The harness patch is not committed.

## Runs (exit code, wall time)
- lambda-0.0 lambda=0.0 exit=0 wall=432s
- lambda-0.1 lambda=0.1 exit=0 wall=433s
- lambda-0.2 lambda=0.2 exit=0 wall=445s
- lambda-0.3 lambda=0.3 exit=0 wall=431s
- lambda-0.4 lambda=0.4 exit=0 wall=435s
- lambda-0.5 lambda=0.5 exit=0 wall=441s
- lambda-0.6 lambda=0.6 exit=0 wall=419s
- lambda-0.75 lambda=0.75 exit=0 wall=399s
- finance-off-0.0 lambda=0.0 exit=0 wall=431s
- finance-off-0.3 lambda=0.3 exit=0 wall=447s

## BOARD_AI_SUMMARY lines (verbatim), per run

### lambda-0.0 (λ=0.0, finance ON)
```
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 114, 0 | 0.317 | 43.9, 20.1% | +1.0
BOARD_AI_SUMMARY decile 2 | 360 | 114, 0 | 0.317 | 44.2, 16.4% | +1.0
BOARD_AI_SUMMARY decile 3 | 360 | 122, 0 | 0.339 | 44.2, 20.1% | -0.1
BOARD_AI_SUMMARY decile 4 | 360 | 124, 0 | 0.344 | 43.4, 19.5% | -0.2
BOARD_AI_SUMMARY decile 5 | 360 | 108, 0 | 0.300 | 45.7, 21.5% | +0.8
BOARD_AI_SUMMARY decile 6 | 360 | 135, 0 | 0.375 | 42.5, 24.0% | -0.5
BOARD_AI_SUMMARY decile 7 | 360 | 127, 0 | 0.353 | 43.8, 21.5% | +0.0
BOARD_AI_SUMMARY decile 8 | 360 | 128, 0 | 0.356 | 42.1, 20.5% | -0.4
BOARD_AI_SUMMARY decile 9 | 360 | 112, 0 | 0.311 | 42.7, 18.7% | -0.1
BOARD_AI_SUMMARY decile 10 | 360 | 123, 0 | 0.342 | 40.3, 27.8% | -1.5
```
RUN FAILED lines: none

### lambda-0.1 (λ=0.1, finance ON)
```
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 106, 0 | 0.294 | 42.6, 21.0% | +1.3
BOARD_AI_SUMMARY decile 2 | 360 | 105, 0 | 0.292 | 40.8, 22.3% | +0.7
BOARD_AI_SUMMARY decile 3 | 360 | 120, 0 | 0.333 | 43.3, 21.5% | -0.4
BOARD_AI_SUMMARY decile 4 | 360 | 119, 0 | 0.331 | 44.9, 18.1% | -0.5
BOARD_AI_SUMMARY decile 5 | 360 | 106, 0 | 0.294 | 44.3, 19.8% | +0.5
BOARD_AI_SUMMARY decile 6 | 360 | 126, 0 | 0.350 | 41.5, 23.0% | -0.8
BOARD_AI_SUMMARY decile 7 | 360 | 109, 0 | 0.303 | 43.3, 18.7% | +1.2
BOARD_AI_SUMMARY decile 8 | 360 | 124, 0 | 0.344 | 41.4, 19.4% | -1.0
BOARD_AI_SUMMARY decile 9 | 360 | 104, 0 | 0.289 | 43.1, 17.3% | +0.2
BOARD_AI_SUMMARY decile 10 | 360 | 110, 0 | 0.306 | 41.7, 21.3% | -1.3
```
RUN FAILED lines: none

### lambda-0.2 (λ=0.2, finance ON)
```
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 95, 0 | 0.264 | 42.1, 19.6% | +0.7
BOARD_AI_SUMMARY decile 2 | 360 | 94, 0 | 0.261 | 40.9, 20.4% | +1.0
BOARD_AI_SUMMARY decile 3 | 360 | 107, 0 | 0.297 | 41.8, 22.9% | -0.3
BOARD_AI_SUMMARY decile 4 | 360 | 105, 0 | 0.292 | 41.6, 23.2% | -0.3
BOARD_AI_SUMMARY decile 5 | 360 | 99, 0 | 0.275 | 44.0, 20.1% | +0.9
BOARD_AI_SUMMARY decile 6 | 360 | 114, 0 | 0.317 | 40.8, 22.0% | -0.6
BOARD_AI_SUMMARY decile 7 | 360 | 101, 0 | 0.281 | 42.9, 19.2% | +1.0
BOARD_AI_SUMMARY decile 8 | 360 | 119, 0 | 0.331 | 40.5, 21.0% | -1.2
BOARD_AI_SUMMARY decile 9 | 360 | 101, 0 | 0.281 | 41.8, 22.8% | +0.0
BOARD_AI_SUMMARY decile 10 | 360 | 106, 0 | 0.294 | 39.9, 25.7% | -1.1
```
RUN FAILED lines: none

### lambda-0.3 (λ=0.3, finance ON)
```
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 81, 0 | 0.225 | 42.1, 22.0% | +1.1
BOARD_AI_SUMMARY decile 2 | 360 | 84, 0 | 0.233 | 40.9, 22.9% | +0.9
BOARD_AI_SUMMARY decile 3 | 360 | 101, 0 | 0.281 | 41.3, 21.1% | -0.3
BOARD_AI_SUMMARY decile 4 | 360 | 92, 0 | 0.256 | 41.8, 20.1% | -0.4
BOARD_AI_SUMMARY decile 5 | 360 | 89, 0 | 0.247 | 44.2, 22.1% | +1.1
BOARD_AI_SUMMARY decile 6 | 360 | 108, 0 | 0.300 | 39.5, 22.3% | -1.0
BOARD_AI_SUMMARY decile 7 | 360 | 91, 0 | 0.253 | 42.7, 17.5% | +0.7
BOARD_AI_SUMMARY decile 8 | 360 | 99, 0 | 0.275 | 40.6, 22.2% | -1.0
BOARD_AI_SUMMARY decile 9 | 360 | 92, 0 | 0.256 | 42.5, 17.4% | -0.2
BOARD_AI_SUMMARY decile 10 | 360 | 93, 0 | 0.258 | 40.3, 20.8% | -0.9
```
RUN FAILED lines: none

### lambda-0.4 (λ=0.4, finance ON)
```
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 71, 0 | 0.197 | 41.6, 20.1% | +0.8
BOARD_AI_SUMMARY decile 2 | 360 | 69, 0 | 0.192 | 41.0, 20.3% | +1.2
BOARD_AI_SUMMARY decile 3 | 360 | 89, 0 | 0.247 | 40.7, 21.2% | -0.3
BOARD_AI_SUMMARY decile 4 | 360 | 92, 0 | 0.256 | 42.0, 19.6% | -0.6
BOARD_AI_SUMMARY decile 5 | 360 | 73, 0 | 0.203 | 42.1, 20.7% | +0.9
BOARD_AI_SUMMARY decile 6 | 360 | 89, 0 | 0.247 | 40.3, 23.2% | -0.3
BOARD_AI_SUMMARY decile 7 | 360 | 82, 0 | 0.228 | 42.3, 16.9% | +0.5
BOARD_AI_SUMMARY decile 8 | 360 | 85, 0 | 0.236 | 40.6, 21.6% | -0.9
BOARD_AI_SUMMARY decile 9 | 360 | 76, 0 | 0.211 | 39.8, 20.9% | -0.2
BOARD_AI_SUMMARY decile 10 | 360 | 77, 0 | 0.214 | 39.6, 24.1% | -1.0
```
RUN FAILED lines: none

### lambda-0.5 (λ=0.5, finance ON)
```
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 55, 0 | 0.153 | 40.7, 22.6% | +1.0
BOARD_AI_SUMMARY decile 2 | 360 | 58, 0 | 0.161 | 41.1, 16.7% | +1.4
BOARD_AI_SUMMARY decile 3 | 360 | 75, 0 | 0.208 | 39.2, 26.6% | -0.5
BOARD_AI_SUMMARY decile 4 | 360 | 79, 0 | 0.219 | 41.7, 19.1% | -0.8
BOARD_AI_SUMMARY decile 5 | 360 | 54, 0 | 0.150 | 41.4, 22.2% | +0.9
BOARD_AI_SUMMARY decile 6 | 360 | 80, 0 | 0.222 | 39.6, 23.2% | -1.1
BOARD_AI_SUMMARY decile 7 | 360 | 68, 0 | 0.189 | 42.6, 19.5% | +1.0
BOARD_AI_SUMMARY decile 8 | 360 | 69, 0 | 0.192 | 39.4, 25.0% | -0.7
BOARD_AI_SUMMARY decile 9 | 360 | 65, 0 | 0.181 | 41.5, 18.8% | -0.2
BOARD_AI_SUMMARY decile 10 | 360 | 62, 0 | 0.172 | 39.3, 23.9% | -1.0
```
RUN FAILED lines: none

### lambda-0.6 (λ=0.6, finance ON)
```
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 52, 0 | 0.144 | 40.3, 24.1% | +1.2
BOARD_AI_SUMMARY decile 2 | 360 | 52, 0 | 0.144 | 39.9, 21.2% | +0.8
BOARD_AI_SUMMARY decile 3 | 360 | 62, 0 | 0.172 | 39.5, 21.8% | -0.5
BOARD_AI_SUMMARY decile 4 | 360 | 63, 0 | 0.175 | 42.2, 17.0% | +0.1
BOARD_AI_SUMMARY decile 5 | 360 | 53, 0 | 0.147 | 42.8, 17.0% | +1.1
BOARD_AI_SUMMARY decile 6 | 360 | 74, 0 | 0.206 | 39.6, 20.4% | -1.5
BOARD_AI_SUMMARY decile 7 | 360 | 56, 0 | 0.156 | 41.5, 21.4% | +1.0
BOARD_AI_SUMMARY decile 8 | 360 | 61, 0 | 0.169 | 40.7, 20.5% | -0.5
BOARD_AI_SUMMARY decile 9 | 360 | 56, 0 | 0.156 | 40.8, 20.3% | -0.2
BOARD_AI_SUMMARY decile 10 | 360 | 49, 0 | 0.136 | 37.9, 25.2% | -1.5
```
RUN FAILED lines: none

### lambda-0.75 (λ=0.75, finance ON)
```
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 39, 0 | 0.108 | 41.1, 17.4% | +1.2
BOARD_AI_SUMMARY decile 2 | 360 | 38, 0 | 0.106 | 40.2, 22.3% | +0.8
BOARD_AI_SUMMARY decile 3 | 360 | 53, 0 | 0.147 | 39.9, 21.5% | -0.3
BOARD_AI_SUMMARY decile 4 | 360 | 44, 0 | 0.122 | 40.6, 19.2% | -0.4
BOARD_AI_SUMMARY decile 5 | 360 | 34, 0 | 0.094 | 40.5, 23.4% | +0.8
BOARD_AI_SUMMARY decile 6 | 360 | 51, 0 | 0.142 | 38.9, 21.7% | -1.1
BOARD_AI_SUMMARY decile 7 | 360 | 49, 0 | 0.136 | 41.4, 19.5% | +0.9
BOARD_AI_SUMMARY decile 8 | 360 | 50, 0 | 0.139 | 39.6, 24.3% | -0.9
BOARD_AI_SUMMARY decile 9 | 360 | 47, 0 | 0.131 | 40.8, 20.4% | -0.2
BOARD_AI_SUMMARY decile 10 | 360 | 41, 0 | 0.114 | 39.1, 23.9% | -1.0
```
RUN FAILED lines: none

### finance-off-0.0 (λ=0.0, finance OFF)
```
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 27, 0 | 0.075 | 59.0, 10.6% | +0.8
BOARD_AI_SUMMARY decile 2 | 360 | 24, 0 | 0.067 | 58.9, 6.0% | +1.3
BOARD_AI_SUMMARY decile 3 | 360 | 33, 0 | 0.092 | 57.6, 10.5% | +0.1
BOARD_AI_SUMMARY decile 4 | 360 | 36, 0 | 0.100 | 55.2, 12.1% | -0.8
BOARD_AI_SUMMARY decile 5 | 360 | 32, 0 | 0.089 | 58.1, 9.3% | +0.6
BOARD_AI_SUMMARY decile 6 | 360 | 39, 0 | 0.108 | 56.0, 9.5% | -0.8
BOARD_AI_SUMMARY decile 7 | 360 | 30, 0 | 0.083 | 57.5, 8.9% | +0.8
BOARD_AI_SUMMARY decile 8 | 360 | 32, 0 | 0.089 | 53.6, 14.3% | -1.2
BOARD_AI_SUMMARY decile 9 | 360 | 30, 0 | 0.083 | 55.6, 11.2% | -0.2
BOARD_AI_SUMMARY decile 10 | 360 | 28, 0 | 0.078 | 54.9, 11.0% | -0.6
```
RUN FAILED lines: none

### finance-off-0.3 (λ=0.3, finance OFF)
```
BOARD_AI_SUMMARY scope Everything
BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit
BOARD_AI_SUMMARY decile 1 | 360 | 14, 0 | 0.039 | 55.7, 10.9% | +0.9
BOARD_AI_SUMMARY decile 2 | 360 | 16, 0 | 0.044 | 55.4, 7.4% | +1.0
BOARD_AI_SUMMARY decile 3 | 360 | 15, 0 | 0.042 | 54.7, 9.6% | +0.3
BOARD_AI_SUMMARY decile 4 | 360 | 25, 0 | 0.069 | 53.7, 12.8% | -0.3
BOARD_AI_SUMMARY decile 5 | 360 | 20, 0 | 0.056 | 53.1, 13.1% | +0.3
BOARD_AI_SUMMARY decile 6 | 360 | 22, 0 | 0.061 | 50.6, 14.8% | -1.1
BOARD_AI_SUMMARY decile 7 | 360 | 14, 0 | 0.039 | 53.7, 11.9% | +1.0
BOARD_AI_SUMMARY decile 8 | 360 | 13, 0 | 0.036 | 52.0, 14.3% | -0.7
BOARD_AI_SUMMARY decile 9 | 360 | 18, 0 | 0.050 | 52.0, 12.5% | -0.8
BOARD_AI_SUMMARY decile 10 | 360 | 20, 0 | 0.056 | 53.8, 9.9% | -0.5
```
RUN FAILED lines: none

## Table

| run | total board sackings | highest decile (sackings/club-season) | lowest |
|---|---|---|---|
| lambda-0.0 (λ=0.0, finance ON) | 1207 (10 deciles) | decile 6: 0.375 | decile 5: 0.300 |
| lambda-0.1 (λ=0.1, finance ON) | 1129 (10 deciles) | decile 6: 0.350 | decile 9: 0.289 |
| lambda-0.2 (λ=0.2, finance ON) | 1041 (10 deciles) | decile 8: 0.331 | decile 2: 0.261 |
| lambda-0.3 (λ=0.3, finance ON) | 930 (10 deciles) | decile 6: 0.300 | decile 1: 0.225 |
| lambda-0.4 (λ=0.4, finance ON) | 803 (10 deciles) | decile 4: 0.256 | decile 2: 0.192 |
| lambda-0.5 (λ=0.5, finance ON) | 665 (10 deciles) | decile 6: 0.222 | decile 5: 0.150 |
| lambda-0.6 (λ=0.6, finance ON) | 578 (10 deciles) | decile 6: 0.206 | decile 10: 0.136 |
| lambda-0.75 (λ=0.75, finance ON) | 446 (10 deciles) | decile 3: 0.147 | decile 5: 0.094 |
| finance-off-0.0 (λ=0.0, finance OFF) | 311 (10 deciles) | decile 6: 0.108 | decile 2: 0.067 |
| finance-off-0.3 (λ=0.3, finance OFF) | 177 (10 deciles) | decile 4: 0.069 | decile 8: 0.036 |
