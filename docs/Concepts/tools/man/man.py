"""rig0.blend + parts.npz -> man.blend : skin and shirt, trousers, boots, eyes, light, camera"""
import bpy, bmesh, numpy as np, math, os, json
C=bpy.context; S=C.scene; old=bpy.data.objects['Body']; rig=bpy.data.objects['Player skeleton']; bpy.data.objects.remove(old); X_=os.environ.get('X',''); d=np.load(f'parts{X_}.npz'); names=[b for b,_ in json.load(open('bones.json'))]
CLOTH={'Hood':(.105,.107,.125),'Hood inside':(.012,.012,.016),'Revenge hood':(.065,.033,.16),'Revenge hood inside':(.012,.008,.03)}; COL=dict(CLOTH,Skin=(.55,.40,.32),Shirt=(.030,.030,.035),Trousers=(.40,.40,.415),**{'Trousers shade':(.17,.17,.185),'Trousers fold':(.055,.055,.065)},Boots=(.022,.022,.025),Hair=(.015,.015,.018)); MT={}
for n,c in COL.items(): m=bpy.data.materials.new(n); m.use_nodes=True; b=m.node_tree.nodes['Principled BSDF']; b.inputs['Base Color'].default_value=(*c,1); b.inputs['Roughness'].default_value=.8; b.inputs['Specular IOR Level'].default_value=.2; m.diffuse_color=(*c,1); MT[n]=m
def part(n,v,f,w,mats,mi=None,edges=None):
    k=np.unique(f[f>=0]); mp=-np.ones(len(v),int); mp[k]=np.arange(len(k)); me=bpy.data.meshes.new(n); me.from_pydata(v[k].tolist(),[],[tuple(int(mp[x]) for x in q if x>=0) for q in f]); me.update(); o=bpy.data.objects.new(n,me); S.collection.objects.link(o)
    [me.materials.append(MT[x]) for x in mats]
    if mi is not None: me.polygons.foreach_set('material_index',mi.astype(np.int32))
    w=w[k]
    for i,b in enumerate(names):
        q=np.flatnonzero(w[:,i]>2e-3)
        if len(q): g=o.vertex_groups.new(name=b); [g.add([int(x)],float(w[x,i]),'REPLACE') for x in q]
    if edges:   # open edges get a fold inward, so the cloth has thickness
        bm=bmesh.new(); bm.from_mesh(me); L=[e for e in bm.edges if e.is_boundary]; loops=[]; todo=set(L)
        while todo:
            e=todo.pop(); lp={e}; st=[e]
            while st:
                for vv in st.pop().verts:
                    for x in vv.link_edges:
                        if x in todo: todo.discard(x); lp.add(x); st.append(x)
            loops.append(lp)
        for lp in loops:
            cen=sum((vv.co for e in lp for vv in e.verts),__import__('mathutils').Vector())/(2*len(lp))
            for sc_,dz in edges(cen):
                r=bmesh.ops.extrude_edge_only(bm,edges=list(lp)); nv=[g for g in r['geom'] if isinstance(g,bmesh.types.BMVert)]; lp=[g for g in r['geom'] if isinstance(g,bmesh.types.BMEdge)]
                for vv in nv: h=vv.co-cen; h.z=0; vv.co=vv.co-h*sc_; vv.co.z+=dz
        bmesh.ops.recalc_face_normals(bm,faces=bm.faces); bm.to_mesh(me); bm.free()
    me.polygons.foreach_set('use_smooth',np.ones(len(me.polygons),bool)); a=o.modifiers.new('a','ARMATURE'); a.object=rig; o.parent=rig; return o
f=d['f']; body=part('Body',d['v'],f,d['w'],['Skin','Hair'],(d['mat']==4)*1); me=body.data; em={}
for p in me.polygons:
    for k in p.edge_keys: em.setdefault(tuple(sorted(k)),set()).add(p.material_index)
cr=me.attributes.new('crease_edge','FLOAT','EDGE'); cr.data.foreach_set('value',np.array([1. if len(em.get(tuple(sorted(e.vertices)),()))>1 else 0. for e in me.edges],np.float32)); sub=body.modifiers.new('Smooth','SUBSURF'); sub.levels=1; sub.render_levels=1
sh=part('Shirt',d['sv'],d['sf'],d['w'],['Shirt'],edges=lambda c:[(.05,.0),(.06,.0)] if c.z>.95 else [(.01,-.01)]); q=sh.modifiers.new('Smooth','SUBSURF'); q.levels=1; q.render_levels=1
tv,tf=d['tv'],d['tf']; q3=np.array([[*q[:3]] for q in tf]); tc=np.array([tv[[x for x in q if x>=0]].mean(0) for q in tf]); tn=np.cross(tv[q3[:,1]]-tv[q3[:,0]],tv[q3[:,2]]-tv[q3[:,0]]); tn/=np.linalg.norm(tn,axis=1)[:,None]+1e-9
sco=tn[:,0]*np.sign(tc[:,0])*np.clip(np.abs(tc[:,0])/.02,0,1); ed={}
for i,q in enumerate(tf):
    q=[x for x in q if x>=0]
    for x,y in zip(q,q[1:]+q[:1]): ed.setdefault((min(x,y),max(x,y)),[]).append(i)
pr=np.array([e for e in ed.values() if len(e)==2])
for _ in range(60): t=sco.copy(); n_=np.ones(len(sco)); np.add.at(t,pr[:,0],sco[pr[:,1]]); np.add.at(t,pr[:,1],sco[pr[:,0]]); np.add.at(n_,pr[:,0],1); np.add.at(n_,pr[:,1],1); sco=t/n_
inn=((sco<float(os.environ.get('INN','-.38')))&(tc[:,2]<.76))*1; print('inner leg share line',inn.mean().round(2))   # the inside of the legs is darker, so the two legs stay apart at game size
tro=part('Trousers',tv,tf,d['tw'],['Trousers','Trousers shade'],mi=inn,edges=lambda c:[(.05,.004),(.10,.012)] if c.z>.6 else [(.06,.002),(.30,.02)])
def facet(o,share,deg=38):   # planes instead of soft curves
    for x in o.modifiers: x.show_viewport=x.type!='ARMATURE'
    q=o.modifiers.new('planes','DECIMATE'); q.ratio=share; q.use_collapse_triangulate=True; bpy.context.view_layer.objects.active=o; bpy.ops.object.modifier_move_to_index(modifier='planes',index=0); bpy.ops.object.modifier_apply(modifier='planes')
    for x in o.modifiers: x.show_viewport=True
    o.data.polygons.foreach_set('use_smooth',np.zeros(len(o.data.polygons),bool)); print('planes',o.name,len(o.data.polygons))
def crease(o,cut,to):   # faces that lie in a fold, seen from the points around them
    me=o.data; bm=bmesh.new(); bm.from_mesh(me); bm.faces.ensure_lookup_table(); s=[]
    for f in bm.faces:
        c=f.calc_center_median(); k=[(g.calc_center_median()-c) for e in f.edges for g in e.link_faces if g!=f]; s.append(sum(d.normalized().dot(f.normal) for d in k)/max(len(k),1))
    n=0
    for f,x in zip(bm.faces,s):
        if x>cut and f.material_index!=to: f.material_index=to; n+=1
    bm.to_mesh(me); bm.free(); print('creases',n)
FA=float(os.environ.get('FACET','1'))
if FA<1: facet(tro,FA); crease(tro,float(os.environ.get('CREASE','.22')),1)
if float(os.environ.get('SHF','1'))<1: sh.modifiers.remove(sh.modifiers['Smooth']); facet(sh,float(os.environ['SHF']))
INK=float(os.environ.get('INK','0'))
if INK>0:   # a few long fold lines, drawn on like ink: from the crotch over the thigh, behind the knee, above the cuff
    me=tro.data; me.materials.append(MT['Trousers fold']); from mathutils import Vector as V_
    def seg(p,a,b): t=max(0,min(1,(p-a).dot(b-a)/(b-a).length_squared)); return (p-a-(b-a)*t).length,t
    LN=[]
    for g in (1,-1): LN+=[((.035*g,-.12,.84),(.17*g,-.12,.70),1.1),((.05*g,-.11,.76),(.15*g,-.13,.60),.9),((.07*g,-.09,.50),(.19*g,-.10,.44),1.0),((.21*g,.0,.47),(.10*g,.11,.40),1.0),((.05*g,.10,.82),(.19*g,.10,.68),1.0),((.06*g,.10,.47),(.19*g,.09,.52),.9),((.06*g,-.08,.285),(.20*g,-.08,.31),.9),((.06*g,.09,.30),(.19*g,.08,.28),.8)]
    n=0
    for p in me.polygons:
        c=p.center
        for a,b,w_ in LN:
            a,b=V_(a),V_(b); d_,t=seg(V_((c.x,c.y*.45,c.z)),V_((a.x,a.y*.45,a.z)),V_((b.x,b.y*.45,b.z)))
            if d_<INK*w_*(1.15-.75*t) and (p.normal.y<.35 if a.y<0 else p.normal.y>-.35) and c.x*a.x>0: p.material_index=len(me.materials)-1; n+=1; break
    print('ink faces',n)
part('Boots',d['bv'],d['bf'],d['bw'],['Boots'])
E_=np.load('eyes.npz')
for s in 'LR':
    m=bpy.data.meshes.new('Eye.'+s); m.from_pydata(E_['v'+s].tolist(),[],[tuple(int(x) for x in q if x>=0) for q in E_['f'+s]]); o=bpy.data.objects.new('Eye.'+s,m); S.collection.objects.link(o); mt=bpy.data.materials.get('Eyes') or bpy.data.materials.new('Eyes'); mt.use_nodes=True; mt.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value=(.5,.5,.5,1); mt.diffuse_color=(.5,.5,.5,1); m.materials.append(mt); g=o.vertex_groups.new(name='head'); g.add(list(range(len(m.vertices))),1,'REPLACE'); a=o.modifiers.new('a','ARMATURE'); a.object=rig; o.parent=rig; m.polygons.foreach_set('use_smooth',np.ones(len(m.polygons),bool))
import sys; sys.path.insert(0,os.getcwd()); import hair; hair.make(rig)
for n,o in (('Hair blown',dict(BIGL=1.35,LIFT=.45)),('Hair free 1',{}),('Hair free 2',dict(PH=2.1)),('Hair free 3',dict(PH=4.2))):   # the hood is off: all of it, blown up, then three drawings of one wave in the wind
    k={k:str(v) for k,v in dict(o,HOOD=0).items()}; old={x:os.environ.get(x) for x in k}; os.environ.update(k); hair.make(rig,n)
    for x,y in old.items():
        if y is None: del os.environ[x]
        else: os.environ[x]=y
if float(os.environ.get('HOOD','1')): import wear; wear.make(rig,MT,names)
def lamp(n,e,rot,ang,col=(1,1,1)): l=bpy.data.lights.new(n,'SUN'); l.energy=e; l.angle=math.radians(ang); l.color=col; o=bpy.data.objects.new(n,l); o.rotation_mode='XYZ'; o.rotation_euler=[math.radians(x) for x in rot]; S.collection.objects.link(o); return o
lamp('Key light',3.2,(48,0,-35),8,(1,.97,.93)); lamp('Rim light',2.2,(-60,0,20),10,(.8,.88,1))
w=bpy.data.worlds.new('World'); S.world=w; w.use_nodes=True; w.node_tree.nodes['Background'].inputs[0].default_value=(.62,.64,.68,1); w.node_tree.nodes['Background'].inputs[1].default_value=.55
cam=bpy.data.objects.new('Camera',bpy.data.cameras.new('Camera')); S.collection.objects.link(cam); S.camera=cam; cam.data.lens=85
S.render.engine='BLENDER_EEVEE'; S.eevee.taa_render_samples=16; S.view_settings.view_transform='Standard'; bpy.ops.wm.save_as_mainfile(filepath=os.getcwd()+f'/man{X_}'+os.environ.get('HX','')+'.blend'); print('saved')
