# users()/report_user() and helpers are wboard-2's analyze.py; additions are marked in RESULT.md.
import sys, glob, re, math, collections as C
D=sys.argv[1]

def kv(line):
    t=line.split(); return t[0], dict(zip(t[1::2], t[2::2]))
def ratio(pairs):
    """pairs: {seed: (x, n)} -> p, cluster SE by seed, x, n"""
    X=sum(a for a,b in pairs.values()); N=sum(b for a,b in pairs.values())
    if N==0: return (float('nan'),float('nan'),0,0)
    p=X/N; k=len(pairs)
    se=math.sqrt(k/(k-1)*sum((a-p*b)**2 for a,b in pairs.values()))/N if k>1 else float('nan')
    return p,se,X,N
def by_seed(items, num, den=lambda r:True):
    d=C.defaultdict(lambda:[0,0])
    for r in items:
        if den(r):
            d[r['seed']][1]+=1; d[r['seed']][0]+=bool(num(r))
    return {s:tuple(v) for s,v in d.items()}
def fmt(t): return "%.4f ± %.4f (%d/%d)"%t if t[3] else "- (0/0)"

# ---------- user
def users():
    out={}
    for f in sorted(glob.glob(D+'/user_*.log')):
        m=re.search(r'user_([\d.]+)_(\d+)\.log',f); lam=m[1]
        text=open(f).read()
        if 'EXIT 0' not in text: print('BAD',f); continue
        cur=None; drift=[]
        for line in text.splitlines():
            if line.startswith('CAREER_START'):
                _,r=kv(line); cur=dict(seed=int(r['seed']),div=r['division'],decile=int(r['decile']),club=r['club'],seasons=[],sack=None,drift=[])
                out.setdefault(lam,[]).append(cur)
            elif line.startswith('DRIFTU'):
                p=line.split()
                if cur and p[2]==cur['club']: cur['drift'].append((p[1],int(p[3]),int(p[4])))
            elif line.startswith('SACKED'):
                _,r=kv(line); cur['sack']=r
            elif line.startswith('USEASON'):
                _,r=kv(line); cur['seasons'].append(r)
    for cs in out.values():
        for c in cs:
            S={}
            for r in c['seasons']:
                k=int(r['season'])
                r['short']=None if r['points']=='-' else float(r['requested'])-int(r['points'])
                S[k]=r
            sk=None
            if c['sack']:
                date=c['sack']['date']
                sk=max(k for k,r in S.items() if r['first_match']<=date)
            c['sk']=sk
            c['S']={k:r for k,r in S.items() if r['points']!='-' and (sk is None or k<=sk)}
    return out
def report_user():
    U=users()
    for lam,cs in sorted(U.items()):
        n=len(cs)
        print(f"\n### User's manager, λ={lam}: {n} careers, seeds {min(c['seed'] for c in cs)}-{max(c['seed'] for c in cs)}\n")
        print('| season | careers in post at its start | sacked in it (± SE) | cumulative sacked of all careers (± SE) | mandate met by the club (in post at start) | mean points − request | share ≥13 under | satisfaction at end, before drift: mean / p10 / p50 / p90 (still employed) | after drift mean | seniors median (share <18) |'); print('|'+'---|'*10)
        for k in range(1,6):
            at=[c for c in cs if k in c['S'] or c['sk']==k]
            rows=[(c,c['S'][k]) for c in at if k in c['S']]
            items=[dict(seed=c['seed'],c=c,r=r) for c,r in rows]
            sacked=ratio(by_seed([dict(seed=c['seed'],c=c) for c in at],lambda x:x['c']['sk']==k))
            cum=ratio(by_seed([dict(seed=c['seed'],c=c) for c in cs],lambda x:x['c']['sk'] is not None and x['c']['sk']<=k))
            met=ratio(by_seed(items,lambda x:x['r']['met']=='true'))
            diff=[-x['r']['short'] for x in items]
            bad=ratio(by_seed(items,lambda x:x['r']['short']>=13))
            pre=[];post=[]
            for c,r in rows:
                if c['sk'] is not None and c['sk']<=k: continue
                if r['satend']!='-': post.append(int(r['satend']))
                d=[b for (date,b,a) in c['drift'] if date==r['closed_on']]
                if d: pre.append(d[0])
            pre.sort()
            q=lambda p:pre[min(len(pre)-1,int(p*len(pre)))] if pre else '-'
            sen=sorted(int(r['seniors']) for c,r in rows if r['seniors']!='-')
            print('| %d | %d | %s | %s | %s | %+.2f | %s | %.1f / %s / %s / %s (n=%d) | %.1f | %s (%.3f) |'%(k,len(at),fmt(sacked),fmt(cum),fmt(met),sum(diff)/max(1,len(diff)),fmt(bad),sum(pre)/max(1,len(pre)),q(.1),q(.5),q(.9),len(pre),sum(post)/max(1,len(post)),sen[len(sen)//2] if sen else '-',sum(s<18 for s in sen)/max(1,len(sen))))
        print('\n| by strength decile | '+' | '.join(str(d) for d in range(1,11))+' |'); print('|'+'---|'*11)
        for name,den,num in [('sacked within 5 seasons',lambda c:True,lambda c:c['sk'] is not None)]:
            print('| '+name+' | '+' | '.join('%.3f±%.3f (%d/%d)'%ratio(by_seed([c for c in cs if c['decile']==d],num,den)) for d in range(1,11))+' |')
        for dv in sorted(set(c['div'] for c in cs)):
            print(f'sacked within 5 seasons, {dv}:',fmt(ratio(by_seed([c for c in cs if c['div']==dv],lambda c:c['sk'] is not None))))
        months=C.Counter(c['sack']['date'][5:7] for c in cs if c['sack'])
        print('sackings by calendar month:',dict(sorted(months.items())))
        s=[c['sack'] for c in cs if c['sack']]
        tot={x:sum(-min(0,int(r[x])) for r in s) for x in ('results','finance','review')}
        print('fall since last satisfied, summed over user sackings:',tot,'drift',sum(int(r['drift']) for r in s))
        big=C.Counter(max(('results','finance','review'),key=lambda c:-min(0,int(r[c]))) for r in s)
        print('sackings by largest fall (ties go to the first of results, finance, review):',{k:big[k] for k in ('results','finance','review')},'of',len(s))
        print('sacked while on course:',sum(r['oncourse']=='true' for r in s),'of',len(s))
        for label,ok in [('all seasons',lambda r:True),('only seasons with 18+ seniors',lambda r:r['seniors']!='-' and int(r['seniors'])>=18)]:
            print(f'\nMarks, λ={lam}, {label}:\n')
            print('| mark | target | measured ± SE (x/n) | verdict |'); print('|---|---|---|---|')
            def row(name,t,lo,hi):
                v='no data' if not t[3] else ('PASS' if lo<=t[0]<=hi else 'MISS')
                print('| %s | %s | %s | %s |'%(name,'0' if hi==0 else ('≤%.2f'%hi if lo==0 else '%.2f–%.2f'%(lo,hi)),fmt(t),v))
            # on course
            oc=ratio(by_seed([c for c in cs if c['sack']],lambda c:c['sack']['oncourse']=='true'))
            if label!='all seasons':
                # Added in wboard-10: sackings in a season that began with 18+ seniors.
                oc=ratio(by_seed([c for c in cs if c['sack'] and ok(c['S'].get(c['sk'],{'seniors':'-'}))],lambda c:c['sack']['oncourse']=='true'))
            row('sacked while on course (share of sackings)',oc,0,0)
            def allmet(c,upto):
                rs=[r for k,r in c['S'].items() if upto(c,k)]
                return rs and all(r['met']=='true' and ok(r) for r in rs)
            row('met every mandate (incl. sacking season, club final table) and still sacked',ratio(by_seed([c for c in cs if allmet(c,lambda c,k:True)],lambda c:c['sk'] is not None)),0,0.03)
            row('  variant: met every mandate of completed seasons before any sacking, and sacked',ratio(by_seed([c for c in cs if allmet(c,lambda c,k:c['sk'] is None or k<c['sk']) and (c['sk'] is None or (c['sk'] in c['S'] and ok(c['S'][c['sk']])))],lambda c:c['sk'] is not None)),0,0.03)
            one=[];two=[];two3=[]
            for c in cs:
                for k in range(1,5):
                    r=c['S'].get(k)
                    if r and r['short']>=13 and ok(r) and (k+1 not in c['S'] or ok(c['S'][k+1])):
                        one.append(dict(seed=c['seed'],x=c['sk'] is not None and c['sk']<=k+1)); break
                for k in range(1,5):
                    a,b=c['S'].get(k),c['S'].get(k+1)
                    if a and b and a['short']>=13 and b['short']>=13 and ok(a) and ok(b):
                        two.append(dict(seed=c['seed'],x=c['sk']==k+1))
                        if k<=3 and (k+2 not in c['S'] or ok(c['S'][k+2])): two3.append(dict(seed=c['seed'],x=c['sk'] is not None and c['sk']<=k+2))
                        break
            row('first season ≥13 under (seasons 1-4): sacked by end of the next',ratio(by_seed(one,lambda r:r['x'])),0.35,0.55)
            row('two ≥13-under seasons in a row: sacked by end of the second',ratio(by_seed(two,lambda r:r['x'])),0.78,0.92)
            row('  variant: same pairs (seasons ≤3+4), sacked by end of the season after',ratio(by_seed(two3,lambda r:r['x'])),0.78,0.92)

report_user()
