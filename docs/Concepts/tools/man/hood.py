"""the hood with its wrapped collar, as one layer of cloth in the rest pose -> hood0.npz (v,f). hood_sim.py lets it fall into folds"""
import numpy as np, json, os
from scipy.spatial import cKDTree
from scipy import ndimage as nd
from skimage.measure import marching_cubes
E=lambda k,d: float(os.environ.get(k,d))
d=np.load('parts.npz'); sv=d['sv'][np.unique(d['sf'][d['sf']>=0])]; bv=d['v'][np.unique(d['f'][d['f']>=0])]; body=np.r_[sv,bv]; body=body[(body[:,2]>1.05)&(np.abs(body[:,0])<.42)]
R=.007; lo,hi=np.array([-.36,-.32,1.08]),np.array([.36,.34,1.86]); ax=[np.arange(a,b,R) for a,b in zip(lo,hi)]; X,Y,Z=np.meshgrid(*ax,indexing='ij'); Q=np.stack([X,Y,Z],-1)
ell=lambda c,r: (lambda k:(k-1)*min(r))(np.linalg.norm((Q-np.array(c))/np.array(r),axis=-1))
def cone(a,b,ra,rb): a,b=np.array(a),np.array(b); t=np.clip(((Q-a)@(b-a))/((b-a)@(b-a)),0,1); return np.linalg.norm(Q-a-t[...,None]*(b-a),axis=-1)-(ra+(rb-ra)*t)
def smin(a,b,k): h=np.clip(.5+.5*(b-a)/k,0,1); return b+(a-b)*h-k*h*(1-h)
D=np.full(X.shape,9.); k=(Z>1.10)&(Z<1.50); D[k]=cKDTree(body).query(Q[k])[0]; out,_=nd.label(D>.010); ext=out==out[0,0,-1]; sd=np.where(ext,D,-.01)   # outside of the body
# the hood itself: a folded sheet, two sides that meet in a crease over the head and down the back, with a flat corner behind
PL=np.array([(-.186,1.40),(-.198,1.50),(-.224,1.630),(-.07,E('RZ',1.683)),(E('PY',.138),E('PZ',1.668)),(.126,1.58),(.106,1.49),(.104,1.40)]); yy,zz=ax[1],ax[2]; YZ=np.stack(np.meshgrid(yy,zz,indexing='ij'),-1)
def seg(i,j): a,b=PL[i],PL[j]; e=b-a; t=np.clip(((YZ-a)@e)/(e@e),0,1); w=YZ-a-t[...,None]*e; sg=np.sign(e[1]*w[...,0]-e[0]*w[...,1]); return np.linalg.norm(w,axis=-1),sg
from skimage.measure import points_in_poly
ins=points_in_poly(YZ.reshape(-1,2),PL).reshape(YZ.shape[:2]); roof=np.min([seg(i,i+1)[0] for i in(2,3,4,5,6)],0); front=np.min([seg(i,i+1)[0] for i in(0,1)],0); s1=np.where(ins,roof,-roof); s2=np.where(ins,front,-front)
zc=np.clip((YZ[...,1]-1.44)/.10,0,1); WM=.112+.020*zc*(1-zc)*4*.25+.012*np.clip((YZ[...,0]+.10)/.12,0,1); W=np.minimum(WM*np.tanh(E('SL',2.0)*s1/WM),E('LIP',.100)+1.2*s2); F=(np.abs(X)-W[None])/1.7; F=np.maximum(F,1.40-Z)
F=smin(F,cone((0,-.015,1.47),(0,.005,1.375),.112,.150),.035); sd=nd.gaussian_filter(sd,3.2)
hh=Z-E('DROOP',.45)*Y+.05*X; ring=np.abs(np.sin(np.pi*(hh-.01)/E('PER',.125))); mk=np.clip((Z-1.20)/.07,0,1)*np.clip((1.47-Z)/.05,0,1)*np.clip((.27-np.abs(X))/.10,0,1)
th=np.arctan2(Z-1.41,Y+.19); rr=np.hypot(Z-1.41,Y+.19); fan=np.abs(np.sin(np.pi*(th-.12)/E('FP',.57)))*np.clip((th-.12)/.1,0,1)*np.clip((1.25-th)/.25,0,1)*np.clip((rr-.05)/.05,0,1)*np.clip((.36-rr)/.16,0,1)*np.clip(np.abs(X)/.05,0,1); F=F-E('FAN',.013)*fan
F=smin(F,sd-E('MOFF',.026),.05)-E('RING',.022)*ring*mk; F=nd.gaussian_filter(F,.9)
v,f,n,_=marching_cubes(F,0,spacing=(R,)*3); v=v+lo; f=f[:,::-1]
def cut(v,f,g):   # keep the side where g>0, with a clean edge
    s=g[f]>0; n=s.sum(1); V=[v]; F_=[f[n==3]]; new={}; add=[]; G=[g]; base=len(v)
    def mid(i,j):
        k=(min(i,j),max(i,j))
        if k not in new: t=g[i]/(g[i]-g[j]); new[k]=base+len(add); add.append(v[i]+(v[j]-v[i])*t)
        return new[k]
    T=[]
    for q,sg in zip(f[(n==1)|(n==2)],s[(n==1)|(n==2)]):
        k=int(np.flatnonzero(sg if sg.sum()==1 else ~sg)[0]); a,b,c=q[k],q[(k+1)%3],q[(k+2)%3]
        if sg.sum()==1: T.append((a,mid(a,b),mid(a,c)))
        else: p,r=mid(b,a),mid(c,a); T+=[(p,b,c),(p,c,r)]
    return np.r_[v,np.array(add).reshape(-1,3)],np.r_[f[n==3],np.array(T,int).reshape(-1,3)]
tri=lambda q: 2*np.abs(q/(2*np.pi)%1-.5)-.5
RG=np.random.default_rng(int(E('TEAR',3))); NS=15; AS=(np.arange(NS)+RG.uniform(-.32,.32,NS))*2*np.pi/NS-np.pi; DS=RG.uniform(.025,.085,NS)*E('JAG',1.); WS=RG.uniform(.09,.17,NS)
def jag(c): a=np.arctan2(c[:,0],-c[:,1]); d=np.abs((a[:,None]-AS+np.pi)%(2*np.pi)-np.pi); return (DS*np.clip(1-d/WS,0,1)).max(1)-.022+.012*tri(9*a+1)   # slits of different depth, thin strips between them
# the opening in front: everything before the brim line goes, down to the chin
# the opening, seen from the side: the edge runs from over the forehead back and down to the jaw, the collar then wraps up to the chin
yl=E('OY',-.150)+(1.668-v[:,2])*E('OS',.52)+.006*tri(55*v[:,2])+.03*np.clip(v[:,0]/.1,-1,1)*E('ASY',.25); zc_=E('ZC',1.428)+(v[:,1]+.19)*.32+.008*tri(38*v[:,0]+1)-E('V',.040)*np.exp(-((v[:,0]+.012)/.05)**2)*(v[:,1]<-.05); v,f=cut(v,f,np.maximum(v[:,1]-yl,zc_-v[:,2]))
c=v; hem=np.where(c[:,1]<.0,1.245-.085*np.exp(-((c[:,0]+.03)/.12)**2),1.225-.03*np.exp(-(c[:,0]/.14)**2))-.10*c[:,0]*np.clip((.05-c[:,1])/.05,0,1)+jag(c); v,f=cut(v,f,np.minimum(c[:,2]-hem,.248+.5*jag(c)-np.abs(c[:,0])))
u=np.arange(len(v)); from scipy.sparse import coo_matrix; from scipy.sparse.csgraph import connected_components
g=coo_matrix((np.ones(len(f)*3),(np.r_[f[:,0],f[:,1],f[:,2]],np.r_[f[:,1],f[:,2],f[:,0]])),(len(v),)*2); _,L=connected_components(g,False); cnt=np.bincount(L[f[:,0]]); f=f[L[f[:,0]]==cnt.argmax()]
k=np.unique(f); mp=-np.ones(len(v),int); mp[k]=np.arange(len(k)); v,f=v[k],mp[f]
A=coo_matrix((np.ones(len(f)*6),(np.r_[f[:,0],f[:,1],f[:,2],f[:,1],f[:,2],f[:,0]],np.r_[f[:,1],f[:,2],f[:,0],f[:,0],f[:,1],f[:,2]])),(len(v),)*2).tocsr(); dg=np.asarray(A.sum(1)).ravel(); cnt=(A==1); A.data[:]=1; edge=np.asarray(cnt.sum(1)).ravel()>0
for i in range(6):
    for q in(.5,-.52): w=(A@v)/np.asarray(A.sum(1)); w[edge]=v[edge]; v=v+q*(w-v)
np.savez('hood0.npz',v=v,f=f); print('hood',len(v),'points',len(f),'faces',v.min(0).round(2),v.max(0).round(2))
