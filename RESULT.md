Cloud run board-ovr: DONE

- Setup: apt libs installed (exit 0); Rust 1.95.0 (pinned) installed; npm ci not needed (cargo only).
- Step 1: checked out measure/club-ovr @ 91e55eb16be481f815435f78701a94a2311e225e; `git merge --no-edit upstream/develop` clean. HEAD = 9d5644a5493d5a0dc3e0adda439281dc83b69329.
- Step 2: `cargo clippy --locked -p season-harness --all-targets -- -D warnings`: exit 0, no findings, no fix commit. (ts-rs "failed to parse serde attribute" warnings from domain only.)
- Step 3: BOARD_SKIP_USER=1 BOARD_SEEDS=20 cargo test --release ... measure_board --ignored: exit 0, wall 680s incl. compile (test itself 464.92s). `the_board_by_squad_rank ... ok`, 1 passed, 0 failed. Run as a background task (foreground max is 10 min), timeout 2h. board-ovr.txt (15490466 bytes, untrimmed) committed at repo root.
- Line counts: BOARD_CLUB_SEASON 6000; BOARD_MATCH 189989.
- First 3 BOARD_CLUB_SEASON:
  1. seed 1 season 1 England First Division eng-d1 202a084b-e4b7-47d0-91eb-b154dcf20a43 reputation 862 decile 1 position 1 points 93 played 38 vs-fit +27.31 | strength 68.86 best11 79.09 squad 72.91 bench 72.00 staff 68.5 staffbest 71 finance 7504890 transfer 1125733 wage 344023 last 0
  2. seed 1 season 1 England First Division eng-d1 1568dc16-3bd2-47c5-85a1-83a019a9492d reputation 810 decile 2 position 2 points 80 played 38 vs-fit +20.03 | strength 65.87 best11 76.55 squad 71.48 bench 69.86 staff 71.0 staffbest 79 finance 5842128 transfer 847669 wage 384351 last 0
  3. seed 1 season 1 England First Division eng-d1 4db28b95-0d90-4b2e-abdd-a7fd22ae42c0 reputation 704 decile 2 position 3 points 70 played 38 vs-fit +21.69 | strength 65.47 best11 74.45 squad 66.78 bench 67.00 staff 72.5 staffbest 82 finance 4617971 transfer 692695 wage 303365 last 0
- First 3 BOARD_MATCH:
  1. seed 1 season 1 ar-d1-apertura home 0.00 away 0.00 score 2-2
  2. seed 1 season 1 ar-d1-apertura home 0.00 away 0.00 score 0-0
  3. seed 1 season 1 ar-d1-apertura home 0.00 away 0.00 score 2-2
- BOARD_FIT lines (board-ovr.txt:202302-202305):
  - header: league | club-seasons | ppg on reputation: slope per 100 reputation, residual ppg spread, R² | ppg on squad decile: slope per decile, residual ppg spread, R² | season points spread against the reputation fit | mean points between places 5 apart
  - England First Division | 2000 | +0.187, 0.374, 0.194 | -0.028, 0.409, 0.036 | 13.8 points over 38 games | 13.2
  - England Second Division | 2000 | +0.186, 0.361, 0.192 | -0.022, 0.397, 0.023 | 13.4 points over 38 games | 12.8
  - Portugal League | 2000 | +0.209, 0.331, 0.479 | -0.068, 0.415, 0.182 | 12.3 points over 38 games | 14.6
- RUN FAILED lines: none.
- Note: BOARD_MATCH home/away values are 0.00 in the first lines (ar-d1-apertura).
