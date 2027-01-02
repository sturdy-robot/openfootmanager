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

# ---------- computer clubs
def computer(seeds):
    res={}
    files=C.defaultdict(list)
    for f in glob.glob(D+'/computer_*.log'):
        m=re.search(r'computer_([\d.]+)_(\d+)\.log',f)
        if int(m[2]) in seeds: files[m[1]].append((int(m[2]),f))
    for lam,fs in sorted(files.items()):
        clubs={}; sacks=[]; bad=0
        for seed,f in fs:
            text=open(f).read()
            if 'EXIT 0' not in text: bad+=1; print('BAD',f); continue
            for line in text.splitlines():
                if line.startswith(('CLUB ','SACK ')):
                    tag,r=kv(line); r['seed']=int(r['seed']); r['season']=int(r['season'])
                    if tag=='CLUB':
                        if r['complete']=='true' and r['user']=='false' and r['season']<=5:
                            r['decile']=(int(r['rank'])-1)*10//int(r['clubs'])+1
                            clubs[(r['seed'],r['comp'],r['season'],r['club'])]=r
                    else: sacks.append(r)
        used=[]; outside=0
        for s in sacks:
            k=(s['seed'],s['comp'],s['season'],s['club'])
            if k in clubs:
                s['decile']=clubs[k]['decile']; used.append(s)
            else: outside+=1
        res[lam]=dict(clubs=list(clubs.values()),sacks=used,outside=outside,nseeds=len(fs)-bad)
    return res
def rate(res, key, val):
    d=C.defaultdict(lambda:[0,0])
    for c in res['clubs']:
        if key is None or c[key]==val: d[c['seed']][1]+=1
    for s in res['sacks']:
        if key is None or s[key]==val: d[s['seed']][0]+=1
    return ratio({k:tuple(v) for k,v in d.items()})
def score(res):
    r=[rate(res,'decile',d)[0] for d in range(1,11)]
    dist=[max(0,0.03-p,p-0.08) for p in r]
    return (-sum(x==0 for x in dist), max(dist), sum(dist)), sum(x==0 for x in dist)
def report_computer(seeds,label):
    R=computer(seeds)
    if not R: return
    lams=sorted(R,key=float)
    print(f"\n### Computer clubs, {label}: board sackings per club-season (rate ± SE by seed, sacks/club-seasons)\n")
    print('| decile (1 strongest) | '+' | '.join('λ='+l for l in lams)+' |'); print('|'+'---|'*(len(lams)+1))
    for name,key,val in [(str(d),'decile',d) for d in range(1,11)]+[('season %d'%s,'season',s) for s in range(1,6)]+[('all',None,None)]:
        row=[]
        for l in lams:
            p,se,x,n=rate(R[l],key,val)
            mark='' if key!='decile' else ('' if 0.03<=p<=0.08 else ' ✗')
            row.append("%.4f±%.4f %d/%d%s"%(p,se,x,n,mark))
        print('| '+name+' | '+' | '.join(row)+' |')
    print('| deciles inside 0.03–0.08 | '+' | '.join('%d/10'%score(R[l])[1] for l in lams)+' |')
    print(f"\n### Computer clubs, {label}: what took satisfaction down in sacked spells (points of fall since last satisfied; share; sackings whose largest fall is that cause)\n")
    print('| λ | sackings | results | finance | review | drift (net, up) | largest: results / finance / review | stand-ins | on course | sacks outside counted editions |'); print('|'+'---|'*10)
    for l in lams:
        s=R[l]['sacks']
        tot={c:sum(-min(0,int(x[c])) for x in s) for c in ('results','finance','review')}
        T=sum(tot.values()) or 1
        big=C.Counter(max(('results','finance','review'),key=lambda c:-min(0,int(x[c]))) for x in s)
        print('| %s | %d | %s | %d | %d / %d / %d | %d | %d | %d |'%(l,len(s),' | '.join('%d (%.3f)'%(tot[c],tot[c]/T) for c in tot),sum(int(x['drift']) for x in s),big['results'],big['finance'],big['review'],sum(x['interim']=='true' for x in s),sum(x['oncourse']=='true' for x in s),R[l]['outside']))
    print('\nscores (rule):',{l:score(R[l])[0] for l in lams})
    print('seeds per λ:',{l:R[l]['nseeds'] for l in lams})
    print('satisfaction the day before a sacking, max:',{l:max(int(x['satbefore']) for x in R[l]['sacks'] if x['satbefore']!='-') for l in lams if R[l]['sacks']})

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
        for label,ok in [('all seasons',lambda r:True),('only seasons with 18+ seniors',lambda r:r['seniors']!='-' and int(r['seniors'])>=18)]:
            print(f'\nMarks, λ={lam}, {label}:\n')
            print('| mark | target | measured ± SE (x/n) | verdict |'); print('|---|---|---|---|')
            def row(name,t,lo,hi):
                v='no data' if not t[3] else ('PASS' if lo<=t[0]<=hi else 'MISS')
                print('| %s | %s | %s | %s |'%(name,'0' if hi==0 else ('≤%.2f'%hi if lo==0 else '%.2f–%.2f'%(lo,hi)),fmt(t),v))
            # on course
            oc=ratio(by_seed([c for c in cs if c['sack']],lambda c:c['sack']['oncourse']=='true'))
            if label=='all seasons': row('sacked while on course (share of sackings)',oc,0,0)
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

report_computer(range(21,33),'seeds 21-32')
report_computer(range(51,59),'holdout seeds 51-58')
report_user()
