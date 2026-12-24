"""skin and shirt from the sculpt (the hidden legs and feet are taken away), plus the cloth from cloth.py -> parts.npz"""
import numpy as np, json, scipy.sparse as sp
from prop import move
o=np.load('../work/man.npz'); v0,f,mat=o['v'],o['f'],o['mat'].copy(); names=[b for b,_ in json.load(open('bones.json'))]; W0=np.load('../work/wt_raw.npy'); W0=W0/W0.sum(1,keepdims=True); hd=W0[:,names.index('head')]+.5*W0[:,names.index('neck2')]*(v0[:,2]>1.45); ha=W0[:,[i for i,n in enumerate(names) if n.startswith(('hand','finger'))]].sum(1); v=move(v0,hd,ha); n=len(v)
e=np.concatenate([np.stack([f[:,k],f[:,(k+1)%4]],1) for k in range(4)]+[f[:,[2,0]]]); e=e[(e>=0).all(1)&(e[:,0]!=e[:,1])]; A=sp.coo_matrix((np.ones(len(e)*2),(np.r_[e[:,0],e[:,1]],np.r_[e[:,1],e[:,0]])),(n,n)).tocsr(); A.data[:]=1; L=sp.diags(1/np.maximum(np.asarray(A.sum(1)).ravel(),1))@A
st=lambda x,a,b: np.clip((x-a)/(b-a),0,1)**2*(3-2*np.clip((x-a)/(b-a),0,1)); c=v[np.where(f<0,f[:,:1],f)].mean(1)
keep=~np.isin(mat,[2,3]); sh=np.bincount(f[mat==1].ravel()[f[mat==1].ravel()>=0],minlength=n)>0; edge=np.bincount(f[(mat==0)].ravel()[f[(mat==0)].ravel()>=0],minlength=n)>0
q=f[f[:,3]>=0]; tr=np.concatenate([f[:,[0,1,2]],q[:,[0,2,3]]]); fn=np.cross(v[tr[:,1]]-v[tr[:,0]],v[tr[:,2]]-v[tr[:,0]]); N=np.zeros_like(v); [np.add.at(N,tr[:,k],fn) for k in range(3)]; N/=np.maximum(np.linalg.norm(N,axis=1,keepdims=True),1e-9)
w=sh*1.; u=v.copy()
for _ in range(26): u+=(L@u-u)*(.55*w*st(v[:,2],.90,.97)*(~edge))[:,None]     # the cloth skips the small dips between muscles
out=((u-v)*N).sum(1); u+=N*np.maximum(.006-out,0)[:,None]*sh[:,None]; sl=sh*st(np.abs(v[:,0]),.19,.27); u+=N*(sh*.003+.009*sl)[:,None]     # never inside the skin, sleeves loose
for _ in range(3): u+=(L@u-u)*(.4*w*(~edge))[:,None]
mat[(mat==2)&(c[:,2]>.80)]=1; near=np.zeros(n,bool); near[f[mat==0].ravel()[f[mat==0].ravel()>=0]]=True   # under the shirt only a narrow ring of skin at neck and sleeves stays
for _ in range(2): fq=(near[np.where(f<0,f[:,:1],f)]).any(1)&(mat==1); near[f[fq].ravel()[f[fq].ravel()>=0]]=True
ring=(mat==1)&near[np.where(f<0,f[:,:1],f)].all(1); skin=np.isin(mat,[0,4])|ring; S_=mat==1
import sys; C_=sys.argv[1] if len(sys.argv)>1 else ''; cl=np.load(f'cloth{C_}.npz'); np.savez(f'parts{C_}.npz',v=v,f=f[skin],mat=np.where(mat[skin]==1,0,mat[skin]),sv=u,sf=f[S_],w=np.load('wt_raw.npy'),**{k:cl[k] for k in('tv','tf','tw','bv','bf','bw')}); print('faces',skin.sum(),S_.sum())
