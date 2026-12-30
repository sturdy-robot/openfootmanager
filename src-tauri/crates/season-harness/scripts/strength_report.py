"""Reduce saved shipped-world logs. Reuse #1524's loader, tie rule and within-table fit."""

import json
import re
from collections import defaultdict
from math import sqrt
from pathlib import Path
from statistics import fmean
from typing import NamedTuple

import numpy as np

from division_seasons import column, read, strongest_first
from division_spread import fit_points, pooled_sd

FIVE = {"ENG", "ES", "IT", "DE", "FR"}


class Fit(NamedTuple):
    slope: float
    variance: float  # opening OVR
    residual: float  # variance in PPG

    @property
    def spread(self):
        return 38 * sqrt(self.slope**2 * self.variance + self.residual)


def contributions(first, last):
    """Split the product change symmetrically, then convert variance to SD points."""
    factor = 38**2 / (first.spread + last.spread)
    a, b = first.slope**2, last.slope**2
    return (
        factor * (last.variance - first.variance) * (a + b) / 2,
        factor * (b - a) * (first.variance + last.variance) / 2,
        factor * (last.residual - first.residual),
    )


def summarize(label, tables, selected):
    arrays, gaps, leaders, titles = [], [], [], []
    champions, champion_gaps, repeats = [], [], []
    paired, paired_titles = [], []
    for seed, year, nation in sorted(selected):
        rows = tables[seed, year, nation]
        ovr = column(rows, "ovr")
        points = column(rows, "points") / column(rows, "games")
        arrays.append(np.column_stack((ovr, points)))
        gaps.append(ovr[0] - ovr.mean())
        leaders.append(points[0] - points.mean())
        titles.append(rows[0]["position"] == "1")
        previous = tables.get((seed, year - 1, nation))
        if previous:
            winner = next(row["club"] for row in previous if row["position"] == "1")
            index = next(i for i, row in enumerate(rows) if row["club"] == winner)
            champions.append(points[index] - points.mean())
            champion_gaps.append(ovr[index] - ovr.mean())
            repeats.append(rows[index]["position"] == "1")
            paired.append(leaders[-1])
            paired_titles.append(titles[-1])
    slope, r2, residual = fit_points(arrays)
    fit = Fit(slope, pooled_sd([t[:, 0] for t in arrays])**2, residual)
    print(f"FIT {label} tables={len(arrays)} ppg_per_ovr={slope:.5f} points38_per_ovr={38*slope:.3f} "
          f"ovr_sd={sqrt(fit.variance):.4f} best_gap={fmean(gaps):.4f} predicted={slope*fmean(gaps):.4f} "
          f"best={fmean(leaders):.4f} titles={fmean(titles):.4f} r2={r2:.4f} "
          f"mean_sd38={38*fmean(t[:, 1].std() for t in arrays):.4f} rms_sd38={fit.spread:.4f} "
          f"residual_sd38={38*sqrt(residual):.4f}")
    if champions:
        expected = slope * fmean(champion_gaps)
        print(f"FOLLOW {label} pairs={len(champions)} champion={fmean(champions):.4f} "
              f"via_ovr={expected:.4f} beyond_ovr={fmean(champions)-expected:.4f} "
              f"repeat={fmean(repeats):.4f} best={fmean(paired):.4f} titles={fmean(paired_titles):.4f}")
    return fit


def history(tables, years):
    for group in ("all", "five", "seed1", "seed2"):
        keys = {k for k in tables if group == "all" or group == f"seed{k[0]}"
                or (group == "five" and k[2] in FIVE)}
        summarize(group, tables, keys)
        common = {(s, n) for s, y, n in keys if y == 1 and (s, years, n) in keys}
        fits = []
        for year in range(1, years + 1):
            same = {(s, year, n) for s, n in common}
            fits.append(summarize(f"{group} S{year}", tables, same))
        gaps, slope, other = contributions(fits[0], fits[-1])
        print(f"CHANGE {group} S1-S{years} matched={len(common)} gaps={gaps:+.3f} "
              f"value={slope:+.3f} residual={other:+.3f} total={gaps+slope+other:+.3f}")


def outcome(home, away, gap, yellows, reds):
    row = dict(goals_per_game=home+away, clean_sheets_home_pct=100*(away == 0),
               clean_sheets_away_pct=100*(home == 0), both_teams_scored_pct=100*(min(home, away) > 0),
               home_win_pct=100*(home > away), home_ppg_edge=3*((home > away)-(away > home)),
               yellows=yellows, reds=reds)
    if gap:
        row["upset_pct"] = 100*((home-away)*gap < 0)
        if abs(gap) >= 3:
            row["upset3_pct"] = row["upset_pct"]
    return row


def bands(crates):
    bench = crates / "sim-bench"
    metrics = json.loads((bench / "data/big5-scorelines.json").read_text())["metrics"]
    bounds = {m["key"]: (m["low"], m["high"]) for m in metrics}
    source = (bench / "src/targets.rs").read_text()
    for card in ("yellows", "reds"):
        match = re.search(rf"{card.upper()}_BAND: .*? = \(([\d.]+), ([\d.]+)\);", source)
        bounds[card] = tuple(map(float, match.groups()))
    return bounds


def matches(log, tables, crates):
    limits = bands(crates)
    ratings = {k: {r["club"]: float(r["ovr"]) for r in rows} for k, rows in tables.items()}
    seen = set()
    groups = defaultdict(lambda: defaultdict(list))
    league_totals = defaultdict(lambda: defaultdict(int))
    styles, wins = {}, defaultdict(list)
    with open(log) as handle:
        for line in handle:
            if line.startswith("LEVER_STYLE "):
                _, seed, year, club, style = line.split()
                styles[seed, year, club] = style
            if not line.startswith("LEVER_GAME "):
                continue
            _, seed, year, nation, h, a, hg, ag, yc, rc = line.split()
            key = (int(seed), int(year), nation)
            if h == a or (key, h, a) in seen:
                raise ValueError(f"invalid or duplicate fixture {line}")
            seen.add((key, h, a))
            gap = ratings[key][h] - ratings[key][a]
            stats = outcome(int(hg), int(ag), gap, int(yc), int(rc))
            for club, won in ((h, int(hg) > int(ag)), (a, int(hg) < int(ag))):
                style = styles[seed, year, club]
                wins[style, "all"].append(won)
                if abs(gap) < 1:
                    wins[style, "within1"].append(won)
            for metric in limits:
                league_totals[key][metric] += stats[metric]
            for group in (["all", "five"] if nation in FIVE else ["all"]):
                for period in ("total", year):
                    for name, value in stats.items():
                        groups[group, period][name].append(value)
    if len(seen) != len(tables) * 380:
        raise ValueError(f"expected 380 live matches per table, saw {len(seen)} games")
    for (style, subset), results in sorted(wins.items()):
        print(f"STYLE {style} {subset} n={len(results)} win_pct={100*fmean(results):.2f}")
    # The scoreline bands describe league-seasons. Pooling can hide opposite misses.
    for metric, (low, high) in limits.items():
        values = [row[metric]/380 for (_, _, n), row in league_totals.items() if n in FIVE]
        inside = sum(low <= value <= high for value in values)
        print(f"FIVE {metric} inside={inside}/{len(values)} p10={np.percentile(values, 10):.4f} "
              f"p90={np.percentile(values, 90):.4f} band={low:.4f}..{high:.4f}")
    for label, stats in sorted(groups.items()):
        for name in sorted(limits.keys() | stats.keys()):
            values = stats[name]
            value = fmean(values)
            check = ""
            if name in limits:
                low, high = limits[name]
                check = f" band={low:.4f}..{high:.4f} pooled_inside={low <= value <= high}"
            print(f"MATCH {label[0]} {label[1]} {name} n={len(values)} mean={value:.4f}{check}")


def report(log, years=10, crates=None):
    clubs, seasons, worlds = read(log)
    tables = {(s, y, n): strongest_first(rows)
              for (w, s, y, n, tier), rows in seasons.items() if w == "shipped" and tier == 1}
    # Reject partial samples even when the test exit status was lost in transit.
    for seed in (1, 2):
        for year in range(1, years + 2):
            world, = [r for w, s, y, r in worlds if (w, s, y) == ("shipped", seed, year)]
            rows = [r for (w, s, y, _, _), group in clubs.items()
                    if (w, s, y) == ("shipped", seed, year) for r in group]
            if len(rows) != 440:
                raise ValueError(f"expected 440 opening clubs at seed {seed} S{year}")
            cash = column(rows, "cash")
            print(f"BOOKS seed={seed} S{year} clubs={len(rows)} cash10={np.percentile(cash, 10):.0f} "
                  f"cash50={np.median(cash):.0f} negative={np.mean(cash < 0):.4f} "
                  f"weekly50={np.median(column(rows, 'wages')):.0f} S={world['s']} A={world['a']} "
                  f"wonderkids={world['wonderkids']} mean_ovr={world['mean']}")
    expected = {(s, y, n) for (w, s, y, n, tier) in clubs if tier == 1 and y <= years
                and not (y == 1 and n in {"BR", "AR"})}
    if tables.keys() != expected or len(tables) != 32*years - 4:
        raise ValueError("expected two shipped seeds, 16 top flights except BR and AR in S1")
    for key, rows in tables.items():
        if (sorted(int(r["position"]) for r in rows) != list(range(1, 21))
                or any(r["games"] != "38" or r["ovr"] == "-" for r in rows)):
            raise ValueError(f"incomplete table {key}")
    history(tables, years)
    if crates:
        matches(log, tables, crates)
    else:
        print("Saved division rows only. No match or tactic checks.")


if __name__ == "__main__":
    import sys
    report(Path(sys.argv[1]))
