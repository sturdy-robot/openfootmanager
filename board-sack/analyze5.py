"""wboard-5 analysis: analyze3.py's readers and definitions, this job's tables.
Usage: python3 -I analyze5.py analyze3.py LOGDIR"""
import sys, collections as C
src = open(sys.argv[1]).read()
sys.argv = [sys.argv[0], sys.argv[2]]
exec(src[:src.index("if 'q1' in want or")])

SETS = [('seeds 21-32', range(21, 33)), ('holdout seeds 51-58', range(51, 59))]
R = {label: computer(seeds) for label, seeds in SETS}
V = [('V0', '0.3'), ('V2', '0.3'), ('V3', '0.3')]
names = [v for v, _ in V]

def cell(res, key, val, mark):
    p, se, x, n = rate(res, key, val)
    return "%.4f ± %.4f (%d/%d)%s" % (p, se, x, n, ('' if 0.03 <= p <= 0.08 else ' MISS') if mark else '')

print('## Q1. Sackings per club-season ± SE by seed (sackings/club-seasons). MISS = decile outside 0.03-0.08')
for label, _ in SETS:
    res = R[label]
    assert all(res[k]['nseeds'] == len(dict(SETS)[label]) for k in V), 'seeds missing'
    print(f'\n### {label}\n')
    rows = [['decile %d%s' % (d, ' (strongest)' if d == 1 else '')] + [cell(res[k], 'decile', d, True) for k in V] for d in range(1, 11)]
    rows.append(['**deciles inside**'] + ['%d/10' % -score(res[k])[0] for k in V])
    rows += [[comp] + [cell(res[k], 'comp', comp, False) for k in V] for comp in ('eng-d1', 'eng-d2', 'pt-d1')]
    rows += [['season %d' % s] + [cell(res[k], 'season', s, False) for k in V] for s in range(1, 6)]
    rows.append(['all'] + [cell(res[k], None, None, False) for k in V])
    table(['group'] + names, rows)

print('\n## Q2. What the sackings came from, and who was charged')
for label, _ in SETS:
    res = R[label]
    print(f'\n### {label}: points of fall since last satisfied, over sacked spells (share)\n')
    out = []
    for k in V:
        s = res[k]['sacks']
        tot = {c: sum(-min(0, int(x[c])) for x in s) for c in ('results', 'finance', 'review')}
        T = sum(tot.values()) or 1
        big = C.Counter(max(tot, key=lambda c: -min(0, int(x[c]))) for x in s)
        out.append([k[0], len(s)] + ['%d (%.3f)' % (tot[c], tot[c] / T) for c in tot] + [sum(int(x['drift']) for x in s),
                   '%d / %d / %d' % (big['results'], big['finance'], big['review']), sum(x['interim'] == 'true' for x in s),
                   sum(x['oncourse'] == 'true' for x in s), res[k]['outside']])
    table(['variant', 'sackings', 'results', 'finance', 'review', 'drift', 'largest: results/finance/review', 'stand-ins', 'on course', 'outside counted editions'], out)
    print(f'\n### {label}: share of club-seasons charged ± SE by seed\n')
    table(['variant', 'charged at all', 'charged to the full 15'],
          [[k[0], fmt(ratio(by_seed(res[k]['clubs'], lambda c: c['m']['charged']))), fmt(ratio(by_seed(res[k]['clubs'], lambda c: c['m']['full'])))] for k in V])
    print()
    for k in V:
        tot = C.Counter()
        for c in res[k]['clubs']: tot.update(c['m']['pts'])
        T = sum(tot.values()) or 1
        print(f"{k[0]} points charged by the week's cause:", ', '.join('%s %d (%.3f)' % (g, tot[g], tot[g] / T) for g in CAUSES))
    print('club-seasons with no weekly reading:', {k[0]: sum(not c['weeks'] for c in res[k]['clubs']) for k in V})

pooled = {k: dict(clubs=[c for l, _ in SETS for c in R[l][k]['clubs']], fired={a: b for l, _ in SETS for a, b in R[l][k]['fired'].items()}) for k in V}
print('\n## Q3. Clubs with a negative balance for a whole season, both seed sets pooled (seeds 21-32 and 51-58)')
def q3(title, cohort):
    print(f'\n### {title}\n')
    out = []
    for k in V:
        P = pooled[k]
        neg = [c for c in P['clubs'] if cohort(c)]
        have = [c for c in neg if c['weeks']]
        for c in have:
            c['stint'] = min(c['weeks'], key=lambda w: w['date'])['stint']
            c['his15'] = any(w['stint'] == c['stint'] and w['due'] and w['used'] >= 15 for w in c['weeks'])
        nxt = [c for c in have if c['season'] <= 4 and c['next_close']]
        out.append([k[0], '%d of %d' % (len(neg), len(P['clubs'])), len(neg) - len(have),
                    fmt(ratio(by_seed(have, lambda c: c['his15']))),
                    fmt(ratio(by_seed(nxt, lambda c: P['fired'].get((c['seed'], c['stint']), '9999') <= c['next_close']))),
                    fmt(ratio(by_seed(have, lambda c: c['m']['charged'])))])
    table(['variant', 'club-seasons in cohort', 'no weekly reading', 'manager charged the full 15', 'manager sacked in that season or the next (seasons 1-4)', 'club charged at all'], out)
q3('Asked: highest daily balance since the previous close below zero', lambda c: c['maxbal'] is not None and c['maxbal'] < 0)
q3('EXTRA, not asked: half or more of weekly readings below zero', lambda c: bool(c['weeks']) and 2 * sum(w['bal'] < 0 for w in c['weeks']) >= len(c['weeks']))
q3('EXTRA, not asked: any weekly reading below zero', lambda c: any(w['bal'] < 0 for w in c['weeks']))
print('\nweekly rows checked against the variant definition and the charge sizes:', dict(CHECKED))
