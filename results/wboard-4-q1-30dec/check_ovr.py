"""Which edition tables have a recomputed today's forecast that differs from the stored ovr_points."""
import sys, json, collections
sys.path.insert(0, sys.argv[1]); import board_fit as bf
m, e = bf.parse(['rows/everything-33-40.txt']); f = bf.forecast_points(json.load(open('today.json')), m, e)
bad = collections.Counter()
for r in e:
    if abs(f[bf.edition_key(r) + (r['club'],)] - float(r['ovr_points'])) > 0.01:
        bad[(r['seed'], r['comp'], r['edition'])] += 1
print(bad)
for k in bad:
    rs = [r for r in e if (r['seed'], r['comp'], r['edition']) == k]
    clubs = {x['home'] for x in m if (x['seed'], x['comp'], x['edition']) == k}
    print(k, 'edition rows', len(rs), 'clubs in matches', len(clubs), 'without edition row', clubs - {r['club'] for r in rs})
