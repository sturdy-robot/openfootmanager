Cloud run board-pr4-scopes1: DONE

Setup: analysis only, so no apt, Rust or npm install was done (the job forbids harness and cargo runs). `pip install --user numpy scipy` worked. The analysis ran in a worktree at f920543125fe784740337b023191739e91a58d0c (branch feat/board-harness-fit); the session's own checkout (ae5e94e7) is not an descendant of it, and the result branch is cut from ae5e94e7.

1. Checkout of f920543: OK. fit-followed.txt has 72039 lines (68400 BOARD_FIT_MATCH, seeds 21-32); hold-followed.txt has 48039 lines (45600 BOARD_FIT_MATCH, seeds 33-40). Both are scope=followed.
2. `python3 scripts/board_fit.py scopes ../../../fit-followed.txt ../../../hold-followed.txt`: exit 0. Report verbatim:

```
SCOPES followed eng-d1: 2000 club-editions: engine 2000 (100.0%), scoreline 0 (0.0%), mixed 0 (0.0%); mechanism switches 0
SCOPES followed eng-d2: 2000 club-editions: engine 280 (14.0%), scoreline 1720 (86.0%), mixed 0 (0.0%); mechanism switches 0
SCOPES followed pt-d1: 2000 club-editions: engine 0 (0.0%), scoreline 2000 (100.0%), mixed 0 (0.0%); mechanism switches 0
```

3. Per-comp/mechanism counts of matches involving the user's club: NOT DETERMINABLE, skipped. The rows carry no user-club field. The suggested fallback (the club whose stint is "-" most often) does not work. "-" means no open board stint (open_stint() returns None for a managerless club). In seed 21 season 1, 7 clubs have "-", and the top club has only 3 matches. Which club has "-" varies from season to season (e.g. 4470723a 3 matches in S1, none in the top of S2), so it is not a stable single club.

Reading of the report: in the followed scope, eng-d1 is fully engine (the followed competition). eng-d2 is 14.0% engine and 86.0% scoreline, and pt-d1 is 100% scoreline. There were 0 mixed club-editions and 0 mechanism switches in any comp.
