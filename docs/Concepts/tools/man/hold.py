"""his moves (mo/s_*.npz, not changed) -> the same moves with the new daggers in his hands (mo/h_*.npz).
only the wrist, the fingers and the twist of the lower arm move. for every held pose: where the point should go, then the closest way his wrist can really do that without cutting him, the floor or the other blade"""
import json, numpy as np, sys
from scipy.spatial import cKDTree
BN=[b for b,_ in json.load(open('bones.json'))]; J=np.load('j.npy'); I={b:i for i,b in enumerate(BN)}; d=dict(np.load('parts.npz')); u=lambda a: a/np.maximum(np.linalg.norm(a,axis=-1,keepdims=True),1e-9)
IDLE=dict(R=(-.50,-.22,.84),L=(.50,-.22,.84)); m=lambda v: (-v[0],v[1],v[2])
def pair(v): return dict(R=v,L=m(v))
ROLL=dict(run=200)   # how far a hand may turn over. running, his whole arm turns with it
def q(k): c=np.cos(2*np.pi*k/8+.35); return (.60+.06*c,.72-.06*c,.30-.12*c)   # c = 1: this arm is in front
W=dict(   # where the points go: x to his left, -y in front of him, z up. 'b' = turns with his chest (the flip)
 idle=[IDLE]*8,
 run=[dict(R=(-q(k)[0],q(k)[1],q(k)[2]),L=q(k+4)) for k in range(8)],   # both blades trail behind him, half a step apart
 combo=[IDLE,dict(R=(-.35,.65,.65),L=(.45,-.30,.85)),dict(R=(.35,-.9,.15),L=(.5,-.1,.85)),dict(R=(.80,-.50,.30),L=(.55,.55,.60)),dict(R=(-.30,-.40,.85),L=(-.35,-.90,.15)),dict(R=(-.50,.10,.85),L=(-.85,-.40,.28)),dict(R=(-.5,.0,.85),L=(.30,-.50,.80)),pair((-.75,-.10,.62)),pair((-.50,-.80,.20)),pair((-.60,-.70,.38)),pair((-.50,-.60,.60)),IDLE],
 cross=[pair((-.42,-.35,.85)),pair((-.40,-.10,.90)),pair((-.35,.62,.68)),pair((-.30,-.65,.65)),pair((-.45,-.85,-.05)),pair((-.50,-.70,.42)),IDLE],
 flip=[pair((-.55,-.10,.80,'b'))]*3+[pair((-.45,.35,.80))],
 dash=[dict(R=(.30,.75,.60),L=(.50,-.30,.80)),dict(R=(.40,.60,.70),L=(.45,-.45,.75)),dict(R=(-.85,-.40,.32),L=(.75,-.35,.55)),dict(R=(-.60,.70,.38),L=(.80,-.25,.52)),dict(R=(-.80,.30,.50),L=(.70,-.30,.62)),dict(R=(-.75,.10,.62),L=(.75,-.40,.52)),dict(R=(-.60,-.05,.75),L=(.58,-.30,.75))],
 burst=[pair((-.60,-.50,.62)),dict(R=(-.60,-.35,.70),L=(.30,-.50,.80)),dict(R=(-.70,-.10,.68),L=(.25,-.30,.92)),dict(R=(-.75,.0,.62),L=(.20,-.15,.97)),dict(R=(-.75,.0,.62),L=(.15,-.10,.98)),dict(R=(-.72,-.10,.65),L=(.20,-.30,.93)),dict(R=(-.15,-.75,.62),L=(.35,-.60,.72)),dict(R=(.50,-.60,.62),L=(-.55,-.50,.67)),pair((-.60,-.30,.72)),pair((-.78,-.10,.62)),pair((-.78,-.10,.60)),pair((-.78,-.12,.58))])
def frame(s):   # his hand at rest: along the hand, toward the thumb
    f=u(J[I['finger3-1.'+s]]-J[I['hand.'+s]]); t=J[I['finger2-1.'+s]]-J[I['finger5-1.'+s]]; t=u(t-f*(t@f)); return np.stack([f,t,np.cross(f,t)],1)
REST={s:frame(s) for s in 'RL'}; ARM={s:[I[x+'.'+s] for x in ['shoulder','upper','upper2','fore','fore2','hand']+[f'finger{a}-{b}' for a in range(1,6) for b in range(1,4)]] for s in 'RL'}; HAND={s:ARM[s][5:] for s in 'RL'}
def at(s):   # the middle of the fist, in the hand at rest, from the wrist
    k=I['finger3-1.'+s]; return J[k]+(J[I['finger3-2.'+s]]-J[k])*.45-J[I['hand.'+s]]
def hollow(G,P,s):   # where the handle goes: the hollow of the fist in this pose, seen from the hand at rest
    h=I['hand.'+s]; c=np.mean([np.mean([P[I[f'finger{f}-1.{s}']],P[I[f'finger{f}-2.{s}']],P[I[f'finger{f}-3.{s}']],P[h]*.30+P[I[f'finger{f}-1.{s}']]*.70],0) for f in (3,4)],0); return G[h].T@(c-P[h])
def cloud(G,P):
    V,N,O=[],[],[]
    for v,f,w,z in ((d['v'],d['f'],d['w'],1),(d['sv'],d['sf'],d['w'],1),(d['tv'],d['tf'],d['tw'],1),(d['bv'],d['bf'],d['bw'],3)):
        k=np.unique(f[f>=0])[::z]; x=np.einsum('vb,vbi->vi',w[k],np.einsum('bij,vbj->vbi',G,v[k][:,None]-J[None])+P[None]) ; V.append(x); a=v[f[:,0]]; n=np.cross(v[f[:,1]]-a,v[f[:,2]]-a); nn=np.zeros_like(v); [np.add.at(nn,f[:,q],n) for q in range(3)]; N.append(u(np.einsum('vb,bij,vj->vi',w[k],G,nn[k]))); O.append(w[k])
    return np.concatenate(V),np.concatenate(N),np.concatenate(O)
SLIDE=.0; LONG=dict(R=.84,L=.81); S=np.r_[-.15,-.10,np.linspace(.15,1,12)]
def sphere(n=2600): k=np.arange(n)+.5; z=1-2*k/n; a=np.pi*(1+5**.5)*k; r=np.sqrt(1-z*z); return np.stack([r*np.cos(a),r*np.sin(a),z],1)
DIR=sphere()
def solve(n):
    q=np.load(f'mo/s_{n}.npz'); G_,P_=q['G'],q['P']; oG,oP,M,T,rep=[],[],[],[],[]
    for k in range(len(G_)):
        G,P=G_[k].copy(),P_[k].copy(); V,N,O=cloud(G,P); best={}
        for turn in range(2):
            for s in 'RL':
                AT=hollow(G_[k],P_[k],s); h=I['hand.'+s]; a=u(P[h]-P[I['fore.'+s]]); up=u(P[I['fore.'+s]]-P[I['upper.'+s]]); th0=u(G_[k][h]@REST[s][:,1]); th0=u(th0-a*(th0@a)); b=np.sqrt(max(0,1-(a@up)**2)); nt=u(-up+a*(a@up)) if b>.05 else th0; w=np.clip((b-.25)/.3,0,1); nt=u(nt*w+th0*(1-w)); nt=u(nt-a*(nt@a))
                want=W[n][k][s]; want=u(np.array(want[:3],float)) if len(want)==3 else u(G[I['chest']]@np.array(want[:3],float))
                D=np.concatenate([DIR,[want]]); c=D@a; th=u(D-c[:,None]*a); psi=np.degrees(np.arccos(np.clip(c,-1,1))); gam=np.clip(psi,62,102); dev=psi-gam   # first the grip slides in the palm, then the wrist bends
                lim=np.where(dev>0,28,-38); over=np.maximum(0,np.abs(dev)-np.abs(lim)); roll=np.degrees(np.arctan2(np.einsum('ij,j->i',np.cross(nt[None],th),a),th@nt)); ro=np.maximum(0,np.abs(roll)-ROLL.get(n,98))
                cost=2*(1-D@want)+(over/14)**2+(ro/18)**2+.10*(np.abs(dev)/35)**2+.06*(roll/80)**2
                dl=np.radians(dev)[:,None]; f=np.cos(dl)*a+np.sin(dl)*th; t2=-np.sin(dl)*a+np.cos(dl)*th; H=np.stack([f,t2,np.cross(f,t2)],2)@REST[s].T; g=P[h]+np.einsum('nij,j->ni',H,AT); edge=u(f-D*np.einsum('ni,ni->n',f,D)[:,None])
                good=np.argsort(cost)[:700]; mask=O[:,ARM[s]].sum(1)<.5; tr=cKDTree(V[mask]); Nm=N[mask]; Vm=V[mask]
                X=g[good][:,None,None]+D[good][:,None,None]*(S*LONG[s])[None,:,None,None]+edge[good][:,None,None]*np.array([-.055,0,.055])[None,None,:,None]; dd,ii=tr.query(X.reshape(-1,3)); sd=np.einsum('ij,ij->i',X.reshape(-1,3)-Vm[ii],Nm[ii]); dd=np.where((sd<0)&(dd<.2),-dd,dd).reshape(len(good),-1)
                end=np.maximum(0,.0-dd[:,:6].min(1)); pen=np.maximum(0,.035-dd[:,6:].min(1)); low=np.maximum(0,.03-X[:,2:,:,2].min((1,2))); c2=cost[good]+(end/.03)**2*.05+(pen/.03)**2*1.5+(low/.03)**2*1.5
                arm=V[O[:,ARM[s][:5]].sum(1)>.6]; ta=cKDTree(arm); e,_=ta.query(X[:,6:].reshape(-1,3)); c2+=(np.maximum(0,.05-e.reshape(len(good),-1).min(1))/.03)**2
                o='L' if s=='R' else 'R'
                if o in best:   # the two blades and the other fist
                    Y=best[o]['X']; e,_=cKDTree(Y).query(X.reshape(-1,3)); c2+=(np.maximum(0,.07-e.reshape(len(good),-1).min(1))/.04)**2; e,_=cKDTree(best[o]['g'][None]).query(X.reshape(-1,3)); c2+=(np.maximum(0,.10-e.reshape(len(good),-1).min(1))/.04)**2
                i=int(np.argmin(c2)); z=good[i]; best[s]=dict(H=H[z],t=D[z],gam=gam[z],dev=dev[z],roll=roll[z],g=g[z],X=X[i].reshape(-1,3),end=end[i],pen=pen[i],low=low[i],off=np.degrees(np.arccos(np.clip(D[z]@want,-1,1))),f=f[z],a=a,cost=c2[i])
        Mt=[]
        for s in 'RL':
            b=best[s]; h=I['hand.'+s]; R=b['H']@G[h].T; r0=np.degrees(np.arctan2(np.cross(u(G[h]@REST[s][:,1]-b['a']*((G[h]@REST[s][:,1])@b['a'])),u(b['H']@REST[s][:,1]-b['a']*((b['H']@REST[s][:,1])@b['a'])))@b['a'],u(G[h]@REST[s][:,1]-b['a']*((G[h]@REST[s][:,1])@b['a']))@u(b['H']@REST[s][:,1]-b['a']*((b['H']@REST[s][:,1])@b['a']))))
            p=P[h].copy()
            for x in HAND[s]: P[x]=p+R@(P[x]-p); G[x]=R@G[x]
            from scipy.spatial.transform import Rotation as Ro
            G[I['fore2.'+s]]=Ro.from_rotvec(b['a']*np.radians(r0*.5)).as_matrix()@G[I['fore2.'+s]]
            z=b['t']; e=u(b['f']-z*(b['f']@z)); M4=np.eye(4); M4[:3,:3]=np.stack([-e,np.cross(z,-e),z],1); M4[:3,3]=b['g']+z*SLIDE; Mt.append(M4); rep.append(f"{n:5s}{k:3d} {s} off {b['off']:4.0f}  bend {b['dev']:4.0f} roll {b['roll']:4.0f} grip {b['gam']:3.0f}  into him {b['pen']*100:4.1f} end {b['end']*100:3.1f}  floor {b['low']*100:4.1f}  point ({b['t'][0]:5.2f}{b['t'][1]:6.2f}{b['t'][2]:6.2f}) high {b['g'][2]+b['t'][2]*LONG[s]:.2f}")
        oG.append(G); oP.append(P); M.append(Mt)
    np.savez(f'mo/h_{n}.npz',**{**{k:q[k] for k in q.files},'G':np.array(oG),'P':np.array(oP),'M':np.array(M)}); return rep
if __name__=='__main__':
    from concurrent.futures import ProcessPoolExecutor as X
    N_=sys.argv[1:] or list(W)
    with X(7) as x: [print('\n'.join(r)) for r in x.map(solve,N_)]
