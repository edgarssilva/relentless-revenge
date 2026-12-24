"""the torn hood, on the man: mesh and weights. the cape is made in the engine, on its own"""
import bpy, numpy as np, os
E=lambda k,d: float(os.environ.get(k,d)); st=lambda x,a,b: (lambda t:t*t*(3-2*t))(np.clip((x-a)/(b-a),0,1))
def obj(rig,n,v,f,mi,mats,W):   # W: {bone: weights}
    m=bpy.data.meshes.new(n); m.from_pydata(v.tolist(),[],[tuple(int(x) for x in q if x>=0) for q in f]); [m.materials.append(x) for x in mats]; m.polygons.foreach_set('material_index',np.asarray(mi,np.int32)); m.polygons.foreach_set('use_smooth',np.ones(len(f),bool)); o=bpy.data.objects.new(n,m); bpy.context.scene.collection.objects.link(o)
    top=np.sort(np.stack(list(W.values())),0)[-4] if len(W)>4 else np.zeros(len(v))   # at most four bones a point, as the game wants
    for b,w in W.items():
        w=np.where(w>=np.maximum(top,1e-3),w,0); g=None
        for i in np.flatnonzero(w): g=g or o.vertex_groups.new(name=b); g.add([int(i)],float(w[i]),'REPLACE')
    a=o.modifiers.new('a','ARMATURE'); a.object=rig; o.parent=rig; return o
def double(v,f,nrm,t):   # outside, inside and the rim between them
    n=len(v); F=[[*q] for q in f]; e={}
    for q in F:
        q=[x for x in q if x>=0]
        for a,b in zip(q,q[1:]+q[:1]): e[(a,b)]=1
    rim=[(b,a,a+n,b+n) for a,b in e if (b,a) not in e]; I=[[x+n for x in q if x>=0][::-1] for q in F]; P=[[x for x in q if x>=0] for q in F]
    return np.r_[v,v-nrm*t],P+I+[list(r) for r in rim],np.r_[np.zeros(len(P)),np.ones(len(I)),np.zeros(len(rim))]
def normals(v,f):
    n=np.zeros_like(v)
    for q in f:
        q=[x for x in q if x>=0]; c=np.cross(v[q[1]]-v[q[0]],v[q[-1]]-v[q[0]])
        for x in q: n[x]+=c
    return n/(np.linalg.norm(n,axis=1)[:,None]+1e-12)
def hood(rig,MT,names):
    h=np.load('hood.npz'); d=np.load('parts.npz'); v,f=h['v'],h['f']; nr=normals(v,f)
    if (nr*(v-[0,-.02,1.45])).sum(1).mean()<0: f=np.array([[*[x for x in q if x>=0][::-1]]+[-1]*int((q<0).sum()) for q in f]); nr=-nr
    k=np.unique(np.r_[d['sf'][d['sf']>=0],d['f'][d['f']>=0]]); b=np.where(np.isin(k,d['sf'])[:,None],d['sv'][k],d['v'][k]); w=d['w'][k]; D=np.sqrt(((v[:,None]-b[None])**2).sum(-1)); ix=np.argsort(D,1)[:,:12]; D=np.take_along_axis(D,ix,1); q=1/(D+.02)**2; q/=q.sum(1)[:,None]; w=(w[ix]*q[...,None]).sum(1); I=names.index
    for s in 'LR':   # the cloth lies on the shoulder, it does not follow the whole arm
        for a in [n for n in names if n.endswith('.'+s) and (n.startswith('upper') or n.startswith('fore'))]: t=w[:,I(a)]; k_=np.minimum(t,.30); w[:,I('shoulder.'+s)]+=t-k_; w[:,I(a)]=k_
    hd=st(v[:,2],E('HW0',1.40),E('HW1',1.50))[:,None]; w=w*(1-hd); w[:,I('head')]+=hd[:,0]; w/=w.sum(1)[:,None]
    V,F,mi=double(v,f,nr,E('HT',.0025)); W={n:np.tile(w[:,i],2) for i,n in enumerate(names) if w[:,i].max()>.01}; return obj(rig,'Hood',V,F,mi,[MT['Hood'],MT['Hood inside']],W)
def make(rig,MT,names): hood(rig,MT,names); print('hood on, bones',len(rig.data.bones))
