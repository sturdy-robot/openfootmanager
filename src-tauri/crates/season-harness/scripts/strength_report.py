"""Read eight pairs of shipped worlds. Compare settings only within seed."""

import argparse
from collections import defaultdict
from itertools import chain, product
from math import isclose, sqrt
from pathlib import Path
from statistics import fmean, median, stdev
from typing import NamedTuple

import numpy as np
from scipy.stats import t

from division_seasons import column, strongest_first
from division_spread import fit_points, pooled_sd

FIVE = {"ENG", "ES", "IT", "DE", "FR"}
YEARS = range(1, 11)
SEEDS = range(1, 17)
SUMMER = ("ageing", "other_skills", "youth", "moves", "down", "expired", "retired",
          "manager", "formation")


class Fit(NamedTuple):
    slope: float
    variance: float
    residual: float

    @property
    def spread(self):
        return sqrt(self.slope**2 * self.variance + self.residual)


def contributions(first, last):
    """Split the interaction equally, then convert variance to SD in points per match."""
    factor = 1 / (first.spread + last.spread)
    a, b = first.slope**2, last.slope**2
    return (
        factor * (last.variance - first.variance) * (a + b) / 2,
        factor * (b - a) * (first.variance + last.variance) / 2,
        factor * (last.residual - first.residual),
    )


class Table(NamedTuple):
    clubs: list
    opening: np.ndarray
    closing: np.ndarray
    points: np.ndarray
    best: str

    def above(self, club):
        return self.points[self.clubs.index(club)] - self.points.mean()


def table(rows):
    ordered = sorted(rows, key=lambda r: int(r["position"]))
    clubs = [r["club"] for r in ordered]
    if len(set(clubs)) != len(rows) or [int(r["position"]) for r in ordered] != list(range(1, len(rows)+1)):
        raise ValueError("duplicate club or missing position")
    opening, closing = (column(ordered, name) for name in ("ovr", "close"))
    if any(len(v) != len(rows) or not np.isfinite(v).all() for v in (opening, closing)) or not opening.std():
        raise ValueError("unrated or constant table")
    points = column(ordered, "points") / column(ordered, "games")
    return Table(clubs, opening, closing, points, strongest_first(rows)[0]["club"])


def fit(tables):
    arrays = [np.column_stack((r.opening, r.points)) for r in tables]
    slope, _, residual = fit_points(arrays)
    model = Fit(slope, pooled_sd([r.opening for r in tables])**2, residual)
    finishes = [r.clubs.index(r.best)+1 for r in tables]
    gap = fmean(r.opening.max()-r.opening.mean() for r in tables)
    per_sd = fmean(np.mean((r.opening-r.opening.mean()) * r.points) / r.opening.std() for r in tables)
    return model, dict(per_ovr=slope, per_sd=per_sd, sd_ovr=sqrt(model.variance), gap=gap,
                       predicted=slope*gap, best=fmean(r.above(r.best) for r in tables),
                       titles=finishes.count(1)/len(tables), median=median(finishes),
                       winner=fmean(r.above(r.clubs[0]) for r in tables),
                       sd38=38*fmean(r.points.std() for r in tables), rms=model.spread)


def follow(old, now, before, after, changes):
    """Bridge the same club's title and defence, including what neither fit explains."""
    club = old.clubs[0]
    if changes["club"] != club or club not in now.clubs:
        raise ValueError(f"missing or wrong holder {club}")
    i = now.clubs.index(club)
    if not isclose(sum(float(changes[k]) for k in SUMMER),
                   now.opening[i] - old.closing[0], abs_tol=1e-8):
        raise ValueError(f"summer does not balance for {club}")
    start = old.opening[0] - old.opening.mean()
    end = now.opening[i] - now.opening.mean()
    price = (before + after) / 2
    title, defence = old.above(club), now.above(club)
    parts = {name: price*float(changes[name]) for name in SUMMER}
    parts.update(value=(after-before)*(start+end)/2,
                 during=price*(old.closing[0]-old.closing.mean()-start),
                 division=price*(old.closing.mean()-now.opening.mean()),
                 residual=(defence-after*end)-(title-before*start))
    total = sum(parts.values())
    if not isclose(total, defence-title, abs_tol=1e-8):
        raise ValueError("title to defence does not balance")
    return dict(title=title, above=defence, repeat=int(i == 0), best=now.above(now.best),
                titles=int(now.clubs[0] == now.best), changed=int(changes["changed"]),
                via_ovr=after*end, beyond=defence-after*end, total=total, **parts)


def paired(control, arm):
    if control.keys() != arm.keys():
        raise ValueError("unpaired worlds")
    differences = [arm[k]-control[k] for k in control]
    mean = fmean(differences)
    # Each tail is a one-sided 5% test shared between eight possible settings.
    n = len(differences)
    margin = t.ppf(1-.05/8, n-1)*stdev(differences)/sqrt(n)
    return mean, mean-margin, mean+margin


def check_world(match, books):
    if books["clubs"] != 440 or match["matches"] < 15*books["clubs"]:
        raise ValueError("world or schedule too small")
    if not 2.40 <= match["goals"]/match["matches"] <= 3.25:
        raise ValueError("goals outside limits")
    if books["free"] < 2*books["clubs"]:
        raise ValueError("too few free agents")


def cohort(keys, seeds, nations, years):
    expected = set(product(seeds, range(1, years+1), nations))
    if keys != expected:
        raise ValueError(f"wrong cohort: {sorted(keys ^ expected)[:5]}")


def load_rows(lines):
    tables = defaultdict(list)
    records = {kind: {} for kind in ("LEAGUE", "SUMMER", "MATCH", "BOOKS")}
    done = set()
    for line in lines:
        kind, _, data = line.strip().partition(" ")
        if kind not in records and kind not in ("DIVISION_DONE", "DIVISION_SEASON"):
            continue
        row = dict(word.split("=", 1) for word in data.split())
        seed = int(row.pop("seed"))
        if seed in done:
            raise ValueError(f"duplicate or late results for seed {seed}")
        if kind == "DIVISION_DONE":
            done.add(seed)
            continue
        key = (seed, int(row.pop("season")))
        if "nation" in row:
            key += (row.pop("nation"),)
        if kind == "DIVISION_SEASON":
            tables[key].append(row)
        elif key in records[kind]:
            raise ValueError(f"duplicate {kind} {key}")
        elif kind == "SUMMER":
            records[kind][key] = row
        else:
            records[kind][key] = {k: float(v) for k, v in row.items()}
    return tables, records, done


def read(folder):
    worlds, records, done = load_rows(chain.from_iterable(
        (folder / str(seed) / "seasons.log").read_text().splitlines() for seed in SEEDS[::2]))
    if done != set(SEEDS):
        raise ValueError("missing or unexpected completed worlds")
    nations = {n for _, _, n in worlds}
    if len(nations) != 14 or not FIVE <= nations or nations & {"BR", "AR"}:
        raise ValueError(f"wrong leagues: {nations}")
    cohort(set(worlds), SEEDS, nations, 10)
    checks = set(product(SEEDS, YEARS))
    if records["MATCH"].keys() != checks or records["BOOKS"].keys() != checks:
        raise ValueError("missing annual checks")
    if records["SUMMER"].keys() != {key for key in worlds if key[1] > 1}:
        raise ValueError("missing defence")
    if records["LEAGUE"].keys() != worlds.keys():
        raise ValueError("missing match results")
    for key, rows in worlds.items():
        if (len(rows) != 20 or any(r["games"] != "38" for r in rows)
                or records["LEAGUE"][key]["matches"] != 380):
            raise ValueError(f"incomplete table {key}")
    return {key: table(rows) for key, rows in worlds.items()}, records, nations


def show(tag, **stats):
    print(tag, *(f"{k}={v:.5f}" for k, v in stats.items()))


def means(rows):
    return {name: fmean(row[name] for row in rows) for name in rows[0]}


def scores(rows):
    games = sum(row["matches"] for row in rows)
    return {k: sum(row[k] for row in rows)/games for k in ("goals", "home", "edge")}


def history(tables, records, nations, seeds, label):
    fits, annual, defences = [], [], []
    for year in YEARS:
        keys = sorted(product(seeds, [year], nations))
        model, stats = fit([tables[k] for k in keys])
        stats.update(scores([records["LEAGUE"][k] for k in keys]))
        annual.append(stats)
        show(f"STRENGTH {label} S{year} tables={len(keys)}", **stats)
        if fits:
            linked = [follow(tables[s, year-1, n], tables[s, year, n], fits[-1].slope, model.slope,
                             records["SUMMER"][s, year, n]) for s, _, n in keys]
            show(f"CHAMPIONS {label} S{year} pairs={len(linked)}", **means(linked))
            defences.extend(linked)
        fits.append(model)
    keys = sorted(product(seeds, YEARS, nations))
    _, pooled = fit([tables[k] for k in keys])
    show(f"STRENGTH {label} pooled tables={len(keys)}", **pooled,
         **scores([records["LEAGUE"][k] for k in keys]))
    gaps, value, residual = contributions(fits[0], fits[-1])
    show(f"CHANGE {label} S1-S10", gaps=gaps, value=value, residual=residual,
         total=gaps+value+residual)
    summary = means(defences)
    show(f"CHAMPIONS {label} pooled pairs={len(defences)}", **summary)
    for changed in (0, 1):
        group = [r["beyond"] for r in defences if r["changed"] == changed]
        if group:
            show(f"MANAGER {label} changed={changed} pairs={len(group)}", beyond=fmean(group))
    return dict(summary, sd1=annual[0]["sd38"], late=fmean(r["sd38"] for r in annual[-3:]),
                home=fmean(r["home"] for r in annual), edge=fmean(r["edge"] for r in annual))


def checks(records):
    failures = []
    for key, books in sorted(records["BOOKS"].items()):
        match = records["MATCH"][key]
        tag = f"seed={key[0]} S{key[1]}"
        show(f"CHECK {tag}", **books, **scores([match]))
        try:
            check_world(match, books)
        except ValueError as error:
            failures.append(f"{tag} {error}")
    for year in YEARS:
        rows = [records["BOOKS"][s, year] for s in SEEDS]
        show(f"BOOKS S{year}", **means(rows), worst_debt=max(r["debt"] for r in rows))
    return failures


def report(folder):
    tables, records, nations = read(folder)
    print(f"RUN {folder.name}")
    failures = checks(records)
    output = {}
    for group, countries in (("all", nations), ("five", FIVE)):
        history(tables, records, countries, SEEDS, group)
        output[group] = {seed: history(tables, records, countries, [seed], f"{group} seed={seed}")
                         for seed in SEEDS}
    return output, failures, nations


def compare(control, arm):
    for group in control:
        for metric in ("above", "repeat", "best", "titles", "sd1", "late", "home", "edge"):
            mean, low, high = paired(*[{s: row[metric] for s, row in data[group].items()}
                                       for data in (control, arm)])
            show(f"PAIRED {group} {metric}", difference=mean, lower=low, upper=high)


def check_jobs(folder, jobs):
    revisions = set()
    for name in jobs:
        fields = dict(w.split("=", 1) for w in (folder / name / "complete").read_text().split())
        if fields["arm"] != folder.name or fields["job"] != name:
            raise ValueError(f"wrong job in {folder}/{name}")
        revisions.add(fields["revision"])
    if len(revisions) != 1:
        raise ValueError("mixed revisions")
    return revisions.pop()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("control", type=Path)
    parser.add_argument("arm", type=Path, nargs="?")
    args = parser.parse_args()
    if args.control.name != "control" or args.arm and args.arm.name == "control":
        parser.error("give control first, then a different setting")
    jobs = list(map(str, SEEDS[::2]))
    revision = check_jobs(args.control, jobs)
    if args.arm and check_jobs(args.arm, jobs) != revision:
        raise ValueError("control and setting come from different revisions")
    print(f"REVISION {revision}")
    control, failures, nations = report(args.control)
    if args.arm:
        arm, other, countries = report(args.arm)
        if countries != nations:
            raise ValueError("different leagues")
        compare(control, arm)
        failures.extend(other)
    for folder in filter(None, [args.control, args.arm]):
        if check_jobs(folder, ["quick", "settled"]) != revision:
            raise ValueError("checks on another revision")
        print(f"GUARDS {folder.name} opening and settled passed")
        print((folder / "quick" / "styles.txt").read_text(), end="")
    if failures:
        raise SystemExit(f"Failed checks: {failures}")


if __name__ == "__main__":
    main()
