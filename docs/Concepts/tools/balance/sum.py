import json,glob,sys,collections,statistics as st
S=sys.argv[1]; name=sys.argv[2]
def load(p):
    out=[]
    for l in open(p):
        try: out.append(json.loads(l))
        except: pass
    return out
for sk in ['low','mid','high']:
  for m in ['fresh','max']:
    fs=glob.glob(f'{S}/res/{name}-{sk}-{m}-*.log')
    if not fs: continue
    if not any('"run",' in l or '"k":"run"' in l for f in fs for l in open(f)): continue
    rows=[load(f) for f in fs]
    runs=[r for x in rows for r in x if r['k']=='run']; stuck=sum(r['k']=='stuck' for x in rows for r in x)
    d=sorted(r['floor'] for r in runs)
    print(f"\n== {sk} {m}: {len(runs)} runs, floors reached {d}, wins {sum(r['won'] for r in runs)}, late {sum(r['late'] for r in runs)} stuck {stuck}, median {st.median(d)}, minutes {st.median(r['time'] for r in runs)/60:.1f}, coins/run {st.median(r['coins'] for r in runs)}")
    if m=='fresh': print('   by run nr:',[[r['floor'] for r in x if r['k']=='run'] for x in rows])
    if len(sys.argv)>3:
      by=collections.defaultdict(list)
      for x in rows:
        for r in x:
          if r['k']=='floor' and r['time']>3: by[r['floor']].append(r)
      print(' fl  n  time fight walk% enem hit/kill dps taken%  low touch%  lvl +lv dmg maxhp rage% coins')
      for f in sorted(by):
        a=by[f]; g=lambda k:st.mean(r[k] for r in a)
        print(f"{f:3} {len(a):3} {g('time'):5.0f} {g('fight'):5.0f} {100*(1-g('fight')/g('time')):4.0f}  {g('enemies'):4.0f}  {g('kill_hits')/max(g('kills'),.1):5.1f}  {g('dealt')/max(g('fight'),1):5.0f} {100*st.mean(r['taken']/max(r['max'],1) for r in a):5.0f} {g("low"):5.2f} {100*st.mean(r["touch"]/max(r["taken"],1) for r in a):4.0f} {g('level'):5.1f} {g('levels'):4.1f} {max(r['dmg'] for r in a):3} {g('max'):4.0f} {100*g('rage')/g('time'):4.0f} {g('coins'):5.0f}")
