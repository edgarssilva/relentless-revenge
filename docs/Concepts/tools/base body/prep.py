"""Read the CC0 MakeHuman body once: mesh, sliders, joints, weights -> data.npz. Turned so z is up and he faces -y, in metres."""
import numpy as np, json, os, glob
D='../vendor/mh/makehuman/data/'; V=[]; F=[]; grp=[]; g=None; VT=[]; FT=[]
for l in open(D+'3dobjs/base.obj'):
    if l.startswith('v '): V.append([float(x) for x in l.split()[1:4]])
    elif l.startswith('vt '): VT.append([float(x) for x in l.split()[1:3]])
    elif l.startswith('g '): g=l.split()[1]
    elif l.startswith('f '): f=[int(x.split('/')[0])-1 for x in l.split()[1:]]; F.append(f if len(f)==4 else f+[f[-1]]); grp.append(g); u=[int(x.split('/')[1])-1 for x in l.split()[1:]]; FT.append(u if len(u)==4 else u+[u[-1]])
V=np.array(V); F=np.array(F); grp=np.array(grp); body=F[grp=='body']; nb=body.max()+1; print('body', nb, len(body))
turn=lambda a: np.stack([a[:,0],-a[:,2],a[:,1]],1)/10
def tgt(p):
    o=np.zeros_like(V)
    for l in open(D+'targets/'+p+'.target'):
        if l[0]=='#' or not l.strip(): continue
        i,*x=l.split(); o[int(i)]=[float(v) for v in x]
    return turn(o).astype(np.float32)
mac={f'{m}{w}':tgt(f'macrodetails/universal-male-young-{m}muscle-{w}weight') for m in ('min','average','max') for w in ('min','average','max')}
race=sum(tgt(f'macrodetails/{r}-male-young') for r in ('caucasian','asian','african'))/3
S={}
def pair(name, dec, inc, sides=False):
    for k,p in (('-',dec),('+',inc)): S[name+k]=sum(tgt(p.replace('l-',s+'-',1) if sides else p) for s in (('l','r') if sides else ('',)))
A='armslegs/l-'
for n in ('upperarm-muscle','upperarm-shoulder-muscle','upperarm-scale-horiz','upperarm-scale-depth','lowerarm-muscle','lowerarm-scale-horiz','lowerarm-scale-depth','hand-scale','hand-fingers-diameter','hand-fingers-length','upperleg-muscle','upperleg-scale-horiz','upperleg-scale-depth','lowerleg-muscle','lowerleg-scale-horiz','lowerleg-scale-depth','foot-scale','foot-scale-horiz','leg-valgus'):
    dec,inc=[p for p in (f'armslegs/l-{n}-decr',f'armslegs/l-{n}-incr')]
    for k,p in (('-',dec),('+',inc)): S[n+k]=tgt(p)+tgt(p.replace('/l-','/r-'))
for n in ('shoulder-dist','upperarm-length','lowerarm-length','upperleg-height','lowerleg-height','napetowaist-dist','waisttohip-dist','waist-circ','bust-circ','neck-circ','neck-height','wrist-circ','hips-circ','frontchest-dist','thigh-circ','calf-circ','ankle-circ','knee-circ'): pair(n,f'measure/measure-{n}-decr',f'measure/measure-{n}-incr')
for n in ('torso-muscle-dorsi','torso-muscle-pectoral','torso-scale-depth','torso-scale-horiz','torso-vshape'): pair(n,f'torso/{n}-decr',f'torso/{n}-incr')
for n in ('hip-scale-horiz','hip-scale-depth'): pair(n,f'hip/{n}-decr',f'hip/{n}-incr')
pair('stomach-tone','stomach/stomach-tone-decr','stomach/stomach-tone-incr')
hs=[os.path.basename(x)[:-7] for x in sorted(glob.glob(D+'targets/head/*.target'))]; print(hs)
for n in ('head-scale-horiz','head-scale-vert','head-scale-depth'): pair(n,f'head/{n}-decr',f'head/{n}-incr')
for n in ('neck-scale-depth','neck-scale-horiz','neck-scale-vert','neck-back-scale-depth'): pair(n,f'neck/{n}-decr',f'neck/{n}-incr')
pair('neck-forward','neck/neck-trans-backward','neck/neck-trans-forward'); pair('buttocks-volume','buttocks/buttocks-volume-decr','buttocks/buttocks-volume-incr'); pair('torso-scale-vert','torso/torso-scale-vert-decr','torso/torso-scale-vert-incr')
for n in ('foot-scale-depth','hand-fingers-distance'):
    for k,p in (('-',f'armslegs/l-{n}-decr'),('+',f'armslegs/l-{n}-incr')): S[n+k]=tgt(p)+tgt(p.replace('/l-','/r-'))
# trapezius, made by hand: the slope from the neck to the shoulder fills up
P_=(turn(V)+race); N_=np.zeros_like(P_); fn=np.cross(P_[body[:,2]]-P_[body[:,0]],P_[body[:,3]]-P_[body[:,1]]); [np.add.at(N_,body[:,i],fn) for i in range(4)]; N_/=np.linalg.norm(N_,axis=1,keepdims=True)+1e-9; o=np.zeros_like(P_)
for s in (1,-1):
    a,b=np.array([.035*s,.012,.70]),np.array([.135*s,.008,.635]); t=np.clip((P_-a)@(b-a)/((b-a)@(b-a)),0,1); d=np.linalg.norm(P_-(a+t[:,None]*(b-a)),axis=1); w=np.exp(-(d/.042)**2)*np.clip(N_[:,2]*1.3+N_[:,1]*.5,0,1)*np.sin(np.pi*np.clip(.18+t*.72,0,1)); w[nb:]=0; o+=w[:,None]*np.array([0,.006,.03])
b_=np.zeros_like(P_); w=np.exp(-(P_[:,0]/.12)**2-((P_[:,2]-.625)/.085)**2)*np.clip(N_[:,1]*1.4,0,1); w[nb:]=0; b_[:,1]=.032*w; b_[:,2]=.008*w; S['upper-back+']=b_.astype(np.float32); S['upper-back-']=(-.3*b_).astype(np.float32)
S['trapezius+']=o.astype(np.float32); S['trapezius-']=(-.4*o).astype(np.float32)
rig=json.load(open(D+'rigs/default.mhskel'))
# made by hand: elbow point, kneecap, and the forearm thick below the elbow then flat to the wrist
jp=lambda b: P_[rig['joints'][rig['bones'][b]['head']]].mean(0); el=np.zeros_like(P_); lt=np.zeros_like(P_); kc=np.zeros_like(P_); fa=np.zeros_like(P_)
for s in 'LR':
    E,Wr,Sh=jp('lowerarm01.'+s),jp('wrist.'+s),jp('upperarm01.'+s); ax=(Wr-E)/np.linalg.norm(Wr-E); d=np.array([0,1.,0]); d-=ax*(d@ax); d/=np.linalg.norm(d); near=np.zeros(len(P_)); near[:nb]=1; r=P_-E; al=r@ax; ra=np.linalg.norm(r-al[:,None]*ax,axis=1); near*=ra<.09
    el+=(near*np.exp(-((al+.004)/.02)**2-((r-al[:,None]*ax-d*(r@d)[:,None])**2).sum(1)/.017**2)*np.clip(N_@d,0,1))[:,None]*d*.011; L=np.linalg.norm(Wr-E); t=al/L; fa+=(near*(.0075*np.exp(-((t-.24)/.15)**2)-.0045*np.exp(-((t-.80)/.16)**2)))[:,None]*N_
    K=jp('lowerleg01.'+s); Hp=jp('upperleg01.'+s); ax=(Hp-K)/np.linalg.norm(Hp-K); r=P_-K; al=r@ax/np.linalg.norm(Hp-K); ra=np.linalg.norm(r-(r@ax)[:,None]*ax,axis=1); w=np.exp(-((al-.30)/.15)**2)*(ra<.12)*(np.sign(P_[:,0])==np.sign(K[0]))*(.6+.4*np.abs(N_[:,1])); w[nb:]=0; lt+=.011*w[:,None]*(N_-(N_@ax)[:,None]*ax); w=np.exp(-((r[:,0])/.024)**2-((r[:,2]-.012)/.03)**2)-.55*np.exp(-((r[:,0])/.032)**2-((r[:,2]+.045)/.016)**2); w[nb:]=0; kc+=(w*np.clip(-N_[:,1],0,1)*(np.abs(r[:,0])<.09))[:,None]*np.array([0,-.009,0])
for n,o in (('elbow',el),('lower-thigh',lt),('kneecap',kc),('forearm-shape',fa)): S[n+'+']=o.astype(np.float32); S[n+'-']=(-o).astype(np.float32)
rig=json.load(open(D+'rigs/default.mhskel')); W=json.load(open(D+'rigs/default_weights.mhw'))['weights']
names=sorted({k[:-1] for k in S}); print(len(names), names)
bones=list(rig['bones']); wt=np.zeros((nb,len(bones)),np.float32)
for b,l in W.items():
    if b in rig['bones']:
        for i,w in l:
            if i<nb: wt[i,bones.index(b)]=w
wt/=np.maximum(wt.sum(1,keepdims=True),1e-9)
J=rig['joints']; heads=[J[rig['bones'][b]['head']] for b in bones]; tails=[J[rig['bones'][b]['tail']] for b in bones]
used=sorted({i for l in heads+tails for i in l}); keep=np.array(list(range(nb))+[i for i in used if i>=nb]); pos={k:i for i,k in enumerate(keep)}
mk=lambda ls: np.array([[1/len(l)*(pos_ in [pos[i] for i in l]) for pos_ in range(len(keep))] for l in ls],np.float32)
def jm(ls):
    M=np.zeros((len(ls),len(keep)),np.float32)
    for r,l in enumerate(ls):
        for i in l: M[r,pos[i]]+=1/len(l)
    return M
np.savez_compressed('data.npz', V=(turn(V)+race)[keep].astype(np.float32), F=body, nb=nb, names=names, T=np.stack([np.stack([S[n+'-'][keep],S[n+'+'][keep]]) for n in names]), mac=np.stack([np.stack([mac[m+w][keep] for w in ('min','average','max')]) for m in ('min','average','max')]), W=wt, bones=bones, parent=[bones.index(rig['bones'][b]['parent']) if rig['bones'][b]['parent'] else -1 for b in bones], UV=np.array(VT,np.float32)[np.array(FT)[grp=='body']], H=jm(heads), Tl=jm(tails))
print('ELBOW', np.abs(el).max(), (np.abs(el).max(1)>.002).sum(), 'KNEE', np.abs(kc).max(), (np.abs(kc).max(1)>.002).sum(), 'FORE', np.abs(fa).max()); print('ok', len(keep), os.path.getsize('data.npz')/1e6,'MB')
