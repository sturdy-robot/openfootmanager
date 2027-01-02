"""Match-model and forecast tables for today's and the fitted constants, using board_fit.py's functions."""
import sys, json, math, collections
sys.path.insert(0, sys.argv[1]); import board_fit as bf
import numpy as np

C = {'today': json.load(open('today.json')), 'fitted': json.load(open('fitted.json'))}
BANDS = ['< -4', '-4 to -1.5', '-1.5 to 1.5', '1.5 to 4', '>= 4']

def clustered(vals):
    r = np.array([v for _, v in vals]); m = r.mean(); d = collections.defaultdict(float)
    for k, v in vals: d[k] += v - m
    g = len(d)
    return m, math.sqrt(sum(x * x for x in d.values()) * g / (g - 1)) / len(r), len(r), g

for rng in ['33-40', '21-32']:
    matches, editions = bf.parse([f'rows/everything-{rng}.txt'])
    for name, c in C.items():
        b, h, nu = bf.model_for(c, 'engine'); ll = []; cells = collections.defaultdict(list)
        pred = collections.Counter(); act = collections.Counter()
        for row, home, away in bf.kick_off_rows(matches):
            assert row['mechanism'] == 'engine'
            hg, ag = bf.score(row); odds = bf.odds(b, h, nu, home - away)
            outcome = 0 if hg > ag else 1 if hg == ag else 2
            ll.append(-math.log(odds[outcome])); pred['H'] += odds[0]; pred['D'] += odds[1]
            act['H'] += outcome == 0; act['D'] += outcome == 1
            hx, ax = bf.expected_points(b, h, nu, home, away); hp, ap = bf.match_points(hg, ag)
            key = (row['seed'], row['scope'], row['comp'], row['edition'], row['fixture'])
            for gap, res in ((home - away, hp - hx), (away - home, ap - ax)):
                i = next(i for i, (lo, hi) in enumerate(bf.GAP_BANDS) if lo <= gap < hi)
                for cell in ((row['comp'], BANDS[i]), (row['comp'], 'all'), ('pooled', BANDS[i])):
                    cells[cell].append((key, float(res)))
        n = len(ll)
        print(f"MODEL {rng} {name}: b {b:.4f} h {h:.4f} nu {nu:.4f} matches {n} logloss {np.mean(ll):.5f} "
              f"home actual {act['H']/n:.4f} pred {pred['H']/n:.4f} draw actual {act['D']/n:.4f} pred {pred['D']/n:.4f}")
        for comp in ['pooled', 'eng-d1', 'eng-d2', 'pt-d1']:
            for band in BANDS + ([] if comp == 'pooled' else ['all']):
                mean, se, sides, groups = clustered(cells[(comp, band)])
                print(f"CELL {rng} {name} {comp} | {band} | {mean:+.4f} | se {se:.4f} | matches {groups} | sides {sides} | "
                      f"{'PASS' if abs(mean) <= 0.05 else 'FAIL'}")
    for name, c in C.items():
        records = bf.club_seasons(c, matches, editions)
        for comp in ['all', 'eng-d1', 'eng-d2', 'pt-d1']:
            part = {k: r for k, r in records.items() if comp == 'all' or r['row']['comp'] == comp}
            own_rho, pairs = bf.fit_rho(part)
            err = np.array([r['actual'] - r['forecast'] - c['rho'] * (r['last_gap'] or 0) * r['games'] for r in part.values()])
            spread, count = bf.fit_sigma(part, c['rho'])
            own_sigma, _ = bf.fit_sigma(part, own_rho)
            print(f"FC {rng} {name} {comp}: rho {c['rho']:.4f} sigma {c['sigma']:.3f} | mean err {err.mean():+.3f} "
                  f"rmse {math.sqrt((err**2).mean()):.3f} spread {spread:.3f} | own-fit rho {own_rho:.4f} ({pairs} pairs) "
                  f"sigma {own_sigma:.3f} club-seasons {count}")
    # today's constants must reproduce the forecast the game stored
    forecast = bf.forecast_points(C['today'], matches, editions)
    diff = [abs(forecast[bf.edition_key(r) + (r['club'],)] - float(r['ovr_points'])) for r in editions]
    print(f"CHECK {rng}: recomputed(today) vs stored ovr_points: rows {len(diff)} max {max(diff):.4f} over0.01 {sum(d > 0.01 for d in diff)}")
print('GR coefficients today', json.dumps(C['today']['gr']))
print('GR coefficients fitted', json.dumps(C['fitted']['gr']))
