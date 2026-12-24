"""stepped moves with placed feet. a pose = picture of the clip, beats, and where hips and feet are.
places are metres in front of him (-y), to his left (+x); foot turn in degrees outward"""
from sc import *
import idle
def anc(i):
    o=[]
    while PARENT[i]>=0: i=PARENT[i]; o.append(i)
    return o
kids=lambda r:[i for i in range(NB) if r==i or r in anc(i)]
SP=[('pelvis',.34),('spine',.14),('spine2',.14),('chest',.19),('chest2',.19)]; UP={n:kids(B[n]) for n,_ in SP}; LEG=set(sum([kids(B[f'thigh.{s}']) for s in 'LR'],[])); HEAD=kids(B['neck']); R1=lambda ax,deg: about(np.asarray(ax,float),np.radians(np.array([float(deg)])))[0]
def face(G): y=G[B['pelvis']]@np.array([0,-1,0.]); return unit(y*[1,1,0])
def bend(G,lean,twist=0,head=.6,f=None):   # lean toward his front, turn to his left; the head keeps looking ahead
    f=face(G) if f is None else f; ax=np.cross([0,0,1.],f); G=G.copy()
    for n,w in SP: q=[i for i in UP[n] if i not in LEG]; G[q]=R1([0,0,1.],twist*w)@R1(ax,lean*w)@G[q]
    G[HEAD]=R1([0,0,1.],-twist*.8)@R1(ax,-lean*head)@G[HEAD]; return G
REST={s:np.arctan2(*(j[B['toe.'+s]]-j[B['foot.'+s]])[[0,1]]*np.array([1,-1])) for s in 'LR'}; SG=dict(L=1,R=-1); ANK=74; LEN={s:np.linalg.norm(j[B['thigh.'+s]]-j[B['shin.'+s]])+np.linalg.norm(j[B['shin.'+s]]-j[B['foot.'+s]]) for s in 'LR'}
def swivel(O,P,s,pole):   # turn the knee toward the pole without moving hip or ankle
    h,k,f=[P[0,B[x+s]] for x in('thigh.','shin.','foot.')]; u=unit(f-h); a=(k-h)-u*((k-h)@u); b=pole-u*(pole@u)
    if np.linalg.norm(a)<.01 or np.linalg.norm(b)<.05: return O
    a,b=unit(a),unit(b); ang=np.degrees(np.arctan2(np.cross(a,b)@u,a@b)); R=R1(u,ang); O=O.copy()
    for x in('thigh.','thigh2.','knee.','shin.'): O[0,B[x+s]]=R@O[0,B[x+s]]
    return O
def solve(G,root,foot,pole=None,ank=None,lift=None,air=()):
    """foot = place of each ankle with a flat sole; the heel comes up by itself when the ankle would fold or the leg is too short"""
    O=G[None].copy(); r=root[None]; P=place(O,r,j); ank=ank or ANK
    for s in 'LR':
        h,k,f,b=[B[x+s] for x in ('thigh.','shin.','foot.','toe.')]; hip=P[0,h]; mx=.985*LEN[s]; arm=O[0,f]@(j[b]-j[f]); ball=foot[s]+arm; side=np.cross([0,0,1.],unit(arm*[1,1,0])); base=O.copy()
        def go(l):
            R=R1(side,l); o=base.copy(); o[0,f]=R@base[0,f]; t=ball-R@arm; d=t-hip; L=np.linalg.norm(d); t=hip+d*min(1,mx/L); o=legik(o,P,j,s,t[None]); q=place(o,r,j)
            if pole and pole.get(s) is not None: o=swivel(o,q,s,pole[s]); q=place(o,r,j)
            return o,q,np.degrees(np.arccos(np.clip(unit(q[0,b]-q[0,f])@unit(q[0,k]-q[0,f]),-1,1))),L>mx
        l0=(lift or {}).get(s,0.); l=l0; o,q,a,far=go(l)
        while s not in air and (a<ank or far) and l<70: l+=3; o,q,a,far=go(l)
        O,P=o,q
    return O[0],P[0]
def flat(G,s,yaw): R=R1([0,0,1.],np.degrees(-REST[s])*-1*-1 if False else 0); a=SG[s]*np.radians(yaw)-REST[s]; c,q=np.cos(a),np.sin(a); R=np.array([[c,-q,0],[q,c,0],[0,0,1.]]); G[B['foot.'+s]]=G[B['toe.'+s]]=R; return G
# stances: hips (x,y,z), left foot (x,y,turn), right foot (x,y,turn)
READY=((0,.02,.650),(.28,-.13,18),(-.29,.17,36)); WIDE=((0,.02,.60),(.33,-.06,30),(-.33,.08,30))
PLANT=dict(
 combo=[(0,1,4,0,*READY),
  (4,3,4,-14,(-.07,.06,.60),(.30,-.14,16),(-.31,.18,42)),
  (9,1,10,6,(0,-.03,.56),(.33,-.18,14),(-.32,.19,42)),
  (12,3,16,20,(.08,-.08,.50),(.37,-.20,14),(-.36,.24,44)),
  (16,1,10,0,(0,-.02,.57),(.29,.04,26),(-.25,-.14,15,14)),
  (18,3,15,-22,(-.05,-.15,.50),(.28,.40,45),(-.27,-.40,10)),
  (24,1,18,0,(0,.0,.51),(.28,.36,42),(-.27,-.36,12)),
  (27,2,28,0,(.04,.09,.46),(.28,.36,42),(-.27,-.36,14)),
  (29,1,10,0,(0,-.04,.56),(.28,.38,42),(-.28,-.42,12,10)),
  (33,4,24,0,(-.04,-.19,.445),(.30,.42,44),(-.30,-.48,10)),
  (40,2,14,0,(0,-.04,.54),(.29,.34,42),(-.29,-.38,14)),
  (47,2,6,0,(0,.02,.63),(.27,.18,38),(-.27,-.18,18))],
 cross=[(0,1,8,0,*READY),(3,1,12,0,(0,.0,.59),(.27,-.14,22),(-.28,.16,34)),
  (8,3,19,0,(0,.01,.51),*WIDE[1:]),(11,1,16,0,(0,-.02,.50),*WIDE[1:]),
  (16,5,22,0,(0,-.07,.43),(.36,-.10,32),(-.36,.06,32)),(23,2,14,0,(0,-.02,.52),(.35,-.09,32),(-.35,.06,32)),(28,2,8,0,(0,.02,.62),(.27,-.16,22),(-.28,.18,36))],
 burst=[(0,3,12,0,(0,.02,.54),(.31,.18,38),(-.31,-.20,20),{'L':(.05,-.10,.07),'R':(.05,-.10,.07)}),(9,1,8,0,(0,.02,.55),(.31,.18,38),(-.31,-.20,20),{'L':(.03,-.05,.05),'R':(.03,-.05,.05)}),(13,1,2,0,(0,.02,.58),(.31,.18,38),(-.31,-.20,20)),(17,1,0,0,(0,.01,.60),(.31,.18,38),(-.31,-.20,20)),(24,4,0,0,(0,0,.615),(.31,.18,38),(-.31,-.20,20)),
  (40,1,4,0,(0,.01,.58),(.31,.18,38),(-.31,-.20,20)),(43,1,14,0,(0,.02,.51),(.31,.18,38),(-.31,-.20,20)),(47,4,26,0,(0,.02,.43),(.31,.18,38),(-.31,-.20,20)),(52,1,6,0,(0,.0,.53),(.33,.18,38),(-.33,-.20,20)),(56,4,-4,0,(0,-.02,.62),(.36,.20,40),(-.36,-.22,24)),(70,2,12,0,(0,0,.55),(.36,.20,40),(-.36,-.22,24),{'L':(-.08,.04,-.16),'R':(-.08,.04,-.16)}),(98,3,22,0,(0,.02,.50),(.36,.20,40),(-.36,-.22,24),{'L':(-.10,.02,-.26),'R':(-.10,.02,-.26)})])
CLIP=dict(   # picture, beats, lean, twist, hips lower by cm, feet moved (left x,y / right x,y), on the floor? ; or a placed stance
 dash=[(0,3,2,0,4,(0,0),(0,0)),(2,1,0,0,3,(0,0),(0,0)),(4,1,4,0,3,(.06,.12),(-.05,0)),(8,5,4,0,5,(.09,.24),(-.07,0)),(24,1,6,0,6,(.12,.02),(-.10,0)),('p',25,3,20,0,(0,-.02,.46),(.32,.20,36),(-.31,-.26,16)),('p',28,3,10,0,(0,.02,.60),(.28,.18,36),(-.27,-.20,16))],
 big=[(0,2,4,0,4,(.05,.06),(-.06,0)),(1,1,0,0,4,(.05,.04),(-.06,0)),(2,1,0,0,5,(.06,0),(-.06,0)),(4,2,2,0,7,(.08,0),(-.10,-.06)),(8,1,4,0,6,(.08,0),(-.10,-.06)),(11,2,6,0,5,(.08,0),(-.10,-.06)),(12,1,4,0,3,(.06,0),(-.08,-.03)),(14,1,4,0,3,(.07,.10),(-.05,0)),(17,4,4,0,5,(.09,.22),(-.07,0)),(22,1,2,0,3,(.06,.08),(-.05,0)),(24,1,4,0,3,(0,0),(0,0)),(25,1,4,0,3,(0,0),(0,0)),(26,1,4,0,3,(0,0),(0,0)),(28,1,4,0,2,(0,0),(0,0)),(30,2,6,0,2,(0,0),(0,0)),(32,1,6,0,5,(.05,-.05),(-.04,.05)),(33,1,10,0,8,(.08,-.06),(-.06,.05)),
  ('p',37,3,14,0,(.08,-.09,.455),(.38,-.20,14),(-.38,.26,46),{'R':(-.10,-.56,.30,1)}),('p',46,3,8,0,(.02,-.03,.55),(.36,-.17,16),(-.36,.23,42),{'R':(-.16,-.46,.44,1),'L':(.0,-.05,-.12)}),('p',50,3,8,0,(0,.02,.61),(.29,-.13,18),(-.30,.18,38))])
def save(n,G,P,hold,rate,keys,**k):
    G,P,hold=np.array(G),np.array(P),np.array(hold); fl=min(soles(v,j,G,P,s)[...,2].min() for s in 'LR'); np.savez(f'mo/s_{n}.npz',G=G,P=P,hold=hold,rate=float(rate),keys=np.array(keys,float),speed=0.,fps=float(rate),**k); hp=P[:,0,2]; an=np.linalg.norm(P[:,B['foot.L'],:2]-P[:,B['foot.R'],:2],axis=1); print(f'{n:6s}{len(G):3d} poses, {hold.sum()/rate:.2f} s, lowest foot {fl*100:.1f} cm, hips {hp.min():.2f}-{hp.max():.2f}, feet apart {an.min():.2f}-{an.max():.2f}')
def nudge(g,r,mv,out=.8):   # three numbers move the hand from where it is, a fourth means: a place in the world
    for s,q in mv.items(): P=place(g[None],r[None],j)[0]; to=np.array(q[:3],float) if len(q)>3 else P[B['hand.'+s]]+np.array([SG[s]*q[0],q[1],q[2]]); g=reach(g,r,s,to,np.array([SG[s]*out,.55,-.25]))
    return g
def placed(G,lean,twist,hips,L,R,hands=None):
    g=bend(G,lean,twist); g=nudge(g,np.array(hips,float),hands) if hands else g; lift={}; ft={}; pole={}
    for s,q in (('L',L),('R',R)): flat(g,s,q[2]); ft[s]=np.array([q[0],q[1],j[B['foot.'+s]][2]]); lift[s]=0; a=SG[s]*np.radians(q[2]+4); pole[s]=np.array([np.sin(a),-np.cos(a),.0])
    for s,q in (('L',L),('R',R)):
        if len(q)>3: ft[s]=ft[s]+[0,0,q[3]/100]; lift[s]=24.
    return solve(g,np.array(hips,float),ft,pole,lift=lift)
def turned(G,deg): R=R1([0,0,1.],deg); return R@G
def build(n):
    d=np.load(f'mo/k_{n}.npz'); G,P=d['G'],d['P']; OG,OP,H,KY=[],[],[],[]; lk={}
    for K in PLANT.get(n) or CLIP[n]:
        if n in PLANT or K[0]=='p':
            K=K[1:] if K[0]=='p' else K; hd=K[-1] if isinstance(K[-1],dict) else None; K=K[:-1] if hd else K; q,h,lean,tw,hips,L,R=K; g=G[q]; f=face(g); 
            if n in('dash','big'): g=turned(g,0)
            o,p=placed(g,lean,tw,hips,L,R,hd); lk={}
        else:
            q,h,lean,tw,dr,dl,dr_=K; g=bend(G[q],lean,tw); f=face(G[q]); sd=np.array([-f[1],f[0],0]); root=P[q,0]-[0,0,dr/100]; ft,pole,air={},{},[]
            for s,mv in (('L',dl),('R',dr_)):
                ft[s]=P[q,B['foot.'+s]]+np.array([mv[0],mv[1],0]); k=P[q,B['shin.'+s]]-P[q,B['thigh.'+s]]; air+=[s] if soles(v,j,G[q:q+1],P[q:q+1],s)[...,2].min()>.05 else []; fd=unit((G[q,B['foot.'+s]]@(j[B['toe.'+s]]-j[B['foot.'+s]]))*[1,1,0]); pole[s]=R1([0,0,1.],SG[s]*10)@unit(k*[1,1,.0]+fd*.2+f*.1)
            o,p=solve(g,root,ft,pole,air=air)
        OG.append(o); OP.append(p); H.append(h); KY.append(q)
    save(n,OG,OP,H,16,KY)
def at(G,P,x):
    n=len(G); a=int(np.floor(x))%n; b=(a+1)%n; f=x-np.floor(x); R=Ro.from_matrix(np.swapaxes(G[a],1,2)@G[b]).as_rotvec()*f; return G[a]@Ro.from_rotvec(R).as_matrix(),P[a,0]*(1-f)+P[b,0]*f,{s:P[a,B['foot.'+s]]*(1-f)+P[b,B['foot.'+s]]*f for s in 'LR'}
def do_idle():   # eight breathing shapes, the empty bottom is held longest
    G,P,z=idle.make(base='idle-sword',f0=0,hip=-7,low=0,grip=78,back=0,head=-14,inn=.9); x=[0,9,18,28,38,48,57,66]; H=[4,2,2,3,2,2,2,3]; b=idle.br(); OG,OP=[],[]
    for q in x: o,p=placed(G[q],7,0,(0,.0,.60+.045*b[q]),(.29,-.10,20),(-.30,.15,36),{'L':(.08,-.03,.09),'R':(.08,-.05,.09)}); OG.append(o); OP.append(p)
    save('idle',OG,OP,H,8,x)
def turnto(a,b): a,b=unit(a),unit(b); ax=np.cross(a,b); n=np.linalg.norm(ax); return np.eye(3) if n<1e-6 else R1(ax/n,np.degrees(np.arctan2(n,a@b)))
def reach(G,r,s,to,pole):   # put a hand at a place, the elbow goes toward the pole
    G=G.copy(); P=place(G[None],r[None],j)[0]; u,f,h=[B[x+s] for x in('upper.','fore.','hand.')]; a,b=np.linalg.norm(P[f]-P[u]),np.linalg.norm(P[h]-P[f]); d=to-P[u]; L=min(np.linalg.norm(d),.97*(a+b)); d=unit(d); c=(a*a+L*L-b*b)/(2*a*L); pl=unit(pole-d*(pole@d)); e=P[u]+d*a*c+pl*a*np.sqrt(max(0,1-c*c))
    q=kids(u); G[q]=turnto(P[f]-P[u],e-P[u])@G[q]; P=place(G[None],r[None],j)[0]; q=kids(f); G[q]=turnto(P[h]-P[f],P[u]+d*L-P[f])@G[q]; return G
NM=[b for b,_ in json.load(open('bones.json'))]; MIR=[NM.index(b[:-1]+dict(L='R',R='L')[b[-1]]) if b.endswith(('.L','.R')) else i for i,b in enumerate(NM)]; FX=np.diag([-1.,1,1])
def mirrored(G,P): return FX@G[MIR]@FX,P[MIR]*[-1,1,1]
def yaw(R): y=R@np.array([0,-1,0.]); return np.degrees(np.arctan2(y[0],-y[1]))
def do_run(T=.632,V=2.88,keys=(2.5,8,13.5,19.5),wide=.125,front=-.37,twist=.5,head=14,hx=.37,hy=.17,sw=.15):
    """the free anime run (mo/k_run.npz, 60 a second). its legs stay as they are, one half and its mirror, so both sides match. only the arms trail behind him.
    T = seconds a cycle takes in the game (.6 / the .95 in src/player/visual.rs), V = metres a second he runs there: a foot on the floor moves back exactly as much per drawing"""
    d=np.load('mo/k_run.npz'); G0,P0=d['G'],d['P']; st=T*V/8; r=[]
    for k,t in enumerate(keys): r.append(at(G0,P0,t)[:2])
    OG,OP=[],[]
    for k in range(4):
        g,root=r[k][0].copy(),r[k][1].copy(); root[:2]=0; raw=place(g[None],root[None],j)[0]; sh=yaw(g[B['chest2']])-yaw(g[0]); ax=np.array([1.,0,0])
        g=bend(g,0,-sh*twist,f=np.array([0,-1.,0])); q=kids(B['neck']); g[q]=R1(ax,-head*.5)@g[q]; q=kids(B['head']); g[q]=R1(ax,-head*.5)@g[q]
        ft,pole={}, {}
        for s in 'LR':
            a=raw[B['foot.'+s]].copy(); a[0]=SG[s]*wide
            if s=='L' and k<3: a[1]=front+st*k
            ft[s]=a; h_,k_,f_=[raw[B[x+s]] for x in('thigh.','shin.','foot.')]; u_=unit(f_-h_); b_=(k_-h_)-u_*((k_-h_)@u_); pole[s]=unit(b_)+np.array([SG[s]*.10,0,0])   # the knee bends the way the animator bent it
        for it in range(3):   # the planted sole ends exactly on the floor
            o,p=legs(g,root,ft,pole)
            if k<3: ft['L'][2]-=soles(v,j,o[None],p[None],'L')[...,2].min()
        g=o
        for s in 'LR':   # arms trail behind him and swing a little against the legs
            c=np.cos(2*np.pi*k/8+.35)*(1 if s=='R' else -1); to=np.array([SG[s]*(hx+.02*abs(c)),hy-sw*c,root[2]+.03+.05*max(0,-c)]); g=reach(g,root,s,to,np.array([SG[s]*.7,.75,.25])); g=turnarm(g,root,s,-SG[s]*85)
        OG.append(g); OP.append(place(g[None],root[None],j)[0])
    for k in range(4): g,p=mirrored(OG[k],OP[k]); OG.append(g); OP.append(p)
    save('run',OG,OP,[1]*8,12,np.arange(8.),stride=T*V)
def turnarm(G,root,s,deg):   # the whole arm turns outward, so a blade can trail behind him without breaking his wrist
    G=G.copy(); P=place(G[None],root[None],j)[0]; a=unit(P[B['fore.'+s]]-P[B['upper.'+s]]); f=unit(P[B['hand.'+s]]-P[B['fore.'+s]]); G[B['upper2.'+s]]=R1(a,deg*.4)@G[B['upper2.'+s]]
    G[B['fore.'+s]]=R1(f,deg*.6)@G[B['fore.'+s]]; q=[i for i in kids(B['fore2.'+s])]; G[q]=R1(f,deg)@G[q]; return G
def legs(G,root,ft,pole):
    O=G[None].copy(); rr=root[None]; P=place(O,rr,j)
    for s in 'LR':
        h=P[0,B['thigh.'+s]]; e=ft[s]-h; L=np.linalg.norm(e); t=h+e*min(1,.985*LEN[s]/L); O=legik(O,P,j,s,t[None]); P=place(O,rr,j); O=swivel(O,P,s,pole[s]); P=place(O,rr,j)
    return O[0],P[0]
def do_flip():   # in the air: coil, tuck, tuck turned over, open with both blades up. the game itself turns him over
    d=np.load('mo/k_cross.npz')['G']; OG,OP=[],[]; z=.62
    for q,lean,tw,L,R,hl,hr in ((0,34,26,(.20,-.24,.34),(-.16,.16,.26),(-.02,-.26,-.20),(-.34,.16,-.18)),
        (0,46,18,(.17,-.27,.42),(-.17,-.12,.36),(-.17,-.24,-.13),(.15,-.28,-.19)),
        (0,40,-16,(.17,-.14,.36),(-.17,-.27,.42),(-.17,-.26,-.17),(.16,-.24,-.11)),
        (8,6,0,(.27,-.22,.30),(-.27,.06,.24),(.24,-.10,.42),(-.24,-.10,.42))):
        g=bend(d[q],lean,tw,head=.35); r=np.array([0,.02,z]); f=face(g)
        c=place(g[None],r[None],j)[0][B['chest2']]
        for s_,h in(('L',hl),('R',hr)): g=reach(g,r,s_,c+np.array(h),np.array([SG[s_]*.8,.4,-.3]))
        for s_ in 'LR': g[B['foot.'+s_]]=g[B['toe.'+s_]]=R1([1.,0,0],38)@flat(g,s_,14)[B['foot.'+s_]]
        pole={s_:np.array([SG[s_]*.45,-1,.25]) for s_ in 'LR'}; o,p=solve(g,r,{'L':np.array(L),'R':np.array(R)},pole,air=['L','R']); OG.append(o); OP.append(p)
    save('flip',OG,OP,[2,3,3,2],16,[0,1,2,3])
if __name__=='__main__': [build(n) for n in('dash','combo','cross','big','burst')]; do_idle(); do_run(); do_flip()
