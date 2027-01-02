import collections
def load(n):
    rows=[];ed=[]
    for l in open(f'rows/{n}.txt'):
        t=l.split()
        if t and t[0] in('MANDATE','MANDATE_EDITION'):
            (rows if t[0]=='MANDATE' else ed).append(dict(zip(t[1::2],t[2::2])))
    return rows,ed
for n in ['all-mandates','asis-mandates']:
    rows,ed=load(n)
    print('##',n,'rows',len(rows),'editions issued',len(ed),'scored',len({(r['seed'],r['league'],r['season']) for r in rows}))
    print('issued',dict(collections.Counter((e['run_season'],e['league']) for e in ed)))
    print('scored',dict(collections.Counter((r['run_season'],r['league']) for r in rows if r['rank']=='1')))
    T=collections.defaultdict(lambda:[0,0])
    for r in rows:
        f=(int(r['rank'])-1)*5//int(r['clubs'])+1
        for k in [(f,r['run_season']),(f,'all'),('all',r['run_season']),('all','all'),(r['league'].rsplit('-',0)[0],f)]:
            T[k][0]+=r['met']=='true'; T[k][1]+=1
    for k in sorted(T,key=str): print(k, f'{T[k][0]}/{T[k][1]} = {100*T[k][0]/T[k][1]:.1f}%')
a,_=load('asis-mandates'); b,_=load('all-mandates')
key=lambda r:tuple(sorted((k,v) for k,v in r.items() if k!='club'))
A=collections.Counter(map(key,a)); B=collections.Counter(map(key,[r for r in b if r['league'].startswith('eng')]))
print('england asis',sum(A.values()),'patched',sum(B.values()),'common',sum((A&B).values()))
