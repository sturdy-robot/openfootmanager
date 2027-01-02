"""wboard-9 analysis: analyze3.py's readers' definitions (CLUB/SACK, decile, ratio SE by seed),
with a CAP dimension in the log names. Usage: python3 -I analyze9.py analyze3.py LOGDIR"""
import sys, re, glob, math, os, collections as C
src = open(sys.argv[1]).read(); LOGS = sys.argv[2]
sys.argv = [sys.argv[0], LOGS]
exec(src[:src.index("RANK = {")])   # kv, ratio, by_seed, fmt, table

V = {'a': ('V3','on','0.3'), 'b': ('V3','off','0.3'), 'c': ('V2','on','0.3'), 'd': ('V2','off','0.3'),
     'e': ('V3','on','0.4'), 'f': ('V3','on','0.5'), 'g': ('V3','on','0.6'), 'h': ('V2','on','0.5')}
NAME = {k: '(%s) %s %s %s' % (k, m, 'CAP' if c == 'on' else 'no CAP', l) for k, (m, c, l) in V.items()}
FIRST, SEEDS2 = list(range(21, 33)), list(range(51, 59))
SETS = [('seeds 21-32', FIRST), ('seeds 51-58', SEEDS2), ('pooled 20 seeds', FIRST + SEEDS2)]
DIVS = ['eng-d1', 'eng-d2', 'pt-d1']
RANK = {'Stable': 0, 'Watch': 0, 'Warning': 2, 'Critical': 3}
CHECKED = C.Counter()

def week(t, money):
    (_, date, club, stint, due, used, bill, budget, bal, net, runway, w, c, overall, charged) = t
    carries = int(net) >= 0 or (runway != '-' and int(runway) > 12)
    we = w if money == 'V3' and w == 'Critical' and not carries else 'Stable'
    level = max(RANK[we], RANK[c])
    assert level == RANK[charged], (money, t)
    assert int(due) == 0 or int(due) <= {0: 0, 2: 2, 3: 4}[level], (money, t)
    CHECKED[money] += 1

def read(key, seed):
    money, cap, lam = V[key]
    f = f'{LOGS}/edit_{money}_{cap}_{lam}_{seed}.log'
    text = open(f).read()
    assert '\nEXIT 0' in text, f
    assert f'SWITCHES money {money} cap {cap} lambda {lam}\n' in text, f
    clubs, sacks, extra = {}, [], {}
    for line in text.splitlines():
        t = line.split()
        if not t: continue
        if t[0] in ('CLUB', 'SACK'):
            r = kv(t); r['seed'] = seed; r['season'] = int(r['season'])
            if t[0] == 'SACK': sacks.append(r)
            elif r['complete'] == 'true' and r['user'] == 'false' and r['season'] <= 5:
                r['decile'] = (int(r['rank']) - 1) * 10 // int(r['clubs']) + 1
                r['fifth'] = (int(r['rank']) - 1) * 5 // int(r['clubs']) + 1
                clubs[(r['comp'], r['season'], r['club'])] = r
        elif t[0] == 'SACKX' and t[5] != 'none':
            r = kv(t); extra[int(r['stint'])] = r
        elif t[0] == 'FIRED':
            r = kv(t); extra.setdefault(('date', r['club'], r['date']), int(r['stint']))
        elif t[0] == 'WEEK':
            week(t, money)
    used, outside = [], 0
    for s in sacks:
        k = (s['comp'], s['season'], s['club'])
        if k not in clubs: outside += 1; continue
        s['decile'], s['fifth'] = clubs[k]['decile'], clubs[k]['fifth']
        stint = extra[('date', s['club'], s['date'])]
        s['x'] = extra.get(stint)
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
GROUPS += [('season %d' % i, lambda r, i=i: r['season'] == i, False) for i in range(1, 6)]

out = sys.stdout
print('## Step 2. Sackings per club-season ± SE by seed (sackings/club-seasons). MISS = decile or division outside 0.03-0.08. Fifth 1 = strongest.')
for label, seeds in SETS:
    print(f'\n### {label}\n')
    rows = []
    for name, ok, mark in GROUPS:
        row = [name]
        for k in V:
            p, se, x, n = rate(k, seeds, ok)
            row.append('%.4f ± %.4f (%d/%d)%s' % (p, se, x, n, ' MISS' if mark and not 0.03 <= p <= 0.08 else ''))
        rows.append(row)
    for title, pre, tot in (('deciles inside', 'decile', 10), ('divisions inside', None, 3)):
        sel = [g for g in GROUPS if (g[0].startswith('decile') if pre else g[0] in DIVS)]
        rows.append([title] + ['%d/%d' % (sum(0.03 <= rate(k, seeds, g[1])[0] <= 0.08 for g in sel), tot) for k in V])
    table(['group'] + [NAME[k] for k in V], rows)
print('\nsacks outside counted editions, all variants and seeds:', sum(r['outside'] for r in D.values()))

print('\n## Step 3. Differences in sackings per club-season (a minus other) ± SE from per-seed differences')
FG = [('all', lambda r: True)] + [('fifth %d' % i, lambda r, i=i: r['fifth'] == i) for i in range(1, 6)]
for label, seeds in SETS:
    print(f'\n### {label}\n')
    rows = []
    for slab, sok in [('seasons 1-5', lambda s: True), ('season 1', lambda s: s == 1), ('seasons 2-5', lambda s: s > 1)]:
        for name, ok in FG:
            row = [slab, name]
            for other in 'bcf':
                p, se = diff('a', other, seeds, lambda r: sok(r['season']) and ok(r))
                row.append('%+.4f ± %.4f' % (p, se))
            rows.append(row)
    table(['seasons', 'group', 'a-b (CAP)', 'a-c (V3 vs V2)', 'a-f (lambda 0.3 vs 0.5)'], rows)

print('\n## Against wboard-5 (0.0658 = (231+157)/5900, V3, no CAP, lambda 0.3, wip/board-refit 78e6d8fe2)')
for k in 'ab':
    p, se, x, n = rate(k, FIRST + SEEDS2, lambda r: True)
    print('(%s) %.4f ± %.4f (%d/%d)' % (k, p, se, x, n))

print('\n### CAP under V2: c minus d, ± SE from per-seed differences\n')
table(['seeds', 'seasons 1-5', 'season 1', 'seasons 2-5'], [[label] + ['%+.4f ± %.4f' % diff('c', 'd', seeds, ok) for ok in (lambda r: True, lambda r: r['season'] == 1, lambda r: r['season'] > 1)] for label, seeds in SETS])
print('\n## Checks')
S = FIRST + SEEDS2
key = lambda r: (r['comp'], r['season'], r['club'], r['rank'])
print('seeds whose season-1 CLUB rows are identical in all 8 variants:', sum(len({tuple(sorted(key(c) for c in D[k, s]['clubs'] if c['season'] == 1)) for k in V}) == 1 for s in S), 'of', len(S))
sk = lambda r: (r['comp'], r['club'], r['date'], r['results'], r['finance'], r['review'])
for x, y in [('a','e'), ('a','f'), ('a','g'), ('c','h'), ('a','b'), ('a','c'), ('a','d')]:
    n = sum(sorted(sk(r) for r in D[x, s]['sacks'] if r['season'] == 1) == sorted(sk(r) for r in D[y, s]['sacks'] if r['season'] == 1) for s in S)
    print(f'seeds with identical season-1 sacking rows, {x} and {y}: {n} of {len(S)}')
print('weekly rows checked against the charge rule:', dict(CHECKED))

def ways(k, comp, fifth):
    sel = [r for s in S for r in D[k, s]['sacks'] if r['comp'] == comp and r['fifth'] == fifth]
    def info(r):
        x = r['x']
        gap = int(x['points']) - float(x['requested']) * int(x['played']) / int(x['games'])
        lost = {c: -min(0, int(r[c])) for c in ('results', 'finance', 'review')}
        srcs = '+'.join(c for c in lost if lost[c]) or 'none'
        band = '13+ under' if gap <= -13 else 'under by less than 13' if gap < 0 else 'at or above'
        return (srcs, r['date'][5:7], band), lost, gap
    rows = [info(r) for r in sel if r['x']]
    n = len(rows)
    rate_ = rate(k, S, lambda r: r['comp'] == comp and r['fifth'] == fifth)
    print(f'\n### {NAME[k]}, {comp} fifth {fifth}: {len(sel)} sackings, {fmt(rate_)} per club-season; without points data {len(sel) - n}\n')
    g = C.defaultdict(list)
    for key_, lost, gap in rows: g[key_].append((lost, gap))
    mean = lambda v: sum(v) / len(v)
    top = sorted(g.items(), key=lambda kv_: (-len(kv_[1]), kv_[0]))[:3]
    table(['lost to', 'month', 'points against pro-rata request', 'sackings (share)', 'mean points lost: results / finance / review', 'mean points minus request'],
          [[w[0], w[1], w[2], '%d (%.2f)' % (len(v), len(v) / n),
            ' / '.join('%.1f' % mean([l[c] for l, _ in v]) for c in ('results', 'finance', 'review')), '%+.1f' % mean([gp for _, gp in v])] for w, v in top])
    for title, i in (('sources', 0), ('month', 1), ('points band', 2)):
        print(f'\nall by {title}:', ', '.join('%s %d' % kv_ for kv_ in C.Counter(r[0][i] for r in rows).most_common()))
    print('\nall: mean lost results / finance / review %s; mean points minus request %+.1f' % (' / '.join('%.1f' % mean([r[1][c] for r in rows]) for c in ('results', 'finance', 'review')), mean([r[2] for r in rows])))

print('\n## Step 4. Most common ways to be sacked, pooled 20 seeds')
for comp, fifth in [('eng-d2', 1), ('pt-d1', 3)]:
    for k in 'af': ways(k, comp, fifth)
