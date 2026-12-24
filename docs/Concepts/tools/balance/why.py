import sys,json,glob,collections
for sk in ['low','mid','high']:
    c=collections.Counter()
    for f in glob.glob(f'{sys.argv[1]}/res/{sys.argv[2]}-{sk}-*.log'):
        for l in open(f):
            r=json.loads(l)
            if r['k']=='why': c.update(r['v'])
    t=sum(c.values()); print(sk,{k:f"{100*v/t:.0f}%" for k,v in c.most_common()})
