import sys,json,math,collections; sys.path.insert(0,sys.argv[1]); import board_fit as bf
import numpy as np
C={'today':json.load(open('today.json')),'fitted':json.load(open('fitted.json'))}
def cl(vals):
    # vals: list of (cluster, residual)
    r=np.array([v for _,v in vals]); m=r.mean(); d=collections.defaultdict(float)
    for k,v in vals: d[k]+=v-m
    G=len(d); return m, math.sqrt(sum(x*x for x in d.values())*G/(G-1))/len(r), len(r), G
for rng in ['33-40','21-32']:
    m,e=bf.parse([f'rows/everything-{rng}.txt'])
    for name,c in C.items():
        b,h,nu=bf.model_for(c,'engine'); ll=[]; bands=collections.defaultdict(list)
        pr=collections.Counter(); ac=collections.Counter()
        for row,hr,ar in bf.kick_off_rows(m):
            hg,ag=bf.score(row); w,d,l=bf.odds(b,h,nu,hr-ar); o=0 if hg>ag else 1 if hg==ag else 2
            ll.append(-math.log((w,d,l)[o])); pr['H']+=w; pr['D']+=d; ac['H']+=o==0; ac['D']+=o==1
            hx,ax=bf.expected_points(b,h,nu,hr,ar); hp,ap=bf.match_points(hg,ag)
            key=(row['seed'],row['fixture'])
            for gap,res in ((hr-ar,hp-hx),(ar-hr,ap-ax)):
                i=next(i for i,(lo,hi) in enumerate(bf.GAP_BANDS) if lo<=gap<hi)
                for k in ((row['comp'],i),(row['comp'],'all'),('ALL',i)): bands[k].append((key,float(res)))
        n=len(ll)
        print(f'## {rng} {name}: b {b:.4f} h {h:.4f} nu {nu:.4f} matches {n} logloss {np.mean(ll):.5f}  home {ac["H"]/n:.4f} pred {pr["H"]/n:.4f} draw {ac["D"]/n:.4f} pred {pr["D"]/n:.4f}')
        for k in sorted(bands,key=str):
            mean,se,sides,G=cl(bands[k]); print(f'{k[0]} band {k[1]}: {mean:+.4f} se {se:.4f} matches {G} sides {sides} {"PASS" if abs(mean)<=0.05 else "FAIL"}')
    # forecast constants
    for name,c in C.items():
        rec=bf.club_seasons(c,m,e)
        for comp in ['ALL','eng-d1','eng-d2','pt-d1']:
            part={k:r for k,r in rec.items() if comp=='ALL' or r['row']['comp']==comp}
            own=bf.fit_rho(part); 
            err=np.array([r['actual']-r['forecast']-c['rho']*(r['last_gap'] or 0)*r['games'] for r in part.values()])
            z=err/np.sqrt(np.array([r['games'] for r in part.values()])/38)
            sg,nn=bf.fit_sigma(part,c['rho'])
            sgown,_=bf.fit_sigma(part,own[0])
            print(f'FC {rng} {name} {comp}: rho used {c["rho"]:.4f} sigma used {c["sigma"]:.3f} | mean err {err.mean():+.3f} rmse {math.sqrt((err**2).mean()):.3f} spread@rho-used {sg:.3f} | own-fit rho {own[0]:.4f} ({own[1]} pairs) sigma {sgown:.3f} n {nn}')
print('gr today',json.dumps(C['today']['gr'])); print('gr fitted',json.dumps(C['fitted']['gr']))
