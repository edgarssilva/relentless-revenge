"""his proportions for the game: shorter legs, a bit more head and hands. moves mesh points and joints the same way"""
import numpy as np
LEG=.93; HEAD=1.15; HAND=1.18; A0,H0=.080,.868; DZ=(H0-A0)*(1-LEG); HO=np.array([0,-.008,1.470]); WR={1:np.array([.376,-.063,.882]),-1:np.array([-.376,-.063,.882])}
def legz(p): p=np.array(p,float); z=p[...,2]; p[...,2]=np.where(z<A0,z,np.where(z<H0,A0+(z-A0)*LEG,z-DZ)); return p
def move(p,head=0.,hand=0.):
    p=np.atleast_2d(np.array(p,float)); head=np.broadcast_to(head,len(p))[:,None]; hand=np.broadcast_to(hand,len(p))[:,None]; q=p+head*(HEAD-1)*(p-HO); w=np.where(p[:,:1]>0,WR[1],WR[-1]); q=q+hand*(HAND-1)*(p-w); arm=(np.abs(p[:,0])>.24)&(p[:,2]>.5)
    r=legz(q); r[arm,2]=q[arm,2]-DZ; return r
if __name__=='__main__':
    import json
    from muscle import grow
    d=np.load('../work/mesh0.npz'); v,f=d['v'],d['f']; q=f[f[:,3]>=0]; tr=np.concatenate([f[:,[0,1,2]],q[:,[0,2,3]]]); fn=np.cross(v[tr[:,1]]-v[tr[:,0]],v[tr[:,2]]-v[tr[:,0]]); N=np.zeros_like(v); [np.add.at(N,tr[:,k],fn) for k in range(3)]; N/=np.linalg.norm(N,axis=1,keepdims=True)
    v=grow(v,N,1.7); names=[b for b,_ in json.load(open('bones.json'))]; W=np.load('../work/wt_raw.npy'); W=W/np.maximum(W.sum(1,keepdims=True),1e-6); hd=W[:,names.index('head')]+.5*W[:,names.index('neck2')]*(v[:,2]>1.45); ha=W[:,[i for i,n in enumerate(names) if n.startswith(('hand','finger'))]].sum(1)
    u=move(v,hd,ha); np.savez('mesh0.npz',**{**{k:d[k] for k in d.files},'v':u}); print('height %.3f -> %.3f'%(v[:,2].max(),u[:,2].max()),'head width %.3f'%np.ptp(u[(u[:,2]>u[:,2].max()-.12)][:,0]))
    e=dict(np.load('../work/eyes.npz')); 
    for s in 'LR': e['v'+s]=move(e['v'+s],1.)
    np.savez('eyes.npz',**e)
