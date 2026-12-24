"""plain clothes made out of the body itself (shirt, trousers, boots, short hair), so he reads as a person; writes man.npz"""
import numpy as np, scipy.sparse as sp
d=np.load('mesh0.npz'); v,f=d['v'].copy(),d['f']; a=np.load('faceset.npy'); n=len(v); q=f[f[:,3]>=0]; tr=np.concatenate([f[:,[0,1,2]],q[:,[0,2,3]]])
fn=np.cross(v[tr[:,1]]-v[tr[:,0]],v[tr[:,2]]-v[tr[:,0]]); N=np.zeros_like(v); [np.add.at(N,tr[:,k],fn) for k in range(3)]; N/=np.linalg.norm(N,axis=1,keepdims=True)
e=np.concatenate([np.stack([f[:,k],f[:,(k+1)%4]],1) for k in range(4)]+[f[:,[2,0]]]); e=e[(e>=0).all(1)&(e[:,0]!=e[:,1])]; A=sp.coo_matrix((np.ones(len(e)*2),(np.r_[e[:,0],e[:,1]],np.r_[e[:,1],e[:,0]])),(n,n)).tocsr(); A.data[:]=1; L=sp.diags(1/np.maximum(np.asarray(A.sum(1)).ravel(),1))@A
def smooth(v,w,it,k=.6):
    v=v.copy()
    for _ in range(it): v+=(L@v-v)*(k*w)[:,None]
    return v
from muscle import grow; import sys
MUS=float(sys.argv[1]) if len(sys.argv)>1 else 1.; v0=v.copy(); g_=grow(v,N,MUS)-v; v=v+smooth(g_,np.ones(n),3)
st=lambda x,a,b: np.clip((x-a)/(b-a),0,1)**2*(3-2*np.clip((x-a)/(b-a),0,1)); z=v[:,2]; x=np.abs(v[:,0])
vs=lambda S: np.isin(np.arange(n),np.unique(f[np.isin(a,S)]))
c=v[f[:,:3]].mean(1); cz,cx=c[:,2],np.abs(c[:,0]); SK=0; mat=np.zeros(len(f),int)   # 0 skin 1 shirt 2 trousers 3 boots 4 hair 5 belt
def side(s): return a
mir={}   # right side sets carry other numbers: sort by place instead
arm=(cx>.205)&(cz>.70); along=((c-np.array([0,.01,1.345]))*np.array([1,1,1]))
ua=np.array([.294,.004,1.091])-np.array([.165,.010,1.345]); t=((np.stack([cx,c[:,1],cz],1)-np.array([.165,.010,1.345]))@ua)/(ua@ua)
body=(a==1); trunk=(((c-np.array([0,.045,1.432]))@(np.array([0,-.34,1.])/np.linalg.norm([0,-.34,1.])))<0)&(cz>.99)&(cx<.24)&~((t>.52)&(cx>.2)); head=np.isin(a,[17,22,7,8,2,3,4,5]); mat[trunk&~np.isin(a,[22,7,8,2,3,4,5])]=1; upperarm=(t>0)&(t<.50)&(cx>.15)&(cz>1.05); mat[upperarm]=1; low=(cz<=1.00)&(cx<.36)&~((cx>.27)&(cz>.6)); mat[low]=2;  mat[low&(cz<.27)]=3
hair=(a==17)&((c[:,2]>1.612)|((c[:,1]>-.028)&(c[:,2]>1.50))|((c[:,1]>-.06)&(c[:,2]>1.575)))&~np.isin(a,[2,3,4,5]); mat[hair]=4
# clean hems: the corners on the border slide onto one straight cut
def snap(A_,Bs,val,grad,lim=.055):
    global v
    iA=np.unique(f[np.isin(mat,A_)]); iB=np.unique(f[np.isin(mat,Bs)]); s=np.intersect1d(iA,iB); s=s[s>=0]; d=val(v[s]); s,d=s[np.abs(d)<lim],d[np.abs(d)<lim]; g=grad(v[s]); w0=v.copy(); v[s]-=g*d[:,None]; m=np.zeros(n); m[s]=1; k=(L@m>0)&(m==0)&(np.arange(n)>=0); D=v-w0; v[k]+=.45*(L@D)[k]/np.maximum((L@m)[k],1e-6)[:,None]
def arm_t(p): q=np.stack([np.abs(p[:,0]),p[:,1],p[:,2]],1); return ((q-np.array([.165,.010,1.345]))@ua)/np.linalg.norm(ua)-.50*np.linalg.norm(ua)
def arm_g(p): g=np.repeat((ua/np.linalg.norm(ua))[None],len(p),0); g[:,0]*=np.sign(p[:,0]); return g
UPZ=lambda p: np.repeat(np.array([[0,0,1.]]),len(p),0)
snap([1],[0],arm_t,arm_g) if False else None
cl=np.array([0,-.34,1.]); cl/=np.linalg.norm(cl)   # neckline: lower in front
snapv=lambda z0: (lambda p: p[:,2]-z0)
isv=lambda m: np.bincount(f[mat==m].ravel()[f[mat==m].ravel()>=0],minlength=n)>0
tv,bv,sv,hv=[isv(m) for m in (2,3,1,4)]; bv|=False
m0=v.copy()
def pick(p): return np.abs(p[:,0])>.18
def both(A_,Bs,val,grad,sel):
    global v; keep=v.copy(); val2=lambda p: np.where(sel(p),val(p),9.); snap(A_,Bs,val2,grad)
both([1],[0],arm_t,arm_g,pick); both([1],[2],snapv(1.000),UPZ,lambda p:np.abs(p[:,0])<.3); both([2],[3],snapv(.270),UPZ,lambda p:p[:,2]<.4)
col=lambda p:(p-np.array([0,.045,1.432]))@cl; both([1],[0],col,lambda p:np.repeat(cl[None],len(p),0),lambda p:np.abs(p[:,0])<.12)
# hems and hairline as one flowing line: every border corner moves toward the middle of its two neighbours on the border
def flow(it,sel):
    global v; em={}
    for i,q in enumerate(f):
        q=[int(x_) for x_ in q if x_>=0]
        for k in range(len(q)): em.setdefault(tuple(sorted((q[k],q[(k+1)%len(q)]))),set()).add(int(mat[i]))
    E_=np.array([k for k,s in em.items() if len(s)>1]); B_=sp.coo_matrix((np.ones(len(E_)*2),(np.r_[E_[:,0],E_[:,1]],np.r_[E_[:,1],E_[:,0]])),(n,n)).tocsr(); dg=np.asarray(B_.sum(1)).ravel(); m=(dg==2)&sel(v); w0=v.copy(); R_=sp.diags(1/np.maximum(dg,1))@B_
    for _ in range(it): v=np.where(m[:,None],.5*v+.5*(R_@v),v)
    D=v-w0; mm=m.astype(float)
    for _ in range(3): D=np.where(m[:,None],D,.8*(L@D)); 
    v=w0+D
flow(24,lambda p:(p[:,2]>1.36)|((np.abs(p[:,0])>.18)&(p[:,2]>1.1)))
# trousers: calm surface, loose below the knee, gathered into the boots
w=(tv|bv)&(z>.2); w=w*st(-z,-1.0,-.93); u=smooth(v,w*1.,18); u=smooth(u,((z>.70)&(z<.93)&(x<.10))*1.,60)
off=.010*st(-z,-.98,-.90)+.012*st(-z,-.80,-.55)+.016*st(-z,-.50,-.33); off*=np.where(z<.27,0,1)*st(z,.268,.31)+0; off[~(tv|bv)]=0; inner=st(.055-x,0,.04)*(z<.80); off*=1-.75*inner
u=u+N*off[:,None]
# boots: toes melted together, a bit of thickness
tw=st(-z,-.10,-.06)*st(-v[:,1],.03,.075)*bv; u=smooth(u,tw,90,.8); u=u+N*((.007*bv*st(-z,-.28,-.24)+.010*tw)[:,None])*np.array([1,1,.8]); u[bv,2]=np.maximum(u[bv,2],-.004)
u=smooth(u,bv*st(z,.06,.12)*1.,6)
# shirt and hair: a little thickness
u=u+N*(sv*.004*st(z,.99,1.03))[:,None]; hw=hv*1.; u=smooth(u,(hw>0)*st(z,1.5,1.56)*.6,4); u=u+N*(hv*.006*st(z,1.52,1.62))[:,None]

def teeth(A_,Bs,val,sel):
    iA=np.unique(f[np.isin(mat,A_)]); iB=np.unique(f[np.isin(mat,Bs)]); s=np.intersect1d(iA,iB); s=s[s>=0]; s=s[sel(v[s])]; d=val(v[s]); return len(s),round(float(np.abs(d).max()*1000),1)
print('hem leftovers mm: waist',teeth([1],[2],snapv(1.000),lambda p:np.abs(p[:,0])<.3),'sleeve',teeth([1],[0],arm_t,pick),'boot',teeth([2],[3],snapv(.270),lambda p:p[:,2]<.4),'neck',teeth([1],[0],col,lambda p:np.abs(p[:,0])<.12))
np.savez('man.npz',v=u,f=f,mat=mat); print({m:int((mat==m).sum()) for m in range(6)}, u.min(0),u.max(0))
