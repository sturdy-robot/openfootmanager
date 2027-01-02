"""wboard-3 analysis. Usage: python3 -I analyze3.py LOGDIR [q1|q2|q3|q4 ...]"""
import sys, glob, re, math, collections as C
from statistics import median
D = sys.argv[1]
want = sys.argv[2:] or ['q1', 'q2', 'q3', 'q4']

def kv(t): return dict(zip(t[1::2], t[2::2]))
def ratio(d):
    X = sum(a for a, b in d.values()); N = sum(b for a, b in d.values())
    if N == 0: return (float('nan'), float('nan'), 0, 0)
    p = X / N; k = len(d)
    se = math.sqrt(k / (k - 1) * sum((a - p * b) ** 2 for a, b in d.values())) / N if k > 1 else float('nan')
    return p, se, X, N
def by_seed(items, num):
    d = C.defaultdict(lambda: [0, 0])
    for r in items:
        d[r['seed']][1] += 1; d[r['seed']][0] += bool(num(r))
    return d
def fmt(t): return "%.4f ± %.4f (%d/%d)" % t if t[3] else "- (0/0)"
def table(head, rows):
    print('| ' + ' | '.join(head) + ' |'); print('|' + '---|' * len(head))
    for r in rows: print('| ' + ' | '.join(str(x) for x in r) + ' |')

RANK = {'Stable': 0, 'Watch': 0, 'Warning': 2, 'Critical': 3}
CHECKED = C.Counter()
def week(t, variant):
    (_, date, club, stint, due, used, bill, budget, bal, net, runway, w, c, overall, charged) = t
    we = w if variant == 'V0' else 'Stable'
    if variant in ('V1', 'V3') and w == 'Critical': we = w
    if variant == 'V3' and w == 'Critical' and (runway == '-' or int(runway) > 12 or int(net) > 0): we = 'Stable'
    level = max(RANK[we], RANK[c])
    assert level == RANK[charged], (variant, t)
    if variant == 'V0': assert overall == charged
    due = int(due)
    assert due == 0 or due <= {0: 0, 2: 2, 3: 4}[level], (variant, t)
    CHECKED[variant] += 1
    cause = None
    if level:
        cause = 'both' if RANK[we] == RANK[c] else 'cash' if RANK[c] > RANK[we] else ('wages above 110%' if we == 'Critical' else 'wages 101-110%')
    return dict(date=date, club=club, stint=int(stint), due=due, used=int(used), bal=int(bal), net=int(net), cause=cause)

CAUSES = ['wages 101-110%', 'wages above 110%', 'cash', 'both']
def money(weeks):
    """one club-season's weekly rows -> summary"""
    pts = C.Counter()
    for r in weeks:
        if r['due']: pts[r['cause']] += r['due']
    group = None
    if pts:
        top = max(pts.values()); best = [k for k in pts if pts[k] == top]
        group = best[0] if len(best) == 1 else 'both'
    return dict(charged=bool(pts), full=any(r['due'] and r['used'] >= 15 for r in weeks), group=group, pts=pts,
                bal=median(r['bal'] for r in weeks) if weeks else None, net=median(r['net'] for r in weeks) if weeks else None)

def money_table(rows, label):
    """rows: dicts seed, m"""
    rows = [r for r in rows if r['m']['bal'] is not None]
    print(f"\n{label}: {len(rows)} club-seasons with weekly readings\n")
    out = []
    for name, ok in [('all', lambda m: True), ('not charged', lambda m: not m['charged']), ('charged at all', lambda m: m['charged'])] + [('charged: ' + g, lambda m, g=g: m['group'] == g) for g in CAUSES]:
        sel = [r for r in rows if ok(r['m'])]
        out.append([name, fmt(ratio(by_seed(rows, lambda r: ok(r['m'])))),
                    fmt(ratio(by_seed(rows, lambda r: ok(r['m']) and r['m']['full']))),
                    '%d' % median(r['m']['bal'] for r in sel) if sel else '-',
                    '%d' % median(r['m']['net'] for r in sel) if sel else '-'])
    table(['group', 'share of club-seasons ± SE', 'reach the full 15, share of all ± SE', 'median balance', 'median weekly net'], out)
    tot = C.Counter()
    for r in rows: tot.update(r['m']['pts'])
    T = sum(tot.values()) or 1
    print('\npoints charged by the week\'s cause:', ', '.join('%s %d (%.3f)' % (g, tot[g], tot[g] / T) for g in CAUSES))

def computer(seeds):
    files = C.defaultdict(list)
    for f in glob.glob(D + '/computer_*.log'):
        m = re.search(r'computer_(V\d)_([\d.]+)_(\d+)\.log', f)
        if int(m[3]) in seeds: files[(m[1], m[2])].append((int(m[3]), f))
    res = {}
    for (v, lam), fs in sorted(files.items()):
        clubs = {}; sacks = []; closes = C.defaultdict(list); weeks = C.defaultdict(list); fired = {}; n = 0
        for seed, f in sorted(fs):
            text = open(f).read()
            if '\nEXIT 0' not in text: print('BAD or unfinished', f); continue
            n += 1
            for line in text.splitlines():
                t = line.split()
                if not t: continue
                if t[0] in ('CLUB', 'SACK'):
                    r = kv(t); r['seed'] = seed; r['season'] = int(r['season'])
                    if t[0] == 'SACK': sacks.append(r)
                    elif r['complete'] == 'true' and r['user'] == 'false' and r['season'] <= 5:
                        r['decile'] = (int(r['rank']) - 1) * 10 // int(r['clubs']) + 1
                        clubs[(seed, r['comp'], r['season'], r['club'])] = r
                elif t[0] == 'CLOSE':
                    r = kv(t); closes[(seed, r['club'])].append((r['date'], int(r['season']), r['maxbalance']))
                elif t[0] == 'WEEK':
                    w = week(t, v); weeks[(seed, w['club'])].append(w)
                elif t[0] == 'FIRED':
                    r = kv(t); fired[(seed, int(r['stint']))] = r['date']
        for x in closes.values(): x.sort()
        for key, c in clubs.items():
            seed, comp, season, club = key
            cl = closes[(seed, club)]
            i = [k for k, x in enumerate(cl) if x[1] == season]
            assert len(i) == 1, key
            i = i[0]; lo = cl[i - 1][0] if i else ''; hi = cl[i][0]
            ws = [w for w in weeks[(seed, club)] if lo < w['date'] <= hi]
            c['weeks'] = ws; c['m'] = money(ws); c['maxbal'] = None if cl[i][2] == '-' else int(cl[i][2])
            c['next_close'] = cl[i + 1][0] if i + 1 < len(cl) else None
        used = []; outside = 0
        for s in sacks:
            k = (s['seed'], s['comp'], s['season'], s['club'])
            if k in clubs: s['decile'] = clubs[k]['decile']; used.append(s)
            else: outside += 1
        res[(v, lam)] = dict(clubs=list(clubs.values()), sacks=used, outside=outside, nseeds=n, fired=fired)
    return res

def rate(R, key, val):
    d = C.defaultdict(lambda: [0, 0])
    for c in R['clubs']:
        if key is None or c[key] == val: d[c['seed']][1] += 1
    for s in R['sacks']:
        if key is None or s[key] == val: d[s['seed']][0] += 1
    return ratio(d)
def score(R):
    r = [rate(R, 'decile', d)[0] for d in range(1, 11)]
    dist = [max(0, 0.03 - p, p - 0.08) for p in r]
    return (-sum(x == 0 for x in dist), round(max(dist), 6), round(sum(dist), 6))

def report_computer(res, label):
    if not res: return
    keys = sorted(res)
    names = ['%s λ%s' % k for k in keys]
    print(f"\n### Computer clubs, {label}: sackings per club-season ± SE by seed (sacks/club-seasons); ✗ = outside 0.03-0.08\n")
    rows = []
    for name, key, val in [(str(d), 'decile', d) for d in range(1, 11)] + [('season %d' % s, 'season', s) for s in range(1, 6)] + [('all', None, None)]:
        row = [name]
        for k in keys:
            p, se, x, n = rate(res[k], key, val)
            row.append("%.4f±%.4f %d/%d%s" % (p, se, x, n, '' if key != 'decile' or 0.03 <= p <= 0.08 else ' ✗'))
        rows.append(row)
    rows.append(['deciles inside'] + ['%d/10' % -score(res[k])[0] for k in keys])
    table(['decile (1 strongest)'] + names, rows)
    print(f"\n### Computer clubs, {label}: causes in sacked spells (points of fall since last satisfied, share)\n")
    out = []
    for k, name in zip(keys, names):
        s = res[k]['sacks']
        tot = {c: sum(-min(0, int(x[c])) for x in s) for c in ('results', 'finance', 'review')}
        T = sum(tot.values()) or 1
        big = C.Counter(max(tot, key=lambda c: -min(0, int(x[c]))) for x in s)
        out.append([name, len(s)] + ['%d (%.3f)' % (tot[c], tot[c] / T) for c in tot] + [sum(int(x['drift']) for x in s), '%d / %d / %d' % (big['results'], big['finance'], big['review']), sum(x['interim'] == 'true' for x in s), sum(x['oncourse'] == 'true' for x in s), res[k]['outside'], res[k]['nseeds']])
    table(['variant', 'sackings', 'results', 'finance', 'review', 'drift', 'largest: results/finance/review', 'stand-ins', 'on course', 'outside counted editions', 'seeds'], out)
    print('\nrule scores (-deciles inside, worst distance, summed distance):', {n: score(res[k]) for k, n in zip(keys, names)})

def report_q4(res, cohort=None):
    if cohort is None: print("\n### Computer clubs negative for a whole season (highest daily balance < 0), seeds 21-32\n")
    out = []
    for k in sorted(res):
        R = res[k]; neg = [c for c in R['clubs'] if (cohort(c) if cohort else c['maxbal'] is not None and c['maxbal'] < 0)]
        have = [c for c in neg if c['weeks']]
        for c in have:
            c['stint'] = min(c['weeks'], key=lambda w: w['date'])['stint']
            c['his15'] = any(w['stint'] == c['stint'] and w['due'] and w['used'] >= 15 for w in c['weeks'])
        nxt = [c for c in have if c['season'] <= 4 and c['next_close']]
        sacked = lambda c: R['fired'].get((c['seed'], c['stint']), '9999') <= c['next_close']
        out.append(['%s λ%s' % k, '%d of %d' % (len(neg), len(R['clubs'])), len(neg) - len(have),
                    fmt(ratio(by_seed(have, lambda c: c['his15']))), fmt(ratio(by_seed(have, lambda c: c['m']['charged']))),
                    fmt(ratio(by_seed(nxt, sacked))),
                    fmt(ratio(by_seed(have, lambda c: c['seed'] and (c['seed'], c['stint']) in R['fired'] and R['fired'][(c['seed'], c['stint'])] <= (c['next_close'] or '9999'))))])
    table(['variant', 'club-seasons in cohort', 'no weekly reading', 'manager charged the full 15', 'club charged at all', 'manager sacked in that season or the next (seasons 1-4)', 'same, seasons 1-5 (season 5 has no next)'], out)

def report_q4_wider(res):
    """Not asked for: wider cohorts, since almost no club is negative for a whole season."""
    for label, ok in [('any weekly reading below zero', lambda c: any(w['bal'] < 0 for w in c['weeks'])),
                      ('half or more of weekly readings below zero', lambda c: c['weeks'] and 2 * sum(w['bal'] < 0 for w in c['weeks']) >= len(c['weeks']))]:
        print(f"\n### Extra cohort: {label} (same columns)\n")
        report_q4(res, ok)

# ---------- user
def users(v, seeds):
    cs = []; weeks = []
    for s in seeds:
        f = f'{D}/user_{v}_0.3_{s}.log'
        try: text = open(f).read()
        except FileNotFoundError: print('MISSING', f); continue
        if '\nEXIT 0' not in text: print('BAD or unfinished', f); continue
        cur = None
        for line in text.splitlines():
            t = line.split()
            if not t: continue
            if t[0] == 'CAREER_START':
                r = kv(t); cur = dict(seed=s, div=r['division'], decile=int(r['decile']), club=r['club'], seasons=[], sack=None, drift=[], weeks=[]); cs.append(cur)
            elif t[0] == 'DRIFTU':
                if cur and t[2] == cur['club']: cur['drift'].append((t[1], int(t[3]), int(t[4])))
            elif t[0] == 'SACKED': cur['sack'] = kv(t)
            elif t[0] == 'USEASON': cur['seasons'].append(kv(t))
            elif t[0] == 'WEEK': cur['weeks'].append(week(t, v))
    for c in cs:
        S = {int(r['season']): r for r in c['seasons']}
        for r in S.values(): r['short'] = None if r['points'] == '-' else float(r['requested']) - int(r['points'])
        sk = max(k for k, r in S.items() if r['first_match'] <= c['sack']['date']) if c['sack'] else None
        c['sk'] = sk
        c['S'] = {k: r for k, r in S.items() if r['points'] != '-' and (sk is None or k <= sk)}
        closes = sorted(r['closed_on'] for r in c['seasons'] if r['closed_on'] != '-')
        bys = C.defaultdict(list)
        for w in c['weeks']: bys[sum(d < w['date'] for d in closes) + 1].append(w)
        c['money'] = [dict(seed=c['seed'], m=money(ws)) for k, ws in bys.items() if k <= 5]
    return cs

def marks(cs, ok):
    def allmet(c, upto):
        rs = [r for k, r in c['S'].items() if upto(c, k)]
        return rs and all(r['met'] == 'true' and ok(r) for r in rs)
    one = []; two = []; two3 = []
    for c in cs:
        for k in range(1, 5):
            r = c['S'].get(k)
            if r and r['short'] >= 13 and ok(r) and (k + 1 not in c['S'] or ok(c['S'][k + 1])):
                one.append(dict(seed=c['seed'], x=c['sk'] is not None and c['sk'] <= k + 1)); break
        for k in range(1, 5):
            a, b = c['S'].get(k), c['S'].get(k + 1)
            if a and b and a['short'] >= 13 and b['short'] >= 13 and ok(a) and ok(b):
                two.append(dict(seed=c['seed'], x=c['sk'] == k + 1))
                if k <= 3 and (k + 2 not in c['S'] or ok(c['S'][k + 2])): two3.append(dict(seed=c['seed'], x=c['sk'] is not None and c['sk'] <= k + 2))
                break
    sel = lambda pool, num: ratio(by_seed(pool, num))
    return [
        ('sacked while on course (share of sackings)', 0, 0, sel([c for c in cs if c['sack']], lambda c: c['sack']['oncourse'] == 'true')),
        ('met every mandate (incl. sacking season) and still sacked', 0, .03, sel([c for c in cs if allmet(c, lambda c, k: True)], lambda c: c['sk'] is not None)),
        ('  variant: met every completed season before any sacking, and sacked', 0, .03, sel([c for c in cs if allmet(c, lambda c, k: c['sk'] is None or k < c['sk']) and (c['sk'] is None or (c['sk'] in c['S'] and ok(c['S'][c['sk']])))], lambda c: c['sk'] is not None)),
        ('one season >=13 under: sacked by end of the next', .35, .55, sel(one, lambda r: r['x'])),
        ('two >=13-under seasons in a row: sacked by end of the second', .78, .92, sel(two, lambda r: r['x'])),
        ('  variant: pairs from seasons <=3+4, sacked by end of the season after', .78, .92, sel(two3, lambda r: r['x'])),
    ]
def verdict(lo, hi, t): return '-' if not t[3] else ('PASS' if lo <= t[0] <= hi else 'MISS ' + ('low' if t[0] < lo else 'high'))

def report_user():
    for label, seeds, vs in [('seeds 21-32', range(21, 33), ['V0', 'V1', 'V2', 'V3']), ('pooled seeds 21-44', range(21, 45), ['V1', 'V2', 'V3'])]:
        U = {v: users(v, seeds) for v in vs}
        for filt, ok in [('all seasons', lambda r: True), ('only seasons with 18+ seniors', lambda r: r['seniors'] != '-' and int(r['seniors']) >= 18)]:
            M = {v: marks(U[v], ok) for v in vs}
            print(f"\n### User's manager, λ0.3, {label}, {filt}\n")
            rows = []
            for i, (name, lo, hi, _) in enumerate(M[vs[0]]):
                if filt != 'all seasons' and i == 0: continue
                rows.append([name, '0' if hi == 0 else '≤%.2f' % hi if lo == 0 else '%.2f-%.2f' % (lo, hi)] + ['%s %s' % (fmt(M[v][i][3]), verdict(lo, hi, M[v][i][3])) for v in vs])
            table(['mark', 'target'] + vs, rows)
        print(f'\nsacked within 5 seasons, {label}:', {v: fmt(ratio(by_seed(U[v], lambda c: c['sk'] is not None))) for v in vs})
        print('careers:', {v: len(U[v]) for v in vs})
        print('fall since last satisfied over user sackings (results/finance/review):', {v: tuple(sum(-min(0, int(c['sack'][x])) for c in U[v] if c['sack']) for x in ('results', 'finance', 'review')) for v in vs})

if 'q1' in want or 'q2' in want or 'q4' in want:
    main = computer(range(21, 33))
    if 'q1' in want:
        print('\n## Q1. What is charged today (V0, λ0.3)')
        money_table([dict(seed=c['seed'], m=c['m']) for c in main[('V0', '0.3')]['clubs']], "Computer clubs, ENG+PT, seeds 21-32")
        cs = users('V0', range(21, 33))
        money_table([r for c in cs for r in c['money']], "User's clubs, seeds 21-32, seasons he was in post")
    if 'q2' in want:
        report_computer(main, 'seeds 21-32')
        report_computer(computer(range(51, 59)), 'holdout seeds 51-58')
        print('\n## charges under each variant (computer clubs, seeds 21-32)')
        table(['variant', 'charged at all', 'full 15'], [['%s λ%s' % k, fmt(ratio(by_seed(main[k]['clubs'], lambda c: c['m']['charged']))), fmt(ratio(by_seed(main[k]['clubs'], lambda c: c['m']['full'])))] for k in sorted(main)])
    if 'q4' in want:
        q4 = {k: v for k, v in main.items() if k[1] == '0.3'}
        report_q4(q4); report_q4_wider(q4)
if 'q3' in want: report_user()
print('\nweekly rows checked against the variant definition:', dict(CHECKED))
