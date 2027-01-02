"""wboard-11 analysis, on analyze9.py's definitions (CLUB/SACK rows, decile, ratio and SE by seed).
Usage: python3 -I analyze11.py analyze3.py LOGDIR W9_ROWS.gz W8_MANDATE_ROWS.gz OUTDIR"""
import sys, re, gzip, math, collections as C
src = open(sys.argv[1]).read(); LOGS, W9, W8, OUT = sys.argv[2:6]
sys.argv = [sys.argv[0], LOGS]
exec(src[:src.index("RANK = {")])   # kv, ratio, by_seed, fmt, table

FIRST, SEEDS2 = list(range(21, 33)), list(range(51, 59))
SETS = [('seeds 21-32', FIRST), ('seeds 51-58', SEEDS2), ('pooled 20', FIRST + SEEDS2)]
DIVS = ['eng-d1', 'eng-d2', 'pt-d1']
V = [('0', '0.3'), ('1', '0.3'), ('2', '0.3'), ('3', '0.3'), ('2', '0.6'), ('0', '0.6'), ('3', '0.6')]
NAME = {k: 'n=%s λ%s' % k for k in V}
OLD = {('0', '0.3'): 'off_0.3', ('3', '0.3'): 'on_0.3', ('3', '0.6'): 'on_0.6'}

w9 = C.defaultdict(list)
for line in gzip.open(W9, 'rt'):
    name, _, rest = line.rstrip('\n').partition(' ')
    w9[name].append(rest)

def read(key, seed):
    n, lam = key
    if key in OLD:
        lines = w9['edit_V3_%s_%d' % (OLD[key], seed)]
        assert lines, (key, seed)
    else:
        lines = open(f'{LOGS}/computer_{n}_{lam}_{seed}.log').read().splitlines()
        assert 'EXIT 0' in lines and f'SWITCHES money V3 last {n} lambda {lam}' in lines, (key, seed)
    clubs, sacks = {}, []
    for line in lines:
        t = line.split()
        if not t or t[0] not in ('CLUB', 'SACK'): continue
        r = kv(t); assert int(r['seed']) == seed and r['lambda'] == lam
        r['season'] = int(r['season'])
        if t[0] == 'SACK': sacks.append(r)
        elif r['complete'] == 'true' and r['user'] == 'false' and r['season'] <= 5:
            r['decile'] = (int(r['rank']) - 1) * 10 // int(r['clubs']) + 1
            r['fifth'] = (int(r['rank']) - 1) * 5 // int(r['clubs']) + 1
            clubs[(r['comp'], r['season'], r['club'])] = r
    used, outside = [], 0
    for s in sacks:
        k = (s['comp'], s['season'], s['club'])
        if k not in clubs: outside += 1; continue
        s['decile'], s['fifth'] = clubs[k]['decile'], clubs[k]['fifth']
        used.append(s)
    return dict(clubs=list(clubs.values()), sacks=used, outside=outside)

D = {(k, s): read(k, s) for k in V for s in FIRST + SEEDS2}

def counts(key, seeds, ok):
    d = C.OrderedDict()
    for s in seeds:
        r = D[key, s]
        d[s] = [sum(ok(x) for x in r['sacks']), sum(ok(x) for x in r['clubs'])]
    return d
def rate(key, seeds, ok): return ratio(counts(key, seeds, ok))
def diff(a, b, seeds, ok):
    A, B = counts(a, seeds, ok), counts(b, seeds, ok)
    pa, _, _, Na = ratio(A); pb, _, _, Nb = ratio(B)
    d = [(A[s][0] - pa * A[s][1]) / Na - (B[s][0] - pb * B[s][1]) / Nb for s in seeds]
    k = len(d)
    return pa - pb, math.sqrt(k / (k - 1) * sum(x * x for x in d))

GROUPS = [('all', lambda r: True, False)]
GROUPS += [('decile %d' % i, lambda r, i=i: r['decile'] == i, True) for i in range(1, 11)]
GROUPS += [(c, lambda r, c=c: r['comp'] == c, True) for c in DIVS]
GROUPS += [('%s fifth %d' % (c, i), lambda r, c=c, i=i: r['comp'] == c and r['fifth'] == i, False) for c in DIVS for i in range(1, 6)]

def cell(k, seeds, ok, mark):
    p, se, x, n = rate(k, seeds, ok)
    return '%.4f ± %.4f (%d/%d)%s' % (p, se, x, n, ' MISS' if mark and not 0.03 <= p <= 0.08 else '')
def inside(k, seeds, pre):
    sel = [g for g in GROUPS if (g[0].startswith('decile') if pre == 'decile' else g[0] in DIVS)]
    bad = [g[0].replace('decile ', '') for g in sel if not 0.03 <= rate(k, seeds, g[1])[0] <= 0.08]
    return '%d/%d' % (len(sel) - len(bad), len(sel)) + (' (out: %s)' % ', '.join(bad) if bad else '')

def emit(path, fn):
    old = sys.stdout
    with open(f'{OUT}/{path}', 'w') as f:
        sys.stdout = f; fn(); sys.stdout = old

def q1_full():
    for label, seeds in SETS:
        print(f'\n## {label}: sackings per computer club-season ± SE by seed. MISS = decile or division outside 0.03-0.08. Fifth 1 = strongest.\n')
        table(['group'] + [NAME[k] for k in V], [[g] + [cell(k, seeds, ok, m) for k in V] for g, ok, m in GROUPS]
              + [['deciles inside'] + [inside(k, seeds, 'decile') for k in V], ['divisions inside'] + [inside(k, seeds, 'div') for k in V]])
        print(f'\n### {label}: paired differences (first minus second) ± SE from per-seed differences\n')
        P = [(a, b) for a in V[1:3] for b in (V[0], V[3])] + [(V[4], V[0]), (V[4], V[3]), (V[4], V[5]), (V[4], V[6]), (V[4], V[2])]
        table(['group'] + ['%s − %s' % (NAME[a], NAME[b]) for a, b in P],
              [[g] + ['%+.4f ± %.4f' % diff(a, b, seeds, ok) for a, b in P] for g, ok, m in GROUPS])
    print('\nsacks outside counted editions, all variants and seeds:', sum(r['outside'] for r in D.values()))
emit('sackings-full.md', q1_full)

def q1_short():
    K = V
    seeds = SETS[2][1]
    P = [(V[1], V[0]), (V[1], V[3]), (V[2], V[0]), (V[2], V[3]), (V[4], V[5]), (V[4], V[6]), (V[4], V[0])]
    table(['pooled 20 seeds'] + [NAME[k] for k in K], [[g] + [cell(k, seeds, ok, m) for k in K] for g, ok, m in GROUPS])
    print()
    table(['difference, pooled 20'] + ['%s − %s' % (NAME[a], NAME[b]) for a, b in P],
          [[g] + ['%+.4f ± %.4f' % diff(a, b, seeds, ok) for a, b in P] for g, ok, m in GROUPS if 'fifth' not in g and ('decile' not in g or g in ('decile 9', 'decile 10'))])
    print()
    table(['goal 0.03-0.08', 'set'] + [NAME[k] for k in V],
          [[what, label] + [inside(k, s, p) for k in V] for p, what in (('decile', 'deciles inside'), ('div', 'divisions inside')) for label, s in SETS])
emit('q1-short.md', q1_short)

# ---------- Q2
def kvs(line): t = line.split(); return dict(zip(t[1::2], t[2::2]))
def load(n, seeds):
    rows, eds, missing = [], [], 0
    for s in seeds:
        text = open(f'{LOGS}/mandates_{n}_{s}.log').read()
        assert '\nEXIT 0' in text and f'SWITCHES money V3 last {n} lambda unset' in text, (n, s)
        summ = C.Counter()
        mine = []
        for line in text.splitlines():
            if line.startswith('MANDATE '): mine.append(kvs(line))
            elif line.startswith('MANDATE_EDITION '): eds.append(kvs(line))
            elif line.startswith('MANDATE_MISSING '): missing += 1
            m = re.match(r'MANDATE_SUMMARY run_season \d+ mandates (\d+)', line)
            if m: summ['n'] += int(m[1])
        assert summ['n'] == len(mine), (n, s)
        rows += mine
    return rows, eds, missing
def share(rows, ok):
    d = C.defaultdict(lambda: [0, 0])
    for r in rows:
        if ok(r): d[r['seed']][1] += 1; d[r['seed']][0] += r['met'] == 'true'
    return ratio(d)
fifth = lambda r: (int(r['rank']) - 1) * 5 // int(r['clubs']) + 1
MSETS = [('21-32', list(range(21, 33))), ('33-40', list(range(33, 41)))]
M = {(n, s): load(n, seeds) for n in '0123' for s, seeds in MSETS}
leagues = sorted({r['league'] for v in M.values() for r in v[0]})
G = [('all leagues', lambda r: True)] + [(l, lambda r, l=l: r['league'] == l) for l in leagues]
def vals(rows, ok):
    return [share(rows, lambda r: ok(r) and fifth(r) == f) for f in range(1, 6)]
def q2(full):
    out, goals = [], []
    for n in '0123':
        for name, ok in G:
            per = []
            for s, _ in MSETS:
                rows = M[n, s][0]
                v = vals(rows, ok); a = share(rows, ok)
                gap = 100 * (max(x[0] for x in v) - min(x[0] for x in v))
                per.append((v, a, gap))
                bad = ['fifth %d %.4f' % (i + 1, x[0]) for i, x in enumerate(v) if not 0.55 <= x[0] <= 0.75]
                if gap > 15: bad.append('gap %.1f' % gap)
                goals.append(['n=' + n, name, s, '; '.join(bad) or 'met'])
                if full:
                    out.append(['n=' + n, name, s] + ['%.4f ± %.4f (%d/%d)' % x for x in v + [a]] + ['%.1f' % gap])
            if not full:
                mk = lambda p: '' if 0.55 <= p <= 0.75 else '*'
                out.append(['n=' + n, name] + [' / '.join('%.4f%s' % (per[j][0][i][0], mk(per[j][0][i][0])) for j in (0, 1)) for i in range(5)]
                           + [' / '.join('%.4f' % p[1][0] for p in per), ' / '.join('%.1f%s' % (p[2], '*' if p[2] > 15 else '') for p in per)])
    head = ['n', 'league'] + (['seeds'] if full else []) + ['fifth 1 (strongest)', 'fifth 2', 'fifth 3', 'fifth 4', 'fifth 5', 'all', 'max gap, points']
    table(head, out)
    print('\n### Goals missed (share outside 0.55-0.75, or gap above 15 points)\n')
    table(['n', 'league', 'seeds', 'misses'], [g for g in goals if full or g[3] != 'met'])
emit('mandates-full.md', lambda: q2(True))
emit('q2-short.md', lambda: q2(False))

def extra():
    for s, seeds in MSETS:
        print(f'\n### lowest place asked (all editions as first set), seeds {s}\n')
        res = []
        for l in leagues:
            row = [l]
            for n in '0123':
                eds = [e for e in M[n, s][1] if e['league'] == l]
                t = [(int(x), int(e['clubs'])) for e in eds for x in e['targets_by_rank'].split(',') if x != '-']
                row.append('%d of %s (last place asked %d/%d)' % (max(x for x, _ in t), '/'.join(sorted({e['clubs'] for e in eds})), sum(x == c for x, c in t), len(t)))
            res.append(row)
        table(['league'] + ['n=' + n for n in '0123'], res)
        for n in '0123':
            rows, eds, missing = M[n, s]
            a = share(rows, lambda r: True)
            print(f"n={n} {s}: completed mandates {len(rows)}, met {a[2]}; MANDATE_MISSING {missing}; no rank {sum(r['rank'] == '-' for r in rows)}")
    old = C.defaultdict(list)
    for line in gzip.open(W8, 'rt'):
        name, _, rest = line.rstrip('\n').partition(' ')
        if rest.startswith(('MANDATE ', 'MANDATE_EDITION ', 'MANDATE_SUMMARY ')): old[name].append(rest)
    same = 0
    for s in range(21, 41):
        new = [l for l in open(f'{LOGS}/mandates_3_{s}.log').read().splitlines() if l.startswith(('MANDATE ', 'MANDATE_EDITION ', 'MANDATE_SUMMARY '))]
        same += new == old[f'mandates_{s}.log'] and bool(new)
    print(f'\nn=3 mandate seeds whose MANDATE/EDITION/SUMMARY lines equal wboard-8 rows: {same} of 20')
emit('checks.md', extra)
