"""blender --background rig0.blend --python cloth.py : loose trousers (cloth simulated on bent legs, then straightened) and boots. writes cloth.npz"""
import bpy, numpy as np, json, math, time
from mathutils.kdtree import KDTree
T0=time.time(); C=bpy.context; S=C.scene; d=np.load('mesh0.npz'); V,F=d['v'],d['f']; j=np.load('j.npy'); BONES=json.load(open('bones.json')); names=[b for b,_ in BONES]; par=[p for _,p in BONES]; B={b:i for i,b in enumerate(names)}; W=np.load('wt_raw.npy').astype(float); W/=W.sum(1,keepdims=True)
st=lambda x,a,b: np.clip((x-a)/(b-a),0,1)**2*(3-2*np.clip((x-a)/(b-a),0,1)); faces=[tuple(int(x) for x in q if x>=0) for q in F]
def mesh(n,v,f): m=bpy.data.meshes.new(n); m.from_pydata(np.asarray(v).tolist(),[],[tuple(int(x) for x in q) for q in f]); m.update(); o=bpy.data.objects.new(n,m); C.collection.objects.link(o); return o
def data(o): 
    m=o.evaluated_get(C.evaluated_depsgraph_get()).to_mesh(); v=np.zeros(len(m.vertices)*3); m.vertices.foreach_get('co',v); return v.reshape(-1,3),[tuple(p.vertices) for p in m.polygons]
def normals(v,f):
    N=np.zeros_like(v); t=np.array([(q[0],q[k],q[k+1]) for q in f for k in range(1,len(q)-1)]); n=np.cross(v[t[:,1]]-v[t[:,0]],v[t[:,2]]-v[t[:,0]]); [np.add.at(N,t[:,k],n) for k in range(3)]; return N/np.maximum(np.linalg.norm(N,axis=1,keepdims=True),1e-12)
class Lap:
    def __init__(s,n,f): 
        e=np.unique(np.sort(np.array([(q[k],q[(k+1)%len(q)]) for q in f for k in range(len(q))]),axis=1),axis=0); s.e=np.r_[e,e[:,::-1]]; s.d=np.maximum(np.bincount(s.e[:,0],minlength=n),1); s.n=n
    def __call__(s,x): o=np.zeros((s.n,)+x.shape[1:]); np.add.at(o,s.e[:,0],x[s.e[:,1]]); return o/s.d.reshape(-1,*[1]*(x.ndim-1))
import bmesh, os
def cut(v,f,z0,z1):   # straight cuts at the hem and the waist
    o=mesh('cut',v,f); bm=bmesh.new(); bm.from_mesh(o.data)
    for z_,n_ in ((z0,-1),(z1,1)):
        if z_ is None: continue
        g=list(bm.verts)+list(bm.edges)+list(bm.faces); bmesh.ops.bisect_plane(bm,geom=g,dist=1e-5,plane_co=(0,0,z_),plane_no=(0,0,n_),clear_outer=True)
    bmesh.ops.remove_doubles(bm,verts=bm.verts,dist=.0025); bm.verts.ensure_lookup_table(); bm.verts.index_update(); v=np.array([p.co for p in bm.verts]); f=[tuple(x.index for x in q.verts) for q in bm.faces]; bm.free(); bpy.data.objects.remove(o); return v,f
E_=lambda k,d: type(d)(os.environ.get(k,d))
def fat(off,vox,keep,it,z0=None,z1=None):
    o=mesh('fat',V+normals(V,faces)*off[:,None],faces); m=o.modifiers.new('r','REMESH'); m.mode='VOXEL'; m.voxel_size=vox; v,f=data(o); bpy.data.objects.remove(o); L=Lap(len(v),f); 
    for _ in range(it): v=v+.6*(L(v)-v); v=v+-.62*(L(v)-v)*(_%2)
    c=np.array([v[list(q)].mean(0) for q in f]); f=[q for q,k in zip(f,keep(c)) if k]; v,f=tidy(v,f); return cut(v,f,z0,z1)
def tidy(v,f):   # biggest pieces only, no loose points
    u=np.arange(len(v)); 
    for _ in range(400):
        w=u.copy()
        for q in f: 
            m=min(u[k] for k in q); 
            for k in q: w[k]=min(w[k],m)
        if (w==u).all(): break
        u=w
    ids,cnt=np.unique([u[q[0]] for q in f],return_counts=True); ok=set(ids[cnt>.2*cnt.max()]); f=[q for q in f if u[q[0]] in ok]; k=np.unique([x for q in f for x in q]); mp=-np.ones(len(v),int); mp[k]=np.arange(len(k)); return v[k],[tuple(mp[list(q)]) for q in f]
def near(P,Wb,Vb,k=4):
    t=KDTree(len(Vb)); [t.insert(p,i) for i,p in enumerate(Vb)]; t.balance(); o=np.zeros((len(P),Wb.shape[1]))
    for i,p in enumerate(P): 
        for _,q,r in t.find_n(p,k): o[i]+=Wb[q]/(r+.004)
    return o/o.sum(1,keepdims=True)
z,x=V[:,2],np.abs(V[:,0]); arm=W[:,[i for i,n in enumerate(names) if n.split('.')[0] in('shoulder','upper','upper2','fore','fore2','hand') or n.startswith('finger')]].sum(1)>.3
WAIST,HEM=.912,.222
# trousers: how far the cloth stands off the skin, by height
hs=[.10,.20,.27,.36,.43,.55,.70,.80,.88,.95,1.02]; of=[.040,.046,.050,.050,.048,.046,.042,.032,.020,.008,.004]; off=np.interp(z,hs,of); off[arm]=0; off*=1-.45*st(-V[:,1],.05,.12)*(z>.80)
VN=normals(V,faces); inn=st(-VN[:,0]*np.sign(V[:,0]),.05,.6)*(1-st(x,.10,.17))*st(z,.36,.52); off*=1-.80*inn   # the inner thighs stay close, so there is air between his legs
tv,tf=fat(off,E_('VOX',.017),lambda c:(c[:,2]<WAIST+.03)&(c[:,2]>HEM-.03)&(np.abs(c[:,0])<.31),6,HEM,WAIST); L=Lap(len(tv),tf)
cw=st(.085-np.abs(tv[:,0]),0,.07)*st(tv[:,2],.62,.70)*st(-tv[:,2],-.86,-.78); tv[:,2]-=.0*cw   # the crotch hangs lower
for _ in range(10): tv=tv+.0*(L(tv)-tv)*(cw>.02)[:,None]
tw=near(tv,W,V[~arm]) if False else near(tv,W[~arm],V[~arm]); hem=st(-tv[:,2],-.300,-.262)
for _ in range(14): tw=.5*tw+.5*L(tw)
side=np.where(tv[:,0]>0,1,0)
for s,g in (('L',1),('R',0)): k=side==g; o=np.zeros(len(names)); o[B['shin.'+s]]=1; tw[k]=tw[k]*(1-hem[k])[:,None]+o*hem[k][:,None]
tw/=tw.sum(1,keepdims=True)
# boots
o2=np.interp(z,[0,.04,.08,.12,.2,.3,.4],[.013,.014,.016,.021,.019,.014,.012]); bv,bf=fat(o2,.0075,lambda c:(c[:,2]<.33)&(np.abs(c[:,0])<.4),14,None,.31); LB=Lap(len(bv),bf)
for _ in range(12): 
    k=(bv[:,1]<-.03)&(bv[:,2]<.09); bv=bv+.5*(LB(bv)-bv)*k[:,None]
k=bv[:,2]<.016; c_=np.where(bv[:,0]>0,1,-1); bv[:,2]=np.maximum(bv[:,2],0.); bv[k]+=(normals(bv,bf)[k]*[1,1,0])*.006   # the sole sticks out a little
bw=near(bv,W[z<.45],V[z<.45]); 
for _ in range(6): bw=.5*bw+.5*LB(bw)
print('trousers',len(tv),'boots',len(bv),'%.0fs'%(time.time()-T0))
# bent legs to drape on
def pose(flex,out,knee):
    G=np.repeat(np.eye(3)[None],len(names),0); rx=lambda a:(lambda c,s:np.array([[1,0,0],[0,c,-s],[0,s,c]]))(math.cos(math.radians(a)),math.sin(math.radians(a))); ry=lambda a:(lambda c,s:np.array([[c,0,s],[0,1,0],[-s,0,c]]))(math.cos(math.radians(a)),math.sin(math.radians(a))); rz=lambda a:(lambda c,s:np.array([[c,-s,0],[s,c,0],[0,0,1]]))(math.cos(math.radians(a)),math.sin(math.radians(a)))
    for s,g in (('L',1),('R',-1)):
        A=rz(g*out*.9)@ry(-g*out*.35)@rx(-flex); K=rz(g*out*.9)@ry(-g*out*.25)@rx(knee-flex); half=rz(g*out*.9)@ry(-g*out*.3)@rx(knee*.5-flex)
        for n in('thigh','thigh2'): G[B[n+'.'+s]]=A
        G[B['knee.'+s]]=half; G[B['shin.'+s]]=K; G[B['foot.'+s]]=G[B['toe.'+s]]=rz(g*out*.9)
    P=j.copy()
    for i,p in enumerate(par):
        if p>=0: P[i]=P[p]+G[p]@(j[i]-j[p])
    return G,P-0*j[0]
G,P=pose(48,22,66)
def mats(w): return np.einsum('vb,bij->vij',w,G),np.einsum('vb,bi->vi',w,P-np.einsum('bij,bj->bi',G,j))
def pack(f): return np.array([list(q)+[-1]*(4-len(q)) for p in f for q in ([p] if len(p)<=4 else [(p[0],p[k],p[k+1]) for k in range(1,len(p)-1)])])
bend=lambda v,w:(lambda M,t:np.einsum('vij,vj->vi',M,v)+t)(*mats(w))
def straight(v,w): M,t=mats(w); return np.linalg.solve(M,(v-t)[:,:,None])[:,:,0]
leg=[q for q in faces if V[list(q)][:,2].mean()<1.05 and not arm[list(q)].any()]; col=mesh('Body bent',bend(V,W),leg); col.modifiers.new('c','COLLISION'); col.collision.thickness_outer=.006; col.collision.cloth_friction=8
bt=mesh('Boot bent',bend(bv,bw),bf); bt.modifiers.new('c','COLLISION'); bt.collision.thickness_outer=.003
cl=mesh('Cloth',bend(tv,tw),tf); pin=cl.vertex_groups.new(name='pin'); pw=np.maximum(st(tv[:,2],WAIST-.045,WAIST-.02),(tv[:,2]<.262)*1.); [pin.add([int(i)],float(pw[i]),'REPLACE') for i in np.flatnonzero(pw>0)]
m=cl.modifiers.new('cloth','CLOTH'); s=m.settings; s.quality=7; s.mass=.25; s.tension_stiffness=s.compression_stiffness=12; s.shear_stiffness=4; s.bending_stiffness=E_('BEND',4.); s.air_damping=2.5; s.vertex_group_mass='pin'; s.shrink_min=s.shrink_max=-E_('EXTRA',.045); s.effector_weights.gravity=.35; m.collision_settings.collision_quality=3; m.collision_settings.distance_min=.004; m.collision_settings.use_self_collision=True; m.collision_settings.self_distance_min=.004; m.point_cache.frame_end=70
S.frame_start,S.frame_end=1,70
for k in range(1,71): S.frame_set(k)
sv,_=data(cl); print('moved cm mean %.1f max %.1f'%((np.linalg.norm(sv-bend(tv,tw),axis=1)*100).mean(),(np.linalg.norm(sv-bend(tv,tw),axis=1)*100).max()),'%.0fs'%(time.time()-T0))
for _ in range(E_('SOFT',3)): sv=sv+.5*(L(sv)-sv)*(1-pw)[:,None]
np.savez(E_('OUT','cloth.npz'),tv=straight(sv,tw),tv0=tv,tf=pack(tf),tw=tw,bv=bv,bf=pack(bf),bw=bw,sv=sv)
