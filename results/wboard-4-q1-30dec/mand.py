"""Share of mandates met by Club OVR rank fifth and run season, from MANDATE rows (.txt or .txt.gz)."""
import sys, gzip, collections
for path in sys.argv[1:]:
    op = gzip.open if path.endswith('.gz') else open
    rows = []
    for line in op(path, 'rt'):
        t = line.split()
        if t and t[0] == 'MANDATE':
            rows.append(dict(zip(t[1::2], t[2::2])))
    tally = collections.defaultdict(lambda: [0, 0])
    for r in rows:
        fifth = (int(r['rank']) - 1) * 5 // int(r['clubs']) + 1
        for key in ((str(fifth), r['run_season']), (str(fifth), 'all'), ('all', r['run_season']), ('all', 'all')):
            tally[key][0] += r['met'] == 'true'; tally[key][1] += 1
    print('##', path, 'mandates', len(rows), 'editions scored', len({(r['seed'], r['league'], r['season']) for r in rows}))
    print('leagues', dict(collections.Counter(r['league'] for r in rows)))
    seasons = sorted({r['run_season'] for r in rows})
    for f in ['1', '2', '3', '4', '5', 'all']:
        print(f'fifth {f}: ' + '  '.join(f"s{s} {100*tally[(f,s)][0]/tally[(f,s)][1]:.1f}% ({tally[(f,s)][0]}/{tally[(f,s)][1]})" for s in seasons + ['all']))
    shares = [100 * tally[(f, 'all')][0] / tally[(f, 'all')][1] for f in '12345']
    print(f"MARK every fifth 55-75: {'PASS' if all(55 <= s <= 75 for s in shares) else 'FAIL'}; "
          f"spread {max(shares)-min(shares):.1f} points (<=15): {'PASS' if max(shares)-min(shares) <= 15 else 'FAIL'}")
