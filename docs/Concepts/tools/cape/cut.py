"""Turns a drawing of torn cloth into a cape: its outline as a mask, its deep rips as cuts between columns.
uv run --with pillow --with numpy --with scipy python cut.py"""
import numpy as np
from PIL import Image
from scipy import ndimage as nd
COLS=36; S=256; K=41
# number: name, pieces (drawing, top row 0..1 of the picture, longest reach, mirrored, share of the width), second dark layer
# last number: how many holes stay
R={1:('Rag 1  Rotten',[('rotten_12',.24,.80,0,.55),('rotten_11',.24,.72,0,.45)],0,5),
   2:('Rag 2  Wraith',[('wraith_12',.10,.84,0,.5),('wraith_12',.14,.70,1,.5)],0,3),
   3:('Rag 3  Moth eaten',[('moth_12',.22,.80,0,1)],0,14),
   4:('Rag 4  Reaper',[('reaper_11',.18,.82,1,.48),('reaper_12',.08,.68,0,.52)],0,5),
   5:('Rag 5  Reaper over black',[('reaper_12',.08,.72,1,.52),('reaper_11',.20,.64,0,.48)],1,4),
   6:('Rag 6  One side gone',[('wraith_12',.10,.86,0,.40),('rotten_12',.24,.68,0,.36),('reaper_11',.16,.46,0,.24)],0,4)}
def cloth(f):
    a=np.asarray(Image.open(f'torn/{f}.png').convert('L')).astype(float)
    black=nd.binary_opening(a<70,iterations=5); black=nd.binary_dilation(black,iterations=6)&(a<110)
    m=(a<225)&~black
    m=nd.binary_closing(m,iterations=1); lab,n=nd.label(m); big=1+np.argmax(nd.sum(m,lab,range(1,n+1))); return lab==big
def flat(m,top):
    H,W=m.shape; y0=int(top*H); ys=np.where(m.any(1))[0]; y1=ys[-1]
    # straight sides, fitted where the cloth is still whole
    r=[y for y in range(y0,y0+int((y1-y0)*.42))]; L=[np.where(m[y])[0][0] for y in r]; Q=[np.where(m[y])[0][-1] for y in r]
    l=np.polyfit(r,L,1); q=np.polyfit(r,Q,1); big=1024
    yy=np.linspace(y0,y1,big); u=(np.arange(big)+.5)/big
    X=np.polyval(l,yy)[:,None]*(1-u)+np.polyval(q,yy)[:,None]*u
    out=nd.map_coordinates(m.astype(float),[np.repeat(yy[:,None],big,1),X],order=1,cval=0); return out
def runs(row):
    d=np.diff(np.r_[0,row.astype(int),0]); return list(zip(np.where(d==1)[0],np.where(d==-1)[0]))
def rips(e):
    """follow every opening from below the cloth up to where it ends"""
    H=len(e); nodes=[]; act=[]
    def new(p): nodes.append(dict(up=p,c={},rows=0)); return len(nodes)-1
    act=[((0,e.shape[1]),new(None))]
    for y in range(H-1,-1,-1):
        rr=[r for r in runs(e[y]) if r[1]-r[0]>=2]; nxt=[]; used={}
        for a,b in rr:
            hit=[(min(b,q)-max(a,p),k) for (p,q),k in act if min(b,q)>max(a,p)]
            if hit: used.setdefault(max(hit)[1],[]).append((a,b))
        for k,ch in used.items():
            if len(ch)==1: nxt.append((ch[0],k)); nodes[k]['c'][y]=ch[0]
            else:
                for c in ch: j=new(k); nodes[j]['c'][y]=c; nxt.append((c,j))
        act=nxt
    kids={}
    for i,n in enumerate(nodes): kids.setdefault(n['up'],[]).append(i)
    top={}
    def peak(i): top[i]=min([min(nodes[i]['c'] or [H])]+[peak(k) for k in kids.get(i,[])]); return top[i]
    peak(0); out=[]
    # A side branch only counts as its own rip when it is deep, otherwise it is a jagged edge of its parent.
    def walk(i,start):
        ks=sorted(kids.get(i,[]),key=lambda k:top[k]); split=min(nodes[i]['c'] or [H-1])
        if not ks: out.append((i,start)); return
        walk(ks[0],start)
        for k in ks[1:]:
            if split-top[k]>=.045*H: walk(k,split)
    walk(0,H-1); res=[]
    for i,start in out:
        if not nodes[i]['c']: continue
        apex=min(nodes[i]['c']); line=np.full(H,np.nan); last=None; j=i; y=apex
        while y<H:
            while j is not None and y not in nodes[j]['c']: j=nodes[j]['up']
            if j is None: line[y:]=last; break
            a,b=nodes[j]['c'][y]; last=(a+b)/2 if last is None or j==i else min(max(last,a+2),b-2); line[y]=last; y+=1
        line[:apex]=line[apex]; res.append((apex/H,(start-apex)/H,nd.uniform_filter1d(line,25)/e.shape[1]))
    return res
prev=[]
for n,(name,parts,under,holes) in R.items():
    big=1024; full=np.zeros((big,big)); x=0; reach=max(p[2] for p in parts)
    for f,top,to,mir,share in parts:
        m=cloth(f)
        if mir: m=m[:,::-1]
        m=flat(m,top); w=big-x if (f,top,to,mir,share)==parts[-1] else int(big*share); h=int(big*to)
        m=nd.binary_dilation(m>.5,iterations=2)
        # keep the outer side lines out of the seams
        full[:h,x:x+w]=np.asarray(Image.fromarray((m*255).astype('uint8')).resize((w,h),Image.BOX,box=(20,0,big-20,big)))/255.; x+=w
    x=0
    for p in parts[:-1]:
        # the seam is whole cloth down to where the damage starts
        x+=int(big*p[4]); full[:int(.30*big),x-14:x+14]=1
    full[:int(.02*big)]=1
    solid=full>.5
    # keep the biggest holes, drop crumbs that hang on nothing
    lab,k=nd.label(~solid); low=lab[-1,0]; size=nd.sum(~solid,lab,range(k+1)); order=[i for i in np.argsort(-size) if i not in (0,low)]
    for i in order[holes:]: solid[lab==i]=True
    lab,k=nd.label(solid); solid=lab==lab[2,big//2]; full=np.where(solid,np.maximum(full,.8),np.minimum(full,.2))
    cuts=[c for c in rips(~solid) if c[0]<reach-.10 and c[1]>.04]
    cuts.sort(key=lambda c:-(c[1])); keep=[]
    for c in cuts:
        w=c[2]; a=int(c[0]*big); at=float(np.mean(w[a:min(big,a+int(.25*big))])); g=round(at*(COLS-1)-.5)
        if g<1 or g>COLS-3 or any(abs(g-k[0])<2 for k in keep): continue
        keep.append((g,c))
    keep.sort(key=lambda k:k[0]); idx=np.linspace(0,big-1,K).astype(int)
    L=[np.zeros(K)]+[k[1][2][idx] for k in keep]+[np.ones(K)]
    for i in range(1,len(L)): L[i]=np.maximum(L[i],L[i-1]+.004)
    L[-1]=np.ones(K); L[0]=np.zeros(K)-.0
    slit=[1.0]+[max(.12,k[1][0]) for k in keep]+[1.0]; g=[-1]+[k[0] for k in keep]+[COLS-1]
    with open(f'rags/{n}.txt','w') as o:
        o.write(name+'\n')
        for i in range(len(g)-1): o.write(f"{g[i]+1} {g[i+1]} {slit[i]:.3f} {slit[i+1]:.3f} "+' '.join(f'{x:.4f}' for x in np.r_[L[i],L[i+1]])+'\n')
    small=lambda a:np.asarray(Image.fromarray((np.clip(a,0,1)*255).astype('uint8')).resize((S,S),Image.BOX))
    small(full).tofile(f'rags/{n}.mask')
    if under:
        # longer, almost no holes, and never the same edge twice
        v=(np.arange(big)*.86).astype(int); lo=solid[v][:,::-1]; lo=nd.binary_dilation(lo|solid[v],iterations=5); small(lo.astype(float)).tofile(f'rags/{n}.under')
    im=np.stack([small(full)]*3,2).copy()
    for l in L[1:-1]:
        for y in range(S): im[y,min(S-1,int(np.interp(y/S*(K-1),range(K),l)*S))]=(255,60,60) if im[y,min(S-1,int(np.interp(y/S*(K-1),range(K),l)*S)),0]<128 else (60,60,255)
    prev.append(im); print(name,len(keep)+1,'strips',[round(s,2) for s in slit[1:-1]])
Image.fromarray(np.hstack(prev)).resize((S*6*4//4,S)).save('rags/preview.png')
