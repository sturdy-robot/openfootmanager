"""Tables from the rows of `tests/measure_youth_free_agents.rs` (#1694), measurement only.

  youth_free_agents.py NAME=FOLDER [NAME=FOLDER ...]

One column per run, so the seeds of a tree stand side by side. A folder may hold `run.log` (the
run's output) for the world shares as the settled-distribution gate prints them. Standard library
only; run with `python3 -I`.

A season is what lies between two rollovers, and the user's league decides when that is (April in
the shipped world). A contract that ends on 30 June therefore ends early in the next season: he has
waited about 290 days at the first season end, 655 at the second and 1,020 at the third. So "two
playing seasons without a club" is counted as over 600 days, and "two years" as over 730.
"""

import csv
import json
import os
import re
import sys
from collections import Counter, defaultdict
from datetime import date

S, A, B = 81, 77, 70
WONDERKID_AGE, WONDERKID_ROOM = 20, 14
GROUP_AIM = (3, 5, 5, 3)
GROUP_FLOOR = (2, 4, 4, 2)
AIM, FLOOR = 18, 15
AGES = (("under 18", 0, 17), ("18-21", 18, 21), ("22-25", 22, 25), ("26-29", 26, 29), ("30-32", 30, 32), ("33+", 33, 99))
TIERS = ("S", "A", "B", "rest")
SPANS = ((1, 5), (6, 10), (11, 15), (16, 20))


def tier(rating):
    return "S" if rating >= S else "A" if rating >= A else "B" if rating >= B else "rest"


def kind(ovr, pot):
    """The three sorts of player the rules tell apart."""
    return "rated A+" if ovr >= A else "potential A+" if pot >= A else "low"


def day(text):
    return date(int(text[:4]), int(text[5:7]), int(text[8:10]))


def age_on(born, on):
    return on.year - born.year - ((on.month, on.day) < (born.month, born.day))


def share(part, whole):
    return f"{100 * part / whole:.1f}%" if whole else "-"


def rank(values, at):
    values = sorted(values)
    return values[round((len(values) - 1) * at)] if values else None


def show(value):
    if value is None:
        return "-"
    if isinstance(value, float):
        return f"{value:.1f}"
    return f"{value:,}" if isinstance(value, int) else str(value)


def mean(values):
    values = list(values)
    return sum(values) / len(values) if values else None


def thirds_of(rows):
    ranked = sorted(rows, key=lambda r: (r["reputation"], r["club"]))
    return {r["club"]: i * 3 // len(ranked) for i, r in enumerate(ranked)}


class Run:
    def __init__(self, folder):
        path = lambda name: os.path.join(folder, name)
        self.world = {}
        self.seconds = {}
        self.rules = "none"
        if os.path.exists(path("run.log")):
            for line in open(path("run.log"), errors="replace"):
                if line.startswith("WORLD "):
                    row = dict(re.findall(r"(\w+)=(\S+)", line))
                    self.world[int(row["season"])] = row
                elif line.startswith("RULES "):
                    self.rules = " ".join(f"{k}={v}" for k, v in re.findall(r"(\w+): (\d+)", line) if v != "0") or "all off"
                elif line.startswith("TIME "):
                    row = dict(re.findall(r"(\w+)=(\S+)", line))
                    self.seconds[int(row["season"])] = float(row["seconds"])
        self.players = {}
        for r in csv.DictReader(open(path("players.csv"))):
            self.players[int(r["pid"])] = (day(r["born"]), int(r["grp"]), r["nation"], r["first_seen"], int(r["owner"]), r["role"], int(r["ovr"]), int(r["pot"]))
        self.opening = min(p[3] for p in self.players.values())
        self.census = defaultdict(dict)
        for r in csv.reader(open(path("census.csv"))):
            if r[0] == "season":
                continue
            self.census[int(r[0]), r[1]][int(r[2])] = (int(r[3]), int(r[4]), int(r[5]), int(r[6]), r[7], int(r[8]), r[9], int(r[10]))
        self.seasons = max(s for s, _ in self.census)
        self.moves = [
            (int(r["season"]), r["date"], int(r["pid"]), r["what"], int(r["from_owner"]), int(r["from_registered"]), r["from_role"],
             int(r["to_owner"]), int(r["to_registered"]), r["to_role"], int(r["ovr"]), int(r["pot"]))
            for r in csv.DictReader(open(path("moves.csv")))
        ]
        self.events = [json.loads(line) for line in open(path("events.jsonl"))]
        self.prospects = [json.loads(line) for line in open(path("prospects.jsonl"))]
        self.clubs = defaultdict(list)
        for r in csv.DictReader(open(path("clubs.csv"))):
            row = {k: (v if k == "group" else int(v)) for k, v in r.items()}
            self.clubs[row["season"]].append(row)
        self.user = next(r["club"] for r in self.clubs[0] if r["user"])
        self.floor = list(csv.DictReader(open(path("floor.csv"))))
        self.ends = {0: day(self.opening)}
        for p in self.prospects:
            if p["when"] == "end":
                self.ends[p["s"]] = day(p["on"])
        for s in range(self.seasons + 1):
            if s not in self.ends:
                self.ends[s] = day(max(m[1] for m in self.moves if m[0] == s))
        # Youngsters another club took in their last academy season: released and signed at once.
        self.picked = {(e["pid"], e["date"]): e for e in self.events if e["t"] == "Picked"}
        self.build_spells()
        self.build_origins()

    def after(self, s):
        return self.census[s, "after"]

    def age(self, pid, s):
        return age_on(self.players[pid][0], self.ends[s])

    def build_origins(self):
        self.origin = {}
        for pid, (_, _, _, seen, owner, role, _, _) in self.players.items():
            if seen == self.opening and pid in self.after(0):
                self.origin[pid] = "opening academy" if owner and role == "Y" else "opening senior" if owner else "opening free agent"
            else:
                self.origin[pid] = "intake" if owner else "national top-up"
        # How each youngster first became a senior.
        self.rise = {}
        for e in self.events:
            if (e["t"] == "Graduated") or (e["t"] == "Gap" and e["how"] == "promoted"):
                self.rise.setdefault(e["got"]["pid"], e)

    def build_spells(self):
        """Every stay without a club, in order: who, when and why it began, when and how it ended."""
        self.spells = []
        self.trouble = Counter()
        current = {}

        def begin(pid, s, on, why, ovr, pot, event=None):
            if pid in current:
                self.trouble["began twice"] += 1
                return
            current[pid] = dict(pid=pid, s=s, on=on, why=why, ovr=ovr, pot=pot, event=event, end=None, end_s=None, how="still free")
            self.spells.append(current[pid])

        def finish(pid, s, on, how):
            spell = current.pop(pid, None)
            if spell is None:
                self.trouble[f"{how} without being free"] += 1
                return
            spell.update(end=on, end_s=s, how=how)

        for pid, row in self.after(0).items():
            if row[2] == 0 and row[3] == 0:
                begin(pid, 0, self.opening, "opening", row[0], row[1])
        # National top-ups are made during the day or the rollover; no event names them.
        made = defaultdict(list)
        for m in self.moves:
            if m[3] == "new" and m[7] == 0 and m[8] == 0:
                made[m[0]].append(m)
        by_season = defaultdict(list)
        for e in self.events:
            by_season[e["s"]].append(e)
        for s in range(1, self.seasons + 1):
            for m in made[s]:
                begin(m[2], s, m[1], "national top-up", m[10], m[11])
            for e in by_season[s]:
                if e["t"] == "Released":
                    begin(e["pid"], s, e["date"], "released", e["ovr"], e["pot"], e)
                elif e["t"] == "Gap" and e["how"] == "signed":
                    finish(e["got"]["pid"], s, e["date"], "signed")
                elif e["t"] == "Retired" and e["club"] is None:
                    finish(e["pid"], s, e["date"], "retired")
        self.spells_of = defaultdict(list)
        for x in self.spells:
            self.spells_of[x["pid"]].append(x)
        self.checks = []
        for s in range(self.seasons + 1):
            free = {pid for pid, row in self.after(s).items() if row[2] == 0 and row[3] == 0}
            said = {x["pid"] for x in self.spells if x["s"] <= s and (x["end_s"] is None or x["end_s"] > s)}
            self.checks.append((s, len(free), len(said), len(free ^ said)))

    def free_at(self, s):
        return [x for x in self.spells if x["s"] <= s and (x["end_s"] is None or x["end_s"] > s)]


RUNS = {}


def table(title, rows, note=""):
    """`rows` is a list of (label, value of a run)."""
    print(f"\n**{title}**" + (f"  \n{note}" if note else "") + "\n")
    print("| |" + "|".join(RUNS) + "|")
    print("|-|" + "-|" * len(RUNS))
    for label, value in rows:
        cells = []
        for run in RUNS.values():
            try:
                cells.append(show(value(run)))
            except (KeyError, ZeroDivisionError, IndexError, TypeError, ValueError):
                cells.append("-")
        print(f"|{label}|" + "|".join(cells) + "|")


def last():
    return min(run.seasons for run in RUNS.values())


def checkpoints():
    return [s for s in (0, 1, 2, 3, 5, 10, 15, 20) if s <= last()]


def spans():
    return [(a, min(b, last())) for a, b in SPANS if a <= last()]


def cached(function):
    store = {}

    def call(run, *args):
        key = (id(run), *args)
        if key not in store:
            store[key] = function(run, *args)
        return store[key]

    return call


# --- checks -----------------------------------------------------------------


def checks():
    print("\n## Checks")
    table(
        "The sums",
        [
            ("seasons played", lambda r: r.seasons),
            ("season ends where the pool by events differs from the census", lambda r: sum(1 for c in r.checks if c[3])),
            ("players that differ, all season ends", lambda r: sum(c[3] for c in r.checks)),
            ("other trouble", lambda r: json.dumps(dict(r.trouble)) if r.trouble else "none"),
        ],
        "The pool at a season end = the last end + released + made for national teams - signed - retired, player by player.",
    )
    for a, b in spans():
        inside = lambda x, key: x[key] is not None and a <= x[key] <= b
        table(
            f"The pool, seasons {a}-{b}, a season",
            [
                ("released into it", lambda r: sum(1 for x in r.spells if x["why"] == "released" and inside(x, "s")) / (b - a + 1)),
                ("made for national teams", lambda r: sum(1 for x in r.spells if x["why"] == "national top-up" and inside(x, "s")) / (b - a + 1)),
                ("signed out of it", lambda r: sum(1 for x in r.spells if x["how"] == "signed" and inside(x, "end_s")) / (b - a + 1)),
                ("of those, on the day they were released", lambda r: sum(1 for x in r.spells if x["how"] == "signed" and inside(x, "end_s") and x["on"] == x["end"]) / (b - a + 1)),
                ("retired in it", lambda r: sum(1 for x in r.spells if x["how"] == "retired" and inside(x, "end_s")) / (b - a + 1)),
                ("size at the end", lambda r: r.checks[b][1]),
            ],
        )


# --- A ------------------------------------------------------------------------

WHYS = ("not wanted", "wage rule", "he said no", "never reviewed")


def why_released(e):
    review = e["review"]
    if review is None:
        return "never reviewed"
    return {"not_wanted": "not wanted", "wage_refused": "wage rule", "he_refused": "he said no"}.get(review["last"], "never reviewed")


def path_of(run, e):
    if e["youth"]:
        return "still in the academy"
    rise = run.rise.get(e["pid"])
    if rise is None:
        return "senior from the start"
    if rise["t"] == "Graduated":
        return "grew out of the academy at 22"
    return "promoted to fill a gap"


@cached
def released(run, a, b):
    return [(e, path_of(run, e), why_released(e)) for e in run.events if e["t"] == "Released" and a <= e["s"] <= b and e["club"] != run.user and (e["pid"], e["date"]) not in run.picked]


def section_a():
    print("\n## A. Who loses his club, and why (AI clubs)")
    for a, b in spans():
        years = b - a + 1
        rows = [("all, a season", lambda r: len(released(r, a, b)) / years)]
        rows += [(f"why: {w}", lambda r, w=w: share(sum(1 for x in released(r, a, b) if x[2] == w), len(released(r, a, b)))) for w in WHYS]
        paths = ("still in the academy", "grew out of the academy at 22", "promoted to fill a gap", "senior from the start")
        for p in paths:
            rows.append((f"from: {p}, a season", lambda r, p=p: sum(1 for x in released(r, a, b) if x[1] == p) / years))
            rows.append((f"  of them refused by the wage rule", lambda r, p=p: share(sum(1 for x in released(r, a, b) if x[1] == p and x[2] == "wage rule"), sum(1 for x in released(r, a, b) if x[1] == p))))
        for k in ("rated A+", "potential A+", "low"):
            pick = lambda r, k=k: [x for x in released(r, a, b) if kind(x[0]["ovr"], x[0]["pot"]) == k]
            rows.append((f"{k}, a season", lambda r, pick=pick: len(pick(r)) / years))
            for w in WHYS[:2]:
                rows.append((f"  {w}", lambda r, pick=pick, w=w: share(sum(1 for x in pick(r) if x[2] == w), len(pick(r)))))
        for name, low, high in AGES:
            rows.append((f"aged {name}, a season", lambda r, low=low, high=high: sum(1 for x in released(r, a, b) if low <= x[0]["age"] <= high) / years))
        for t in TIERS:
            rows.append((f"tier {t}, a season", lambda r, t=t: sum(1 for x in released(r, a, b) if tier(x[0]["ovr"]) == t) / years))
        rows.append(("terminated, not run out, a season", lambda r: sum(1 for x in released(r, a, b) if x[0]["reason"] != "expired") / years))
        table(f"Seasons {a}-{b}", rows)
    a, b = 1, last()
    refused = lambda r: [x[0] for x in released(r, a, b) if x[2] == "wage rule"]
    renewed = lambda r: [e for e in r.events if e["t"] == "Renewed"]
    table(
        "The players the wage rule refused, all seasons",
        [
            ("median wage he had", lambda r: rank([e["review"]["wage"] for e in refused(r)], 0.5)),
            ("median wage he asked", lambda r: rank([e["review"]["ask"] for e in refused(r)], 0.5)),
            ("median raise asked, times his wage", lambda r: f"{rank([e['review']['ask'] / max(1, e['review']['wage']) for e in refused(r)], 0.5):.2f}"),
            ("his club was already over 110% of its budget", lambda r: share(sum(1 for e in refused(r) if e["review"]["bill"] > e["review"]["budget"] * 1.1), len(refused(r)))),
            ("median age", lambda r: rank([e["age"] for e in refused(r)], 0.5)),
            ("median rating", lambda r: rank([e["ovr"] for e in refused(r)], 0.5)),
            ("contracts renewed, a season", lambda r: len(renewed(r)) / b),
        ],
    )


# --- B ------------------------------------------------------------------------


@cached
def gaps(run, a, b):
    return [e for e in run.events if e["t"] == "Gap" and e["place"] != "search" and a <= e["s"] <= b and e["club"] != run.user]


def section_b():
    print("\n## B. The places AI clubs fill, and who was passed over")
    for a, b in spans():
        years = b - a + 1
        of = lambda r, how: [e for e in gaps(r, a, b) if e["how"] == how]
        filled = lambda r: of(r, "promoted") + of(r, "signed")
        promoted = lambda r: of(r, "promoted")
        rows = [
            ("places filled, a season", lambda r: len(filled(r)) / years),
            ("by the club's own youngster", lambda r: share(len(promoted(r)), len(filled(r)))),
            ("by a free agent", lambda r: share(len(of(r, "signed")), len(filled(r)))),
        ]
        for place in ("weekly", "rollover", "floor"):
            rows.append((f"filled at: {place}", lambda r, place=place: share(sum(1 for e in filled(r) if e["place"] == place), len(filled(r)))))
        rows += [
            ("youngster promoted: mean rating", lambda r: mean(e["got"]["ovr"] for e in promoted(r))),
            ("  mean potential", lambda r: mean(e["got"]["pot"] for e in promoted(r))),
            ("  mean age", lambda r: mean(e["got"]["age"] for e in promoted(r))),
            ("  best free agent then: mean rating", lambda r: mean(e["best"]["ovr"] for e in promoted(r) if e["best"])),
            ("  best one the club could pay: mean rating", lambda r: mean(e["affordable"]["ovr"] for e in promoted(r) if e["affordable"])),
            ("  a better rated free agent was there", lambda r: share(sum(1 for e in promoted(r) if e["better"]), len(promoted(r)))),
            ("  and the wage rule allowed one", lambda r: share(sum(1 for e in promoted(r) if e["better_affordable"]), len(promoted(r)))),
            ("  the club could pay no free agent at all", lambda r: share(sum(1 for e in promoted(r) if not e["affordable"]), len(promoted(r)))),
            ("  the youngster had more potential than the best one it could pay", lambda r: share(sum(1 for e in promoted(r) if e["affordable"] and e["got"]["pot"] > e["affordable"]["pot"]), sum(1 for e in promoted(r) if e["affordable"]))),
            ("free agent signed: mean rating", lambda r: mean(e["got"]["ovr"] for e in of(r, "signed"))),
            ("  mean age", lambda r: mean(e["got"]["age"] for e in of(r, "signed"))),
            ("  he was the best there was", lambda r: share(sum(1 for e in of(r, "signed") if e["best"]["pid"] == e["got"]["pid"]), len(of(r, "signed")))),
            ("  only because the squad was at its floor", lambda r: share(sum(1 for e in of(r, "signed") if e["affordable"]["wage_rule"] == "waived"), len(of(r, "signed")))),
            ("the best free agent, over all places looked at: never looked at, youngster first", lambda r: share(len(promoted(r)), len(gaps(r, a, b)))),
            ("  of them, the wage rule would have refused him too", lambda r: share(sum(1 for e in promoted(r) if e["best"] and e["best"]["wage_rule"] == "refused"), len(promoted(r)))),
            ("  refused by the wage rule, another signed", lambda r: share(sum(1 for e in of(r, "signed") if e["best"]["pid"] != e["got"]["pid"]), len(gaps(r, a, b)))),
            ("  refused by the wage rule, nobody signed", lambda r: share(sum(1 for e in of(r, "nobody") if e["free"]), len(gaps(r, a, b)))),
            ("  signed", lambda r: share(sum(1 for e in of(r, "signed") if e["best"]["pid"] == e["got"]["pid"]), len(gaps(r, a, b)))),
            ("  there was no free agent", lambda r: share(sum(1 for e in of(r, "nobody") if not e["free"]), len(gaps(r, a, b)))),
            ("places where the best free agent was rated A+, a season", lambda r: sum(1 for e in gaps(r, a, b) if e["best"] and e["best"]["ovr"] >= A) / years),
            ("  a youngster got it, the club could have paid the A-tier player", lambda r: share(sum(1 for e in promoted(r) if e["best"] and e["best"]["ovr"] >= A and e["best"]["wage_rule"] != "refused"), sum(1 for e in gaps(r, a, b) if e["best"] and e["best"]["ovr"] >= A))),
            ("  a youngster got it, the wage rule would have refused him", lambda r: share(sum(1 for e in promoted(r) if e["best"] and e["best"]["ovr"] >= A and e["best"]["wage_rule"] == "refused"), sum(1 for e in gaps(r, a, b) if e["best"] and e["best"]["ovr"] >= A))),
            ("  he was signed", lambda r: share(sum(1 for e in of(r, "signed") if e["best"]["ovr"] >= A and e["got"]["pid"] == e["best"]["pid"]), sum(1 for e in gaps(r, a, b) if e["best"] and e["best"]["ovr"] >= A))),
            ("  the wage rule refused him", lambda r: share(sum(1 for e in of(r, "signed") + of(r, "nobody") if e["best"] and e["best"]["ovr"] >= A and e["best"]["wage_rule"] == "refused"), sum(1 for e in gaps(r, a, b) if e["best"] and e["best"]["ovr"] >= A))),
            ("searches that found nobody, a season (a club asks again each week)", lambda r: sum(e["times"] for e in r.events if e["t"] == "Repeats" and a <= e["s"] <= b and e["club"] != r.user) / years),
            ("  clubs and groups they come from, a season", lambda r: sum(1 for e in r.events if e["t"] == "Repeats" and a <= e["s"] <= b and e["club"] != r.user) / years),
            ("players bought from another club, a season", lambda r: sum(1 for m in r.moves if a <= m[0] <= b and m[3] == "moved" and m[4] and m[7] and m[4] != m[7]) / years),
        ]
        table(f"Seasons {a}-{b}", rows)


# --- C ------------------------------------------------------------------------


@cached
def stays(run):
    """Every stay of a player who was A tier, by rating or potential, at some point of it."""
    best = {}
    for p in run.prospects:
        key = p["pid"]
        best.setdefault(key, []).append((p["s"], p["on"], p["ovr"], p["pot"]))
    found = []
    for x in run.spells:
        seen = [(o, p) for s, on, o, p in best.get(x["pid"], []) if x["on"] <= on and (x["end"] is None or on <= x["end"])]
        seen.append((x["ovr"], x["pot"]))
        k = "rated A+" if max(o for o, _ in seen) >= A else "potential A+" if max(p for _, p in seen) >= A else None
        if k:
            end = day(x["end"]) if x["end"] else run.ends[run.seasons]
            found.append((x, k, (end - day(x["on"])).days))
    return found


@cached
def ends_view(run, s, k):
    rows = [p for p in run.prospects if p["when"] == "end" and p["s"] == s]
    return [p for p in rows if kind(p["ovr"], p["pot"]) == k]


@cached
def months_view(run, a, b, k):
    return [p for p in run.prospects if p["when"] == "month" and a <= p["s"] <= b and kind(p["ovr"], p["pot"]) == k]


def section_c():
    print("\n## C. The A-tier free agents")
    for k in ("rated A+", "potential A+"):
        for why in ("opening", "later"):
            of = lambda r, why=why, k=k: [x for x in stays(r) if x[1] == k and (x[0]["why"] == "opening") == (why == "opening")]
            rows = [("stays without a club", lambda r: len(of(r)))]
            if why == "later":
                rows += [
                    ("released by a club", lambda r: sum(1 for x in of(r) if x[0]["why"] == "released")),
                    ("made for a national team", lambda r: sum(1 for x in of(r) if x[0]["why"] == "national top-up")),
                ]
            rows += [(f"left: {how}", lambda r, how=how: share(sum(1 for x in of(r) if x[0]["how"] == how), len(of(r)))) for how in ("signed", "retired", "still free")]
            rows += [
                ("days free, median", lambda r: rank([x[2] for x in of(r)], 0.5)),
                ("days free, 90th percentile", lambda r: rank([x[2] for x in of(r)], 0.9)),
                ("free longer than a year", lambda r: share(sum(1 for x in of(r) if x[2] > 365), len(of(r)))),
                ("days free before signing, median", lambda r: rank([x[2] for x in of(r) if x[0]["how"] == "signed"], 0.5)),
            ]
            table(f"{k}, {'free at the opening' if why == 'opening' else 'free since'}", rows)
    for k in ("rated A+", "potential A+"):
        for a, b in spans():
            of = lambda r, k=k, a=a, b=b: months_view(r, a, b, k)
            all_clubs = lambda key: (lambda r: mean(sum(p[key]) for p in of(r)))
            rows = [
                ("free on a first of the month, mean", lambda r: len(of(r)) / max(1, len({p["on"] for p in r.prospects if p["when"] == "month" and a <= p["s"] <= b}))),
                ("clubs he would improve, mean of 439", all_clubs("improves")),
                ("  of them can pay what he asks", all_clubs("improves_can_pay")),
                ("  or could if their weakest left the bill", all_clubs("improves_can_swap")),
                ("  could pay 500", all_clubs("improves_can_pay_minimum")),
                ("no club he would improve can pay him", lambda r: share(sum(1 for p in of(r) if sum(p["improves"]) and not sum(p["improves_can_pay"])), len(of(r)))),
                ("he would improve no club", lambda r: share(sum(1 for p in of(r) if not sum(p["improves"])), len(of(r)))),
            ]
            for i, name in enumerate(("lowest", "middle", "highest")):
                rows.append((f"clubs he improves and can pay him, {name} third by reputation", lambda r, i=i: mean(p["improves_can_pay"][i] for p in of(r))))
            rows += [
                ("median wage he asks", lambda r: rank([p["ask"] for p in of(r)], 0.5)),
                ("median mean wage at the clubs he improves", lambda r: rank([p["club_mean_wage"] for p in of(r) if sum(p["improves"])], 0.5)),
                ("median wage of their weakest in his group", lambda r: rank([p["weakest_wage"] for p in of(r) if sum(p["improves"])], 0.5)),
                ("median room under their wage limit", lambda r: rank([p["room"] for p in of(r) if sum(p["improves"])], 0.5)),
            ]
            table(f"{k}: the market on the first of each month, seasons {a}-{b}", rows)
        rows = []
        for s in checkpoints():
            rows.append((f"season {s}: free", lambda r, s=s, k=k: len(ends_view(r, s, k))))
            rows.append((f"  clubs he would improve / that can pay him, mean", lambda r, s=s, k=k: f"{mean(sum(p['improves']) for p in ends_view(r, s, k)):.0f} / {mean(sum(p['improves_can_pay']) for p in ends_view(r, s, k)):.0f}"))
        table(f"{k}: at each season end", rows)


# --- D ------------------------------------------------------------------------


@cached
def risen(run, a, b, how):
    found = []
    for e in run.rise.values():
        if not a <= e["s"] <= b or e["club"] == run.user:
            continue
        if (e["t"] == "Graduated") == (how == "at 22"):
            found.append(e)
    return found


def five_on(run, events):
    """(rating then, rating five seasons later or None when he has left the world, has a club)."""
    found = []
    for e in events:
        if e["s"] + 5 > run.seasons:
            continue
        row = run.after(e["s"] + 5).get(e["got"]["pid"])
        found.append((e["got"]["ovr"], row[0] if row else None, bool(row and row[2])))
    return found


@cached
def turned_21(run, a, b):
    """Youngsters of the academies at the first season end after their 21st birthday."""
    found = []
    for s in range(a, b + 1):
        before, now = run.ends[s - 1], run.ends[s]
        for pid, row in run.after(s).items():
            if run.origin[pid] not in ("intake", "opening academy"):
                continue
            born = run.players[pid][0]
            if age_on(born, now) < 21 or age_on(born, before) >= 21:
                continue
            first_club = run.players[pid][4]
            rise = run.rise.get(pid)
            if row[4] == "Y" and row[2] == first_club:
                state = "nobody picked him"
            elif row[2] and row[2] != first_club:
                state = "another club has him"
            elif row[2]:
                state = "his club promoted him"
            else:
                state = "no club"
            found.append((kind(row[0], row[1]), state, row[0], row[1], pid, rise, s))
    return found


def section_d():
    print("\n## D. The youngsters")
    for a, b in spans():
        years = b - a + 1
        for how in ("for a gap", "at 22"):
            of = lambda r, how=how: risen(r, a, b, how)
            rows = [
                ("a season", lambda r: len(of(r)) / years),
                ("mean age", lambda r: mean(e["got"]["age"] for e in of(r))),
                ("mean rating then", lambda r: mean(e["got"]["ovr"] for e in of(r))),
                ("mean potential then", lambda r: mean(e["got"]["pot"] for e in of(r))),
                ("rated A+", lambda r: share(sum(1 for e in of(r) if e["got"]["ovr"] >= A), len(of(r)))),
                ("rated A+ or potential A+", lambda r: share(sum(1 for e in of(r) if max(e["got"]["ovr"], e["got"]["pot"]) >= A), len(of(r)))),
                ("a better rated free agent was there", lambda r: share(sum(1 for e in of(r) if e["better"]), len(of(r)))),
                ("and the wage rule allowed one", lambda r: share(sum(1 for e in of(r) if e["better_affordable"]), len(of(r)))),
                ("mean rating five seasons later", lambda r: mean(x[1] for x in five_on(r, of(r)) if x[1] is not None)),
                ("without a club five seasons later", lambda r: share(sum(1 for x in five_on(r, of(r)) if not x[2]), len(five_on(r, of(r))))),
            ]
            table(f"Became a senior {how}, seasons {a}-{b}", rows)
        of = lambda r: turned_21(r, a, b)
        a_tier = lambda r: [x for x in of(r) if x[0] != "low"]
        low = lambda r: [x for x in of(r) if x[0] == "low"]
        states = ("his club promoted him", "another club has him", "nobody picked him", "no club")
        rows = [
            ("youngsters, a season", lambda r: len(of(r)) / years),
            ("rated A+", lambda r: share(sum(1 for x in of(r) if x[0] == "rated A+"), len(of(r)))),
            ("potential A+ only", lambda r: share(sum(1 for x in of(r) if x[0] == "potential A+"), len(of(r)))),
        ]
        rows += [(f"A tier by either: {st}", lambda r, st=st: share(sum(1 for x in a_tier(r) if x[1] == st), len(a_tier(r)))) for st in states]
        rows += [(f"the others: {st}", lambda r, st=st: share(sum(1 for x in low(r) if x[1] == st), len(low(r)))) for st in states]
        rows += [
            ("the others nobody picked, a season (the rule drops them)", lambda r: sum(1 for x in low(r) if x[1] == "nobody picked him") / years),
            ("  their mean rating", lambda r: mean(x[2] for x in low(r) if x[1] == "nobody picked him")),
            ("  their mean potential", lambda r: mean(x[3] for x in low(r) if x[1] == "nobody picked him")),
        ]
        table(f"At the first season end after turning 21, seasons {a}-{b}", rows)


# --- E ------------------------------------------------------------------------


def seniors_of(run, s):
    clubs = defaultdict(set)
    for pid, row in run.after(s).items():
        if row[3] and row[4] == "S":
            clubs[row[3]].add(pid)
    return clubs


@cached
def turnover(run, a, b):
    """For each AI club and season: who left its senior squad, who came and how, what it lacked."""
    how_came = defaultdict(dict)
    for e in run.events:
        if e["t"] == "Graduated":
            how_came[e["s"]][e["got"]["pid"], e["club"]] = "at 22, A tier" if max(e["got"]["ovr"], e["got"]["pot"]) >= A else "at 22, others"
        elif e["t"] == "Gap" and e["how"] == "promoted":
            how_came[e["s"]][e["got"]["pid"], e["club"]] = "promoted"
        elif e["t"] == "Gap" and e["how"] == "signed":
            how_came[e["s"]][e["got"]["pid"], e["club"]] = "free agent"
    lost = defaultdict(set)
    retired = defaultdict(set)
    for e in run.events:
        if e["t"] == "Released":
            lost[e["s"]].add(e["pid"])
        elif e["t"] == "Retired":
            retired[e["s"]].add(e["pid"])
    rows = []
    for s in range(a, b + 1):
        before, now = seniors_of(run, s - 1), seniors_of(run, s)
        thirds = thirds_of([r for r in run.clubs[s - 1] if not r["user"]])
        for club, third in thirds.items():
            had, has = before[club], now[club]
            left, came = had - has, has - had
            why = Counter("retired" if p in retired[s] else "released" if p in lost[s] else "sold or on loan" for p in left)
            source = Counter(how_came[s].get((p, club), "bought or on loan") for p in came)
            stay = Counter(run.players[p][1] for p in had & has)
            lacks = [max(0, aim - stay[g]) for g, aim in enumerate(GROUP_AIM)]
            need = sum(lacks) + max(0, AIM - (len(had & has) + sum(lacks)))
            kept = has - {p for p in came if source and how_came[s].get((p, club)) == "at 22, others"}
            # Everyone the rule would have dropped at 21, whenever he came.
            never = {p for p in has if (e := run.rise.get(p)) and e["t"] == "Graduated" and max(e["got"]["ovr"], e["got"]["pot"]) < A}
            groups = Counter(run.players[p][1] for p in has - never)
            short = len(has - never) < FLOOR or any(groups[g] < GROUP_FLOOR[g] for g in range(4))
            under_aim = len(has - never) < AIM or any(groups[g] < GROUP_AIM[g] for g in range(4))
            rows.append(dict(s=s, club=club, third=third, had=len(had), has=len(has), left=len(left), came=len(came), why=why, source=source, need=need, never=len(never), short=short, under_aim=under_aim, kept=len(kept)))
    return rows


def section_e():
    print("\n## E. How many new seniors a club needs")
    for a, b in spans():
        years = b - a + 1
        of = lambda r, third=None: [x for x in turnover(r, a, b) if third is None or x["third"] == third]
        rows = []
        for name, third in (("all clubs", None), ("lowest third by reputation", 0), ("middle third", 1), ("highest third", 2)):
            for what, key in (("seniors who left in a season", "left"), ("new seniors needed for its squad plan (18, one over the minimum per group)", "need"), ("seniors", "has")):
                rows.append((f"{name}: {what}, 10th / median / 90th", lambda r, key=key, third=third: " / ".join(str(rank([x[key] for x in of(r, third)], q)) for q in (0.1, 0.5, 0.9))))
        for w in ("released", "sold or on loan", "retired"):
            rows.append((f"left: {w}, mean a club a season", lambda r, w=w: f"{mean(x['why'][w] for x in of(r)):.2f}"))
        for w in ("promoted", "at 22, A tier", "at 22, others", "free agent", "bought or on loan"):
            rows.append((f"came: {w}, mean a club a season", lambda r, w=w: f"{mean(x['source'][w] for x in of(r)):.2f}"))
        table(f"Seasons {a}-{b}", rows)
    rows = []
    for s in [c for c in checkpoints() if c]:
        at = lambda r, s=s: [x for x in turnover(r, 1, last()) if x["s"] == s]
        rows += [
            (f"season {s}: seniors of clubs who came at 22 without A tier", lambda r, at=at: share(sum(x["never"] for x in at(r)), sum(x["has"] for x in at(r)))),
            ("  clubs under the squad floor without them", lambda r, at=at: share(sum(x["short"] for x in at(r)), len(at(r)))),
            ("  clubs under their squad plan without them", lambda r, at=at: share(sum(x["under_aim"] for x in at(r)), len(at(r)))),
        ]
    table("If the youngsters the rule drops had never come, and nobody had taken their places", rows, "A static count: it takes them out of today's squads and lets no club answer.")


# --- F ------------------------------------------------------------------------


def full_seasons(x, s):
    return s - x["s"]


def section_f():
    print("\n## F. With and without a club")
    rows = []
    for s in checkpoints():
        rows += [
            (f"season {s}: players", lambda r, s=s: len(r.after(s))),
            ("  with a club", lambda r, s=s: sum(1 for x in r.after(s).values() if x[2])),
            ("  without", lambda r, s=s: r.checks[s][1]),
            ("  without for more than 365 days", lambda r, s=s: sum(1 for x in r.free_at(s) if (r.ends[s] - day(x["on"])).days > 365)),
            ("  without for two playing seasons (over 600 days)", lambda r, s=s: sum(1 for x in r.free_at(s) if (r.ends[s] - day(x["on"])).days > 600)),
            ("  without for more than 730 days", lambda r, s=s: sum(1 for x in r.free_at(s) if (r.ends[s] - day(x["on"])).days > 730)),
            ("  without: released by a club", lambda r, s=s: sum(1 for x in r.free_at(s) if x["why"] == "released")),
            ("  without: since the opening", lambda r, s=s: sum(1 for x in r.free_at(s) if x["why"] == "opening")),
            ("  without: made for a national team", lambda r, s=s: sum(1 for x in r.free_at(s) if x["why"] == "national top-up")),
        ]
    table("At each season end", rows)

    def low_and_long(r, s, days):
        found = []
        for x in r.free_at(s):
            row = r.after(s).get(x["pid"])
            if row and kind(row[0], row[1]) == "low" and (r.ends[s] - day(x["on"])).days > days:
                found.append((x, row))
        return found

    rows = []
    for s in [c for c in checkpoints() if c]:
        rows += [
            (f"season {s}: low rating and potential, over 730 days", lambda r, s=s: len(low_and_long(r, s, 730))),
            ("  the same, over 600 days", lambda r, s=s: len(low_and_long(r, s, 600))),
            ("  of them B by rating", lambda r, s=s: sum(1 for _, row in low_and_long(r, s, 730) if row[0] >= B)),
            ("  of them national top-ups", lambda r, s=s: sum(1 for x, _ in low_and_long(r, s, 730) if x["why"] == "national top-up")),
            ("  low, between 365 and 730 days (next season's)", lambda r, s=s: len(low_and_long(r, s, 365)) - len(low_and_long(r, s, 730))),
        ]
    table("The first wave: who would retire if the two-season rule began at this season end", rows)
    for s, (state, test) in ((s, x) for s in checkpoints() if s in (0, 5, 10, last()) for x in (("with a club", lambda row: row[2] != 0), ("without a club", lambda row: row[2] == 0))):
        rows = []
        for name, low, high in AGES:
            for t in TIERS:
                rows.append((f"{name}, {t}", lambda r, low=low, high=high, t=t: sum(1 for pid, row in r.after(s).items() if test(row) and low <= r.age(pid, s) <= high and tier(row[0]) == t)))
        table(f"Season {s}, {state}, by age and tier of rating", rows)

    def academy(r, s, key):
        return [c[key] for c in r.clubs[s]]

    rows = []
    for s in checkpoints():
        rows += [
            (f"season {s}: academy players in all", lambda r, s=s: sum(academy(r, s, "academy"))),
            ("  a club, 10th / median / 90th / most", lambda r, s=s: " / ".join(str(rank(academy(r, s, "academy"), q)) for q in (0.1, 0.5, 0.9, 1))),
            ("  their wages a week, median club", lambda r, s=s: rank(academy(r, s, "academy_wages"), 0.5)),
            ("  their share of all wages", lambda r, s=s: share(sum(academy(r, s, "academy_wages")), sum(academy(r, s, "bill")))),
        ]
    table("Academies", rows)
    rows = []
    for a, b in spans():
        came = lambda r, a=a, b=b: [m for m in r.moves if m[3] == "new" and m[9] == "Y" and a <= m[0] <= b]
        rows += [
            (f"seasons {a}-{b}: youngsters who join, a season", lambda r, came=came, a=a, b=b: len(came(r)) / (b - a + 1)),
            ("  mean age when they join", lambda r, came=came: mean((day(m[1]) - r.players[m[2]][0]).days / 365.25 for m in came(r))),
            ("  A tier by potential when they join", lambda r, came=came: share(sum(1 for m in came(r) if m[11] >= A), len(came(r)))),
            ("  years in the academy of those who leave it as seniors, mean", lambda r, a=a, b=b: f"{mean((day(e['date']) - day(r.players[p][3])).days / 365.25 for p, e in r.rise.items() if a <= e['s'] <= b and r.origin[p] == 'intake'):.2f}"),
        ]
    table("The way into the academies", rows)


# --- G ------------------------------------------------------------------------


def shares(run, s, only_clubs):
    seniors = [row for pid, row in run.after(s).items() if run.age(pid, s) >= 21 and (row[2] or not only_clubs)]
    return len(seniors), sum(1 for x in seniors if x[0] >= S), sum(1 for x in seniors if S > x[0] >= A)


def wonderkids(run, s):
    return sum(1 for pid, row in run.after(s).items() if run.age(pid, s) <= WONDERKID_AGE and row[1] >= S and row[1] - row[0] >= WONDERKID_ROOM)


def section_g():
    print("\n## G. The guard rails")
    rows = []
    for s in checkpoints():
        rows += [
            (f"season {s}: S / A / wonderkids, as the gate counts", lambda r, s=s: f"{r.world[s]['S']} / {r.world[s]['A']} / {r.world[s]['wonderkids']}"),
            ("  S / A of the seniors with a club", lambda r, s=s: "{1:.2f}% / {2:.2f}%".format(*(100 * x / shares(r, s, True)[0] for x in shares(r, s, True)))),
            ("  S / A players in all", lambda r, s=s: "{1} / {2}".format(*shares(r, s, False))),
            ("  wonderkids in all", lambda r, s=s: wonderkids(r, s)),
        ]
    table("The tiers", rows)
    ai = lambda r: [f for f in r.floor if f["user"] == "0"]
    rows = [
        ("days an AI club ended under the floor", lambda r: sum(1 for f in ai(r) if f["what"] == "day_end")),
        ("AI clubs that ever did", lambda r: len({f["club"] for f in ai(r) if f["what"] == "day_end"})),
        ("emergency top-ups of AI clubs", lambda r: sum(1 for f in ai(r) if f["what"] != "day_end")),
        ("  of them not filled", lambda r: sum(1 for f in ai(r) if f["what"] == "not_filled")),
        ("days the player's own club (nobody manages it) ended under it", lambda r: sum(1 for f in r.floor if f["user"] == "1" and f["what"] == "day_end")),
    ]
    table("The squad floor, all seasons", rows)
    rows = []
    for s in checkpoints():
        of = lambda r, s=s: [c for c in r.clubs[s] if not c["user"]]
        rows += [
            (f"season {s}: cash, 10th percentile", lambda r, of=of: rank([c["cash"] for c in of(r)], 0.1)),
            ("  median", lambda r, of=of: rank([c["cash"] for c in of(r)], 0.5)),
            ("  below zero", lambda r, of=of: share(sum(1 for c in of(r) if c["cash"] < 0), len(of(r)))),
            ("  wages over income, median / 90th", lambda r, of=of: " / ".join(f"{rank([c['wages'] / c['income'] for c in of(r) if c['income'] > 0], q):.2f}" for q in (0.5, 0.9))),
            ("  wage bill over 110% of the budget", lambda r, of=of: share(sum(1 for c in of(r) if c["bill"] > 1.1 * c["budget"]), len(of(r)))),
        ]
    table("AI clubs' money", rows)
    print("\nSeconds to play: " + ", ".join(f"{name} {run.seconds.get(run.seasons, 0):.0f}" for name, run in RUNS.items()))


# --- H ------------------------------------------------------------------------


NATIONAL_POOL = 18
LEAST_WAGE = 500


def waited(run, x, s):
    return (run.ends[s] - day(x["on"])).days


@cached
def wave(run, s, days=600):
    """Low rated, low potential free agents who have waited over `days` at season end `s`."""
    now = run.after(s)
    return {x["pid"] for x in run.free_at(s) if waited(run, x, s) > days and x["pid"] in now and kind(*now[x["pid"]][:2]) == "low"}


@cached
def signings(run, a, b):
    """Each free agent an AI club signed for a gap, with the days he had waited."""
    begun = {(x["pid"], x["end"]): x for x in run.spells if x["how"] == "signed"}
    return [(e, (day(e["date"]) - day(begun[e["got"]["pid"], e["date"]]["on"])).days) for e in gaps(run, a, b) if e["how"] == "signed"]


@cached
def national_lack(run, s, dropped):
    """What the next World Cup would have to make, if every nation ever topped up were in it."""
    topped = {run.players[x["pid"]][2] for x in run.spells if x["why"] == "national top-up"}
    gone = wave(run, s) if dropped else set()
    have = Counter(run.players[pid][2] for pid in run.after(s) if pid not in gone)
    return sum(max(0, NATIONAL_POOL - have[n]) for n in topped)


def pays(e, wage):
    return e["bill"] + wage <= max(e["budget"] * 1.1, e["bill"])


def verdict(e, against):
    """The planned rule on a place a youngster got: the better rated of the two, but a weaker
    youngster keeps it when his potential is higher."""
    him, other = e["got"], e[against]
    if not other or him["ovr"] >= other["ovr"]:
        return "rating"
    return "potential" if him["pot"] > other["pot"] else "loses"


def section_h():
    print("\n## H. What the planned rules would meet")
    print("\nStatic counts on a world that plays today's rules: no club or player answers the rule.")
    rows = []
    for a, b in spans():
        of = lambda r, a=a, b=b: signings(r, a, b)
        low = lambda r, days, of=of: sum(1 for e, d in of(r) if d > days and kind(e["got"]["ovr"], e["got"]["pot"]) == "low")
        rows += [
            (f"seasons {a}-{b}: free agents signed for a gap, a season", lambda r, of=of, a=a, b=b: len(of(r)) / (b - a + 1)),
            ("  days they had waited, 10th / median / 90th", lambda r, of=of: " / ".join(f"{rank([d for _, d in of(r)], q):,}" for q in (0.1, 0.5, 0.9))),
            ("  low, and had waited over 600 days (the rule would have retired them)", lambda r, of=of, low=low: share(low(r, 600), len(of(r)))),
            ("  low, and had waited over 730 days", lambda r, of=of, low=low: share(low(r, 730), len(of(r)))),
            ("  national top-ups", lambda r, of=of: share(sum(1 for e, _ in of(r) if r.origin[e["got"]["pid"]] == "national top-up"), len(of(r)))),
        ]
    table("Free agents clubs sign, and how long they had waited", rows)

    rows = []
    for s in [c for c in checkpoints() if c > 1]:
        rows += [
            (f"season {s}: free agents", lambda r, s=s: r.checks[s][1]),
            ("  left if the wave (low, over 600 days) retired", lambda r, s=s: r.checks[s][1] - len(wave(r, s))),
            ("  of those left: keepers / defenders / midfielders / forwards", lambda r, s=s: " / ".join(str(sum(1 for x in r.free_at(s) if x["pid"] not in wave(r, s) and r.players[x["pid"]][1] == g)) for g in range(4))),
            ("  of those left: rated B+", lambda r, s=s: sum(1 for x in r.free_at(s) if x["pid"] not in wave(r, s) and r.after(s)[x["pid"]][0] >= B)),
            ("  new players the topped-up nations lack of 18 each, as it is", lambda r, s=s: national_lack(r, s, False)),
            ("  the same if the wave retired", lambda r, s=s: national_lack(r, s, True)),
        ]
    table("The pool after a first wave", rows)

    rows = []
    for a, b in spans():
        refused = lambda r, least, a=a, b=b: [e for e in gaps(r, a, b) if e["how"] == "nobody" and e["best"] and e["best"]["ovr"] >= least]
        for least, name in ((0, "anyone"), (A, "rated A+")):
            rows += [
                (f"seasons {a}-{b}: searches that signed nobody, best free agent {name}, a season", lambda r, refused=refused, least=least, a=a, b=b: len(refused(r, least)) / (b - a + 1)),
                ("  the bill leaves no room even for 500 a week", lambda r, refused=refused, least=least: share(sum(1 for e in refused(r, least) if not pays(e, LEAST_WAGE)), len(refused(r, least)))),
            ]
    table("Would a lower ask help?", rows)

    rows = []
    for a, b in spans():
        promoted = lambda r, a=a, b=b: [e for e in gaps(r, a, b) if e["how"] == "promoted"]
        rows.append((f"seasons {a}-{b}: places a youngster got, a season", lambda r, promoted=promoted, a=a, b=b: len(promoted(r)) / (b - a + 1)))
        for against, name in (("best", "the best free agent"), ("affordable", "the best one the club could pay")):
            for v, text in (("rating", "youngster keeps it, rated as high or nobody there"), ("potential", "youngster keeps it on potential"), ("loses", "free agent would get it")):
                rows.append((f"  against {name}: {text}", lambda r, promoted=promoted, against=against, v=v: share(sum(1 for e in promoted(r) if verdict(e, against) == v), len(promoted(r)))))
        for name, low, high in (("under 16", 0, 15), ("16-17", 16, 17), ("18+", 18, 99)):
            rows.append((f"  promoted aged {name}", lambda r, promoted=promoted, low=low, high=high: share(sum(1 for e in promoted(r) if low <= e["got"]["age"] <= high), len(promoted(r)))))
    table("The planned comparison, on the places youngsters got", rows)

    rows = []
    for a, b in spans():
        dropped = lambda r, a=a, b=b: [e for e in risen(r, a, b, "at 22") if max(e["got"]["ovr"], e["got"]["pot"]) < A]
        later = lambda r, dropped=dropped: [r.after(e["s"] + 5)[e["got"]["pid"]] for e in dropped(r) if e["s"] + 5 <= r.seasons and e["got"]["pid"] in r.after(e["s"] + 5)]
        promoted = lambda r, a=a, b=b: [e for e in gaps(r, a, b) if e["how"] == "promoted"]
        rows += [
            (f"seasons {a}-{b}: seniors at 22 below A tier (nobody picked them; the rule drops them), a season", lambda r, dropped=dropped, a=a, b=b: len(dropped(r)) / (b - a + 1)),
            ("  rated B", lambda r, dropped=dropped: share(sum(1 for e in dropped(r) if e["got"]["ovr"] >= B), len(dropped(r)))),
            ("  rated B, of the youngsters promoted for a gap", lambda r, promoted=promoted: share(sum(1 for e in promoted(r) if B <= e["got"]["ovr"] < A), len(promoted(r)))),
            ("  five seasons later: with a club", lambda r, later=later: share(sum(1 for x in later(r) if x[2]), len(later(r)))),
            ("  five seasons later: rated A+", lambda r, later=later: share(sum(1 for x in later(r) if x[0] >= A), len(later(r)))),
        ]
    table("The youngsters the rule drops at 21, as today's rules treat them", rows)

    rows = []
    for a, b in spans():
        gone = lambda r, a=a, b=b: [e for e, _, why in released(r, a, b) if e["ovr"] >= A and why == "not wanted"]
        cheap = lambda r, a=a, b=b: [e for e, _, why in released(r, a, b) if why == "wage rule"]
        rows += [
            (f"seasons {a}-{b}: rated A+ and not wanted, a season", lambda r, gone=gone, a=a, b=b: len(gone(r)) / (b - a + 1)),
            ("  aged 33 or more", lambda r, gone=gone: share(sum(1 for e in gone(r) if e["age"] >= 33), len(gone(r)))),
            ("  lost to the wage rule, a season", lambda r, cheap=cheap, a=a, b=b: len(cheap(r)) / (b - a + 1)),
            ("    on 500 a week or less", lambda r, cheap=cheap: share(sum(1 for e in cheap(r) if e["wage"] <= LEAST_WAGE), len(cheap(r)))),
        ]
    table("Two sorts of player clubs lose", rows)

    rows = []
    for s in checkpoints():
        rows.append((f"season {s}: AI clubs with an empty academy", lambda r, s=s: sum(1 for c in r.clubs[s] if not c["user"] and not c["academy"])))
    table("Empty academies", rows)

    rows = []
    for month in range(1, 13):
        views = lambda r, month=month: [p for p in r.prospects if p["when"] == "month" and p["s"] >= min(4, r.seasons) and int(p["on"][5:7]) == month]
        searches = lambda r, month=month: [e for e in gaps(r, min(4, r.seasons), r.seasons) if int(e["date"][5:7]) == month]
        rows.append((f"month {month}: clubs that can pay, of 439 / of the lowest third; places looked at a season", lambda r, views=views, searches=searches: f"{mean(sum(p['can_pay']) for p in views(r)):.0f} / {mean(p['can_pay'][0] for p in views(r)):.0f}; {len(searches(r)) / (r.seasons - min(4, r.seasons) + 1):.0f}"))
    table("When clubs can pay an A-tier free agent, and when they look (from season 4)", rows, "A mean over the free agents there were on the first of the month. \"Can pay\" is the wage rule's own answer, its squad-floor "
          "waiver included. That waiver counts only seniors under contract past the next 30 June, so from July until the winter renewals it "
          "lets nearly every club pay, room or no room. The season-end counts in section C show the room there is.")

    rows = []
    for a, b in [(1, min(5, last()))] + ([(6, last())] if last() > 5 else []):
        years = b - a + 1
        best = lambda r, a=a, b=b: [e for e in gaps(r, a, b) if e["best"] and e["best"]["ovr"] >= A]
        for name, test in (
            ("a youngster came first, the club could pay", lambda e: e["how"] == "promoted" and e["best"]["wage_rule"] != "refused"),
            ("a youngster came first, the wage rule would have refused him too", lambda e: e["how"] == "promoted" and e["best"]["wage_rule"] == "refused"),
            ("no youngster, the wage rule refused him", lambda e: e["how"] != "promoted" and e["best"]["wage_rule"] == "refused"),
            ("signed", lambda e: e["how"] == "signed" and e["got"]["pid"] == e["best"]["pid"]),
        ):
            rows.append((f"seasons {a}-{b}: {name}", lambda r, best=best, test=test: share(sum(1 for e in best(r) if test(e)), len(best(r)))))
        old = lambda r, a=a, b=b: [e for e, d in signings(r, a, b) if d > 600 and kind(e["got"]["ovr"], e["got"]["pot"]) == "low"]
        rows += [
            ("  places, a season", lambda r, best=best, years=years: len(best(r)) / years),
            ("  different A-tier players they were about, a season", lambda r, best=best, years=years: len({e["best"]["pid"] for e in best(r)}) / years),
            ("  low free agents signed after over 600 days, a season", lambda r, old=old, years=years: len(old(r)) / years),
            ("    of them, only by the squad-floor waiver", lambda r, old=old: share(sum(1 for e in old(r) if e["affordable"]["wage_rule"] == "waived"), len(old(r)))),
        ]
        for name, third in (("all clubs", None), ("lowest third by reputation", 0), ("middle third", 1), ("highest third", 2)):
            of = lambda r, third=third, a=a, b=b: [x for x in turnover(r, a, b) if third is None or x["third"] == third]
            rows.append((f"  {name}: new seniors who came, mean", lambda r, of=of: f"{mean(x['came'] for x in of(r)):.2f}"))
            rows.append((f"  {name}: clubs that need three or more in a season", lambda r, of=of: share(sum(1 for x in of(r) if x["need"] >= 3), len(of(r)))))
    table("Places where the best free agent was rated A+, and demand, in two eras", rows, "Shares of places, not of players: one player can be passed over at many clubs.")

    rows = []
    for s in [c for c in checkpoints() if c > 1]:
        rows += [
            (f"season {s}: the wave (low, over 600 days), share of all players", lambda r, s=s: share(len(wave(r, s)), len(r.after(s)))),
            ("  share of the free agents", lambda r, s=s: share(len(wave(r, s)), r.checks[s][1])),
        ]
    if last() > 5:
        rows.append(("low free agents who pass 600 days for the first time, a season, from season 6", lambda r: sum(len(wave(r, s) - wave(r, s - 1)) for s in range(6, last() + 1)) / (last() - 5)))
    empty = lambda r: [c for s in range(5, last() + 1) for c in r.clubs[s] if not c["user"] and not c["academy"]]
    others = lambda r: [c for s in range(5, last() + 1) for c in r.clubs[s] if not c["user"] and c["academy"]]
    over = lambda cs: share(sum(1 for c in cs if c["bill"] > c["budget"] * 1.1), len(cs))
    rows += [
        ("AI clubs with an empty academy whose bill is over 110% of the budget, season ends from 5", lambda r: over(empty(r))),
        ("the same of the clubs with a youngster", lambda r: over(others(r))),
        ("academies from season 6: joins a club a season", lambda r: f"{sum(1 for m in r.moves if m[3] == 'new' and m[9] == 'Y' and m[0] >= 6) / (last() - 5) / len(r.clubs[0]):.2f}"),
        ("  size, mean", lambda r: f"{mean(c['academy'] for s in range(6, last() + 1) for c in r.clubs[s]):.2f}"),
    ]
    table("The wave as a share, and the academies", rows)


# --- R ------------------------------------------------------------------------


def of_kind(run, name, a, b):
    return [e for e in run.events if e["t"] == name and a <= e["s"] <= b]


def left(run, why, a, b):
    return [e for e in of_kind(run, "Retired", a, b) if e.get("why", "age") == why]


@cached
def searched(run, a, b):
    """Each man a lower club's weekly search signed, with the days he had been free."""
    begun = {(x["pid"], x["end"]): x for x in run.spells if x["how"] == "signed"}
    return [(e, (day(e["date"]) - day(begun[e["got"]["pid"], e["date"]]["on"])).days) for e in run.events if e["t"] == "Gap" and e["place"] == "search" and a <= e["s"] <= b]


@cached
def at_the_end_of_a_contract(run, a, b):
    """Players an AI club wanted and could not pay in full: those who settled, and those who left."""
    stayed = [e for e in of_kind(run, "Settled", a, b) if e["club"] != run.user]
    gone = [e for e, _, why in released(run, a, b) if why == "wage rule"]
    return stayed, gone


def longest_a_tier(run, s):
    """A-tier free agents at a season end who have been free for over 290 days: a whole season."""
    now = run.after(s)
    return [x for x in run.free_at(s) if waited(run, x, s) >= 285 and kind(*now[x["pid"]][:2]) != "low"]


def section_r():
    print("\n## R. The trial rules")
    print("\n" + "  \n".join(f"{name}: {run.rules}" for name, run in RUNS.items()))
    rows = []
    for a, b in spans():
        n = b - a + 1
        joined = lambda r, a=a, b=b: sum(1 for m in r.moves if m[3] == "new" and m[9] == "Y" and a <= m[0] <= b)
        rows += [
            (f"seasons {a}-{b}: retired of age, a season", lambda r, a=a, b=b, n=n: len(left(r, "age", a, b)) / n),
            ("  retired after waiting too long, a season", lambda r, a=a, b=b, n=n: len(left(r, "retire2", a, b)) / n),
            ("    rated B", lambda r, a=a, b=b: share(sum(1 for e in left(r, "retire2", a, b) if e["ovr"] >= B), len(left(r, "retire2", a, b)))),
            ("    aged under 24", lambda r, a=a, b=b: share(sum(1 for e in left(r, "retire2", a, b) if e["age"] < 24), len(left(r, "retire2", a, b)))),
            ("    national top-ups", lambda r, a=a, b=b: share(sum(1 for e in left(r, "retire2", a, b) if r.origin[e["pid"]] == "national top-up"), len(left(r, "retire2", a, b)))),
            ("  dropped at 21, a season", lambda r, a=a, b=b, n=n: len(left(r, "leave21", a, b)) / n),
            ("    of them without a club by then", lambda r, a=a, b=b: share(sum(1 for e in left(r, "leave21", a, b) if e["club"] is None), len(left(r, "leave21", a, b)))),
            ("    rated B", lambda r, a=a, b=b: share(sum(1 for e in left(r, "leave21", a, b) if e["ovr"] >= B), len(left(r, "leave21", a, b)))),
            ("  recruits who join an academy, a season", lambda r, joined=joined, n=n: joined(r) / n),
            ("  recruits for each who left by the two rules", lambda r, joined=joined, a=a, b=b: f"{joined(r) / (len(left(r, 'retire2', a, b)) + len(left(r, 'leave21', a, b))):.2f}"),
        ]
    table("Who leaves the game, and who comes", rows)
    table("Retired after waiting too long, season by season", [(f"season {s}", lambda r, s=s: len(left(r, "retire2", s, s))) for s in range(1, last() + 1)])

    rows = []
    for a, b in spans():
        n = b - a + 1
        grew = lambda r, a=a, b=b: [e for e in of_kind(r, "Graduated", a, b) if e["club"] != r.user]
        rows += [
            (f"seasons {a}-{b}: promoted for a gap, a season", lambda r, a=a, b=b, n=n: sum(1 for e in gaps(r, a, b) if e["how"] == "promoted") / n),
            ("  taken by a lower club in the last academy season, a season", lambda r, a=a, b=b, n=n: len(of_kind(r, "Picked", a, b)) / n),
            ("    for a gap", lambda r, a=a, b=b: share(sum(1 for e in of_kind(r, "Picked", a, b) if e["place"] != "search"), len(of_kind(r, "Picked", a, b)))),
            ("    mean rating / potential", lambda r, a=a, b=b: f"{mean(e['ovr'] for e in of_kind(r, 'Picked', a, b)):.1f} / {mean(e['pot'] for e in of_kind(r, 'Picked', a, b)):.1f}"),
            ("  moved up on age, a season", lambda r, grew=grew, n=n: len(grew(r)) / n),
            ("    A tier by rating or potential", lambda r, grew=grew: share(sum(1 for e in grew(r) if max(e["got"]["ovr"], e["got"]["pot"]) >= A), len(grew(r)))),
            ("  released from an academy at the end of a contract, a season", lambda r, a=a, b=b, n=n: sum(1 for e, _, _ in released(r, a, b) if e["youth"]) / n),
        ]
    table("What becomes of the youngsters", rows)

    rows = []
    for a, b in spans():
        n = b - a + 1
        of = lambda r, a=a, b=b: searched(r, a, b)
        rows += [
            (f"seasons {a}-{b}: signed by the weekly search, a season", lambda r, of=of, n=n: len(of(r)) / n),
            ("  rated A+, a season", lambda r, of=of, n=n: sum(1 for e, _ in of(r) if e["got"]["ovr"] >= A) / n),
            ("  only with the potential, a season", lambda r, of=of, n=n: sum(1 for e, _ in of(r) if e["got"]["pot"] >= A > e["got"]["ovr"]) / n),
            ("  mean rating / age", lambda r, of=of: f"{mean(e['got']['ovr'] for e, _ in of(r)):.1f} / {mean(e['got']['age'] for e, _ in of(r)):.1f}"),
            ("  days he had been free, median / 90th", lambda r, of=of: " / ".join(str(rank([d for _, d in of(r)], q)) for q in (0.5, 0.9))),
            ("  different clubs, a season", lambda r, of=of, n=n: len({(e["s"], e["club"]) for e, _ in of(r)}) / n),
            ("  most by one club in a season", lambda r, of=of: max(Counter((e["s"], e["club"]) for e, _ in of(r)).values())),
            ("  free again later", lambda r, of=of: share(sum(1 for e, _ in of(r) if any(x["on"] > e["date"] for x in r.spells_of[e["got"]["pid"]])), len(of(r)))),
        ]
    table("The weekly search of the lower clubs", rows)

    rows = []
    for a, b in spans():
        n = b - a + 1
        stayed = lambda r, a=a, b=b: at_the_end_of_a_contract(r, a, b)[0]
        gone = lambda r, a=a, b=b: at_the_end_of_a_contract(r, a, b)[1]
        over = lambda e: e["bill"] > e["budget"] * 1.1
        rows += [
            (f"seasons {a}-{b}: stayed for less, a season", lambda r, stayed=stayed, n=n: len(stayed(r)) / n),
            ("  what he gets of what he asked, 10th / median / 90th", lambda r, stayed=stayed: " / ".join(f"{100 * rank([e['gets'] / e['ask'] for e in stayed(r)], q):.0f}%" for q in (0.1, 0.5, 0.9))),
            ("  what he gets of the wage he had, 10th / median / 90th", lambda r, stayed=stayed: " / ".join(f"{100 * rank([e['gets'] / max(1, e['wage']) for e in stayed(r)], q):.0f}%" for q in (0.1, 0.5, 0.9))),
            ("  at a club over 110% of its budget", lambda r, stayed=stayed, over=over: share(sum(1 for e in stayed(r) if over(e)), len(stayed(r)))),
            ("  rated A+, a season", lambda r, stayed=stayed, n=n: sum(1 for e in stayed(r) if e["ovr"] >= A) / n),
            ("  rated B, a season", lambda r, stayed=stayed, n=n: sum(1 for e in stayed(r) if B <= e["ovr"] < A) / n),
            ("  mean rating / age", lambda r, stayed=stayed: f"{mean(e['ovr'] for e in stayed(r)):.1f} / {mean(e['age'] for e in stayed(r)):.1f}"),
            ("  still in an academy", lambda r, stayed=stayed: share(sum(1 for e in stayed(r) if e["youth"]), len(stayed(r)))),
            ("  wanted, and left over the wage, a season", lambda r, gone=gone, n=n: len(gone(r)) / n),
            ("    at a club over 110% of its budget", lambda r, gone=gone: share(sum(1 for e in gone(r) if e["review"]["bill"] > e["review"]["budget"] * 1.1), len(gone(r)))),
            ("    rated A+, a season", lambda r, gone=gone, n=n: sum(1 for e in gone(r) if e["ovr"] >= A) / n),
        ]
    table("Players their club wanted and could not pay in full", rows)

    rows = []
    for s in [c for c in checkpoints() if c]:
        clubs = lambda r, s=s: [c for c in r.clubs[s] if not c["user"]]
        seniors = lambda c: c["gk"] + c["def"] + c["mid"] + c["fwd"]
        rows += [
            (f"season {s}: seniors a club, 10th / median / 90th / most", lambda r, clubs=clubs, seniors=seniors: " / ".join(str(rank([seniors(c) for c in clubs(r)], q)) for q in (0.1, 0.5, 0.9, 1))),
            ("  clubs under the 18 they plan for", lambda r, clubs=clubs, seniors=seniors: sum(1 for c in clubs(r) if seniors(c) < AIM)),
            ("  clubs under the floor", lambda r, clubs=clubs, seniors=seniors: sum(1 for c in clubs(r) if seniors(c) < FLOOR or any(have < least for have, least in zip((c["gk"], c["def"], c["mid"], c["fwd"]), GROUP_FLOOR)))),
            ("  A-tier free agents (rating or potential) free for a whole season or longer", lambda r, s=s: len(longest_a_tier(r, s))),
            ("    rated A+", lambda r, s=s: sum(1 for x in longest_a_tier(r, s) if r.after(s)[x["pid"]][0] >= A)),
        ]
    table("Squads, and the A tier that waits", rows)

    cup = lambda r: {s: n for s, n in sorted(Counter(m[0] for m in r.moves if m[3] == "new" and m[7] == 0 and m[8] == 0).items())}
    table(
        "World Cup top-ups",
        [(f"season {s}", lambda r, s=s: cup(r).get(s, 0)) for s in sorted({s for r in RUNS.values() for s in cup(r)})]
        + [("in all", lambda r: sum(cup(r).values()))],
    )

    rows = []
    seasons = [s for s in (10, 15, 20) if s <= last()]
    for s in seasons:
        rows += [(f"season {s}: {name}", lambda r, s=s, key=key: r.world[s][key]) for name, key in (("S", "S"), ("A", "A"), ("wonderkids", "wonderkids"))]
    table("The gate's own numbers (it reads the mean of seeds 1 and 2)", rows, "Limits: S at least 0.7 / 0.9 / 1.0% at seasons 10 / 15 / 20 and at most 1.8%; A at least 5.3 / 5.9 / 5.9% and at most 8.2%; wonderkids at most 0.20%.")


def main():
    for word in sys.argv[1:]:
        name, _, folder = word.partition("=")
        RUNS[name] = Run(folder)
    checks()
    section_a()
    section_b()
    section_c()
    section_d()
    section_e()
    section_f()
    section_g()
    section_h()
    section_r()


main()
