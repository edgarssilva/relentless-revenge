"""the sculpted man in place of the slider man: same bone names, his own joints and weights"""
import sys, os, json, glob, numpy as np; W_=os.path.dirname(os.path.abspath(__file__)); H=W_+'/../base body'; sys.path.insert(0,H); sys.path.insert(0,W_)
wt=np.load(W_+'/wt.npz')['w']
import human, horbit, hfit, mocap
from mocap import *
FT={s:np.flatnonzero(wt[:,[B["foot."+s],B["toe."+s]]].sum(1)>.6) for s in "LR"}
for m in (human,horbit,hfit,mocap): m.WT=wt; m.FT=FT
WT=wt; mocap.FS={s:(lambda f: f[np.argsort(wt[f][:,B["toe."+s]])][::max(len(f)//90,1)])(FT[s]) for s in "LR"}
v=np.load(W_+'/mesh0.npz')['v']; j=np.load(W_+'/j.npy'); v=v-[0,0,0]; from scipy.spatial.transform import Rotation as Ro
DIR=os.path.expanduser('~/.cache/rr-base-model/mocap/cmu/data/')   # recorded moves, only for the first two rounds
def rz(a): c,s=np.cos(a),np.sin(a); return np.array([[c,-s,0],[s,c,0],[0,0,1.]])
def clip(name,lo=1,hi=None,step=4,clav=.8,grip=80,ground=True):
    p=glob.glob(DIR+f'*/{name}.bvh')[0]; names,par,off,A,idx=read(p,step=step,lo=lo,hi=hi); O,root,k=onto(names,par,off,A,j,grip=grip,clav=clav)
    G0,P0=fk(names,par,off,A[:1]); N={n:i for i,n in enumerate(names)}
    for s,Wn in (('L','Left'),('R','Right')):   # his feet turn out at rest, the recorded skeleton's point straight ahead
        a=P0[0,N[Wn+'ToeBase']]-P0[0,N[Wn+'Foot']]; b=j[B['toe.'+s]]-j[B['foot.'+s]]; t=np.arctan2(a[1],a[0])-np.arctan2(b[1],b[0]); R=rz(t); 
        for x in ('foot.','toe.'): O[:,B[x+s]]=O[:,B[x+s]]@R
    if ground: O,root,P,c,z=grounded(v,j,O,root,120/step)
    return O,root
def qmean(A,Bm,w): return A@slerp(np.swapaxes(A,1,2)@Bm,w)
def turnall(O,root,R): return R@O,root@R.T
def loop(O,root,fps,lo=.55,hi=.9,blend=.3,a0=None):
    """cut one clean cycle out of a run or walk, facing -y, standing on the spot; returns speed too"""
    P=place(O,root,j); X=(P-P[:,:1])[:,[B[b] for b in 'hand.L hand.R foot.L foot.R shin.L shin.R toe.L toe.R head fore.L fore.R'.split()]]; T=len(O); best=(9,)
    V=np.gradient(X,axis=0)*fps*.06; Fz=np.concatenate([X,V],1).reshape(T,-1)
    for n in range(int(lo*fps),int(hi*fps)+1):
        nb=int(n*blend); 
        for a in range(nb+2,T-n-2):
            if a0 is not None and a!=a0: continue
            e=np.sqrt(((Fz[a-nb:a+1:2]-Fz[a-nb+n:a+n+1:2])**2).mean()); 
            if e<best[0]: best=(e,a,n)
    e,a,n=best; nb=int(n*blend); d=root[a+n]-root[a]; ang=np.arctan2(d[1],d[0]); R=rz(-np.pi/2-ang); O,root=turnall(O,root,R); d=root[a+n]-root[a]
    I=np.arange(a,a+n); t=np.arange(n); w=np.clip((t-(n-nb))/nb,0,1); w=w*w*(3-2*w); o=np.stack([qmean(O[I,b],O[I-n,b],w) for b in range(NB)],1)
    lin=(root-root[a])-np.outer((np.arange(len(root))-a)/n,[d[0],d[1],0]); r=lin[I]*(1-w[:,None])+lin[I-n]*w[:,None]; r[:,2]+=root[a,2]; r[:,:2]-=r[:,:2].mean(0); return o,r,dict(err=round(float(e),3),start=a,n=n,speed=round(float(np.hypot(*d[:2])/n*fps),2))
def resample(O,root,n):   # a loop to n frames
    T=len(O); x=np.arange(n)*T/n; i=np.floor(x).astype(int); f=x-i; k=(i+1)%T; return np.stack([qmean(O[i%T,b],O[k,b],f) for b in range(NB)],1),root[i%T]*(1-f[:,None])+root[k]*f[:,None]
