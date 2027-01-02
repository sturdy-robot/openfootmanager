"""wboard-6: the user's manager, V2 and V3. Usage: python3 -I analyze4.py LOGDIR
Mark definitions are wboard-3's analyze3.py (marks/users/week), imported unchanged by exec."""
import sys, os, re, collections as C
from statistics import median, mean
here = os.path.dirname(os.path.abspath(__file__))
src = open(os.path.join(here, 'analyze3.py')).read()
src = src[:src.index("if 'q1' in want or")]
exec(src)

VS = ['V2', 'V3']
def complete(v, seeds):
    for s in seeds:
        try:
            if '\nEXIT 0' not in open(f'{D}/user_{v}_0.3_{s}.log').read(): return False
        except FileNotFoundError: return False
    return True
SETS = [('seeds 21-32', range(21, 33)), ('seeds 33-44', range(33, 45)), ('pooled seeds 21-44', range(21, 45))]
SETS = [(l, s) for l, s in SETS if all(complete(v, s) for v in VS)]
def num(r, k): return None if r.get(k, '-') == '-' else float(r[k])
def small(r): return r['seniors'] != '-' and int(r['seniors']) < 18
def full(r): return r['seniors'] != '-' and int(r['seniors']) >= 18

for label, seeds in SETS:
    U = {v: users(v, seeds) for v in VS}
    for v in VS: assert len(U[v]) == 30 * len(seeds), (v, len(U[v]))
    for filt, ok in [('all seasons', lambda r: True), ('only seasons with 18+ seniors', full)]:
        M = {v: marks(U[v], ok) for v in VS}
        if filt != 'all seasons':
            # on course, by the sacking season's seniors (analyze3 left it out here)
            for v in VS:
                pool = [c for c in U[v] if c['sack'] and c['sk'] in {int(r['season']) for r in c['seasons'] if ok(r)}]
                M[v][0] = M[v][0][:3] + (ratio(by_seed(pool, lambda c: c['sack']['oncourse'] == 'true')),)
        print(f"\n### Q1 marks, {label}, {filt}\n")
        table(['mark', 'target'] + VS, [[n, '0' if hi == 0 else '≤%.2f' % hi if lo == 0 else '%.2f-%.2f' % (lo, hi)] + ['%s %s' % (fmt(M[v][i][3]), verdict(lo, hi, M[v][i][3])) for v in VS] for i, (n, lo, hi, _) in enumerate(M[VS[0]])])

    print(f"\n### Q2 sackings within 5 seasons, {label}\n")
    rows = [['sacked within 5 seasons'] + [fmt(ratio(by_seed(U[v], lambda c: c['sk'] is not None))) for v in VS]]
    for k in range(1, 6):
        rows.append([f'sacked in season {k} (share of careers)'] + [fmt(ratio(by_seed(U[v], lambda c: c['sk'] == k))) for v in VS])
    for x in ('results', 'finance', 'review'):
        cells = []
        for v in VS:
            S = [c for c in U[v] if c['sack']]
            d = C.defaultdict(lambda: [0, 0])
            for c in S:
                d[c['seed']][0] += -min(0, int(c['sack'][x]))
                d[c['seed']][1] += sum(-min(0, int(c['sack'][y])) for y in ('results', 'finance', 'review'))
            cells.append(fmt(ratio(d)))
        rows.append([f'{x}: share of points fallen since last satisfied'] + cells)
        rows.append([f'largest cause is {x} (ties: results, finance, review)'] + [fmt(ratio(by_seed([c for c in U[v] if c['sack']], lambda c: max(('results', 'finance', 'review'), key=lambda y: -min(0, int(c['sack'][y]))) == x))) for v in VS])
    rows.append(['drift, sum of points'] + [sum(int(c['sack']['drift']) for c in U[v] if c['sack']) for v in VS])
    table(['measure'] + VS, rows)

    print(f"\n### Q3 under 18 seniors, {label}\n")
    # every season he was in charge of at its first match, the sacking season included
    for v in VS:
        seasons = []
        for c in U[v]:
            for r in c['seasons']:
                k = int(r['season'])
                if c['sk'] is not None and k > c['sk']: continue
                if r['seniors'] == '-': continue
                seasons.append(dict(seed=c['seed'], r=r, c=c, k=k, decile=c['decile'], n=int(r['seniors']), sacked=c['sk'] == k))
        print(f"\n{v}: how common (share of seasons in post with < 18 seniors at first match)\n")
        out = [['all', fmt(ratio(by_seed(seasons, lambda s: s['n'] < 18))), median(s['n'] for s in seasons)]]
        for k in range(1, 6):
            p = [s for s in seasons if s['k'] == k]
            out.append([f'season {k}', fmt(ratio(by_seed(p, lambda s: s['n'] < 18))), median(s['n'] for s in p)])
        for lab, ds in [('deciles 1-3', (1, 2, 3)), ('deciles 4-7', (4, 5, 6, 7)), ('deciles 8-10', (8, 9, 10))]:
            p = [s for s in seasons if s['decile'] in ds]
            out.append([lab, fmt(ratio(by_seed(p, lambda s: s['n'] < 18))), median(s['n'] for s in p)])
        table(['group', 'share < 18 ± SE', 'median seniors'], out)
        print(f"\n{v}: under 18 against 18+\n")
        groups = [('< 18', [s for s in seasons if s['n'] < 18]), ('18+', [s for s in seasons if s['n'] >= 18])]
        def meanse(p, f):
            d = C.defaultdict(lambda: [0, 0])
            for s in p:
                x = f(s)
                if x is not None: d[s['seed']][0] += x; d[s['seed']][1] += 1
            t = ratio(d)
            return "%.3f ± %.3f (n %d)" % (t[0], t[1], t[3]) if t[3] else '-'
        done = lambda p: [s for s in p if s['r']['points'] != '-']
        sk = lambda p: [s for s in p if s['sacked']]
        def fall(x): return lambda s: -min(0, int(s['c']['sack'][x]))
        rows = [
            ['seasons'] + [len(p) for _, p in groups],
            ['sacked in this season'] + [fmt(ratio(by_seed(p, lambda s: s['sacked']))) for _, p in groups],
            ['mandate met (final table)'] + [fmt(ratio(by_seed(done(p), lambda s: s['r']['met'] == 'true'))) for _, p in groups],
            ['>= 13 points under request'] + [fmt(ratio(by_seed(done(p), lambda s: s['r']['short'] >= 13))) for _, p in groups],
            ['mean shortfall, points'] + [meanse(p, lambda s: s['r']['short']) for _, p in groups],
            ['mean requested points'] + [meanse(p, lambda s: num(s['r'], 'requested')) for _, p in groups],
            ['mean points won'] + [meanse(p, lambda s: num(s['r'], 'points')) for _, p in groups],
            ['mean place'] + [meanse(p, lambda s: num(s['r'], 'place')) for _, p in groups],
            ['mean satisfaction at season close'] + [meanse(p, lambda s: num(s['r'], 'satend')) for _, p in groups],
        ]
        for x in ('results', 'finance', 'review', 'drift'):
            f = fall(x) if x != 'drift' else (lambda s: int(s['c']['sack']['drift']))
            rows.append([f'sackings in this group: mean {x}'] + [meanse(sk(p), f) for _, p in groups])
        table(['measure', '< 18', '18+'], rows)
        # same club strength and season number, to separate "thin squad" from "late season"
        print(f"\n{v}: sacked in the season, by season number\n")
        table(['season', '< 18', '18+'], [[k] + [fmt(ratio(by_seed([s for s in p if s['k'] == k], lambda s: s['sacked']))) for _, p in groups] for k in range(1, 6)])
print('\nweekly rows checked against the variant definition:', dict(CHECKED))
