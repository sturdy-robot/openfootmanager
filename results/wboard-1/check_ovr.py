import sys,json,collections; sys.path.insert(0,sys.argv[1]); import board_fit as bf
c=json.load(open('today.json'))
for rng in ['21-32','33-40']:
    m,e=bf.parse([f'rows/everything-{rng}.txt']); f=bf.forecast_points(c,m,e)
    d=collections.defaultdict(list)
    for r in e: d[(r['comp'],r['partial'])].append(abs(f[bf.edition_key(r)+(r['club'],)]-float(r['ovr_points'])))
    for k,v in sorted(d.items()): print(rng,k,'n',len(v),'max',round(max(v),4),'mean',round(sum(v)/len(v),5),'over0.01',sum(x>0.01 for x in v))
