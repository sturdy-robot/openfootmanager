"""wboard-8 analysis: analyze3.py's readers and definitions, the as-built charge rule.
Usage: python3 -I analyze8.py analyze3.py LOGDIR"""
import sys, glob, re, collections as C
src = open(sys.argv[1]).read()
LOGS = sys.argv[2]
sys.argv = [sys.argv[0], LOGS]
exec(src[:src.index("if 'q1' in want or")])

def week(t, variant):
    """As built: cash always counts; wages above 110% (Critical) only if not carried."""
    (_, date, club, stint, due, used, bill, budget, bal, net, runway, w, c, overall, charged) = t
    carries = int(net) >= 0 or (runway != '-' and int(runway) > 12)
    we = w if w == 'Critical' and not carries else 'Stable'
    level = max(RANK[we], RANK[c])
    assert level == RANK[charged], t
    due = int(due)
    assert due == 0 or due <= {0: 0, 2: 2, 3: 4}[level], t
    CHECKED['built'] += 1
    cause = None
    if level:
        cause = 'both' if RANK[we] == RANK[c] else 'cash' if RANK[c] > RANK[we] else 'wages above 110%'
    return dict(date=date, club=club, stint=int(stint), due=due, used=int(used), bal=int(bal), net=int(net), cause=cause)

K = ('V9', '0.3')
SETS = [('seeds 21-32', list(range(21, 33))), ('apart seeds 51-58', list(range(51, 59)))]
R = {label: computer(seeds)[K] for label, seeds in SETS}
for label, seeds in SETS:
    assert R[label]['nseeds'] == len(seeds), 'seeds missing'
R['pooled 20 seeds'] = dict(clubs=R[SETS[0][0]]['clubs'] + R[SETS[1][0]]['clubs'], sacks=R[SETS[0][0]]['sacks'] + R[SETS[1][0]]['sacks'], outside=R[SETS[0][0]]['outside'] + R[SETS[1][0]]['outside'])
labels = list(R)

def cell(res, key, val, mark):
    p, se, x, n = rate(res, key, val)
    return "%.4f ± %.4f (%d/%d)%s" % (p, se, x, n, ('' if 0.03 <= p <= 0.08 else ' MISS') if mark else '')

print('## Q1. Computer clubs: sackings per club-season ± SE by seed (sackings/club-seasons). MISS = decile outside 0.03-0.08\n')
rows = [['decile %d%s' % (d, ' (strongest)' if d == 1 else '')] + [cell(R[l], 'decile', d, True) for l in labels] for d in range(1, 11)]
rows.append(['**deciles inside**'] + ['%d/10' % -score(R[l])[0] for l in labels])
rows += [[c] + [cell(R[l], 'comp', c, False) for l in labels] for c in ('eng-d1', 'eng-d2', 'pt-d1')]
rows += [['season %d' % s] + [cell(R[l], 'season', s, False) for l in labels] for s in range(1, 6)]
rows.append(['all'] + [cell(R[l], None, None, False) for l in labels])
table(['group'] + labels, rows)

print('\n### Causes: points of fall since last satisfied, over sacked spells (share)\n')
out = []
for l in labels:
    s = R[l]['sacks']
    tot = {c: sum(-min(0, int(x[c])) for x in s) for c in ('results', 'finance', 'review')}
    T = sum(tot.values()) or 1
    big = C.Counter(max(tot, key=lambda c: -min(0, int(x[c]))) for x in s)
    out.append([l, len(s)] + ['%d (%.3f)' % (tot[c], tot[c] / T) for c in tot] + [sum(int(x['drift']) for x in s),
               '%d / %d / %d' % (big['results'], big['finance'], big['review']), sum(x['interim'] == 'true' for x in s),
               sum(x['oncourse'] == 'true' for x in s), R[l]['outside']])
table(['set', 'sackings', 'results', 'finance', 'review', 'drift', 'largest: results/finance/review', 'stand-ins', 'on course', 'outside counted editions'], out)

print('\n### Share of club-seasons charged ± SE by seed\n')
table(['set', 'charged at all', 'charged to the full 15', 'points: wages above 110%', 'points: cash', 'points: both', 'no weekly reading'],
      [[l, fmt(ratio(by_seed(R[l]['clubs'], lambda c: c['m']['charged']))), fmt(ratio(by_seed(R[l]['clubs'], lambda c: c['m']['full'])))]
       + [sum(c['m']['pts'][g] for c in R[l]['clubs']) for g in ('wages above 110%', 'cash', 'both')]
       + [sum(not c['weeks'] for c in R[l]['clubs'])] for l in labels])
print('\nweekly rows checked against the as-built rule and charge sizes:', dict(CHECKED))

# ---------- Q2
def kvs(line): t = line.split(); return dict(zip(t[1::2], t[2::2]))
def load(seeds):
    rows, eds, summ, missing = [], [], C.Counter(), []
    for s in seeds:
        text = open(f'{LOGS}/mandates_{s}.log').read()
        assert '\nEXIT 0' in text, s
        for line in text.splitlines():
            if line.startswith('MANDATE '): rows.append(kvs(line))
            elif line.startswith('MANDATE_EDITION '): eds.append(kvs(line))
            elif line.startswith('MANDATE_MISSING '): missing.append(line)
    return rows, eds, missing

def share(rows, ok=lambda r: True):
    d = C.defaultdict(lambda: [0, 0])
    for r in rows:
        if ok(r): d[r['seed']][1] += 1; d[r['seed']][0] += r['met'] == 'true'
    return ratio(d)
fifth = lambda r: (int(r['rank']) - 1) * 5 // int(r['clubs']) + 1

for label, seeds in [('seeds 21-32', list(range(21, 33))), ('apart seeds 33-40', list(range(33, 41)))]:
    rows, eds, missing = load(seeds)
    print(f'\n## Q2. Mandates met, {label}: {len(rows)} completed mandates; share met ± SE by seed (met/mandates). MISS = fifth outside 0.55-0.75\n')
    leagues = sorted({r['league'] for r in rows})
    def c(ok, mark=False):
        p, se, x, n = share(rows, ok)
        if not n: return '-'
        return '%.4f ± %.4f (%d/%d)%s' % (p, se, x, n, ' MISS' if mark and not 0.55 <= p <= 0.75 else '')
    def gap(ok):
        ps = [share(rows, lambda r: ok(r) and r['rank'] != '-' and fifth(r) == f)[0] for f in range(1, 6)]
        g = 100 * (max(ps) - min(ps))
        return '%.1f%s' % (g, '' if g <= 15 else ' MISS')
    out = []
    for name, ok in [('all leagues', lambda r: True)] + [(l, lambda r, l=l: r['league'] == l) for l in leagues] + [('season %d' % s, lambda r, s=s: r['run_season'] == str(s)) for s in (1, 2, 3)]:
        out.append([name] + [c(lambda r: ok(r) and r['rank'] != '-' and fifth(r) == f, True) for f in range(1, 6)] + [c(ok), gap(ok)])
    table(['group', 'fifth 1 (strongest)', 'fifth 2', 'fifth 3', 'fifth 4', 'fifth 5', 'all', 'max gap, points'], out)
    # asked for last place
    print(f'\n### Asked for the table\'s last place, {label}\n')
    done = sum(r['target'] == r['clubs'] for r in rows)
    asked = [(e, t) for e in eds for t in e['targets_by_rank'].split(',')]
    print(f"completed mandates with target == clubs: {done} of {len(rows)}; without a place target: {sum(r['target'] == '-' for r in rows)}")
    print(f"all editions as first set (includes unfinished): {sum(t == e['clubs'] for e, t in asked)} of {len(asked)} club targets; {len(eds)} editions; MANDATE_MISSING {len(missing)}; no rank {sum(r['rank'] == '-' for r in rows)}")
    low = C.Counter((e['league'], int(e['clubs'])) for e in eds)
    mx = C.defaultdict(int)
    for e, t in asked:
        if t != '-': mx[(e['league'], int(e['clubs']))] = max(mx[(e['league'], int(e['clubs']))], int(t))
    table(['league', 'clubs', 'editions', 'lowest place asked'], [[l, n, low[(l, n)], mx[(l, n)]] for l, n in sorted(low)])
    # pooled figures as MANDATE_SUMMARY prints them, summed from the per-seed summaries
    print('\nrows recomputed vs the per-seed MANDATE_SUMMARY lines:')
    got = C.Counter(); want = C.Counter()
    for s in seeds:
        for line in open(f'{LOGS}/mandates_{s}.log'):
            m = re.match(r'MANDATE_SUMMARY (run_season|ovr_rank_fifth) (\d+) mandates (\d+) met ([\d.]+)', line)
            if m:
                key = (m[1], int(m[2])); want[key + ('n',)] += int(m[3]); want[key + ('met',)] += round(float(m[4]) * int(m[3]))
    for r in rows:
        for key in [('run_season', int(r['run_season']))] + ([('ovr_rank_fifth', fifth(r))] if r['rank'] != '-' else []):
            got[key + ('n',)] += 1; got[key + ('met',)] += r['met'] == 'true'
    # each per-seed share is printed to 3 decimals and rounds back to its exact count
    diff = {k: (got[k], want[k]) for k in set(got) | set(want) if got[k] != want[k]}
    print('mandate counts and met counts agree' if not diff else f'DIFFER {diff}')
