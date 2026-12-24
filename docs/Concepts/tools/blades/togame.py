"""blender --background man.blend --python game.py -- out.glb : a copy for the test game. the game's clip names and beats, one palette picture, the game's own blades in his hands"""
import bpy, json, numpy as np, sys, os
from mathutils import Matrix, Vector
out=sys.argv[-1]; S=bpy.context.scene; RIG=bpy.data.objects['Player skeleton']; BN=[b for b,_ in json.load(open('bones.json'))]; bo=RIG.data.bones; rest={b:bo[b].matrix_local.copy() for b in BN}; J=np.load('j.npy'); par={b:bo[b].parent.name if bo[b].parent else None for b in BN}; K=12.5
ORDER='soles hair_under hair hair_locks hair_shine shaded_skin knee sweater folds seams trousers elbow scarf scarf_dark scarf_edge skin strings wraps metal back blood ember frost shoes silver'.split(); COL=dict(Skin='skin',Shirt='sweater',Trousers='trousers',Boots='shoes',Hair='hair',**{'Trousers shade':'knee','Hair light':'hair_locks','Hair dark':'hair_under'},Eyes='shaded_skin')
with bpy.data.libraries.load(os.path.expanduser('~')+'/repos/relentless-revenge/assets/models/player/scarf_rogue.blend') as (a,b): b.objects=['Bloodthorn']
pal=bpy.data.objects['Bloodthorn'].data.materials[0]
old=bpy.data.objects['Bloodthorn']; old.name=old.data.name='old'
sys.path.insert(0,os.getcwd()); import hair; EYE=hair.eye()
for o in [o for o in S.objects if o.type=='MESH']:
    me=o.data
    for m in [m for m in o.modifiers if m.type=='SUBSURF']: o.modifiers.remove(m)
    nm=[COL[m.name] for m in me.materials]; mi=[p.material_index for p in me.polygons]; [me.uv_layers.remove(u) for u in list(me.uv_layers)]; uv=me.uv_layers.new(name='Paint')
    for p,i in zip(me.polygons,mi):
        for l in p.loop_indices: uv.data[l].uv=((ORDER.index(nm[i])+.5)/25,.5)
    me.materials.clear(); me.materials.append(pal); [setattr(p,'material_index',0) for p in me.polygons]
# the new daggers hang on two bones of their own, so the grip can slide in his fist
with bpy.data.libraries.load('../blades.blend') as (a,b): b.objects=['red','blue']
bpy.context.view_layer.objects.active=RIG; bpy.ops.object.mode_set(mode='EDIT'); NEW={}
for s,n,g in (('R','red','Bloodthorn'),('L','blue','Ashen')):
    h=RIG.data.edit_bones['hand.'+s]; b=RIG.data.edit_bones.new('blade.'+s); b.head=h.tail; b.tail=h.tail+Vector((0,0,.1)); b.roll=0; b.parent=h; b.use_connect=False
bpy.ops.object.mode_set(mode='OBJECT'); COLS='body light deep shell crack grip'.split()
for s,n,g in (('R','red','Bloodthorn'),('L','blue','Ashen')):
    b=bo['blade.'+s]; rest['blade.'+s]=b.matrix_local.copy(); par['blade.'+s]='hand.'+s; o=bpy.data.objects[n]; o.name=o.data.name=g; S.collection.objects.link(o); me=o.data
    cs=[m.name.split()[1] for m in me.materials]; mi=[p.material_index for p in me.polygons]; uv=me.uv_layers.new(name='Paint'); lo=min(v.co.z for v in me.vertices); hi=max(v.co.z for v in me.vertices)
    for p,i in zip(me.polygons,mi):
        for l in p.loop_indices: uv.data[l].uv=((COLS.index(cs[i])+.5)/6,1-(me.vertices[me.loops[l].vertex_index].co.z-lo)/(hi-lo))
    m=bpy.data.materials.new(g+' blade'); me.materials.clear(); me.materials.append(m); [setattr(p,'material_index',0) for p in me.polygons]
    me.transform(Matrix.Scale(K,4)); o.parent=RIG; o.parent_type='BONE'; o.parent_bone='blade.'+s; o.matrix_parent_inverse=Matrix(); o.matrix_basis=(b.matrix_local@Matrix.Translation((0,b.length,0))).inverted()@b.matrix_local@Matrix.Scale(1/K,4); RIG.pose.bones['blade.'+s].rotation_mode='QUATERNION'
# the game hangs the glow of his eye on the hair piece, at (.52,-1.51,1.42) in its own units: that point is his left eye
US=.052; M=Matrix.Translation(EYE+Vector((0,-.012,0))-Vector((.52,-1.51,1.42))*US)@Matrix.Scale(US,4); fr=bpy.data.objects['Hair']; fr.name=fr.data.name='Fringe'; fr.modifiers.clear(); fr.vertex_groups.clear(); fr.data.transform(M.inverted())
b=bo['head']; T=rest['head']@Matrix.Translation((0,b.length,0)); fr.parent=RIG; fr.parent_type='BONE'; fr.parent_bone='head'; fr.matrix_parent_inverse=Matrix(); fr.matrix_basis=T.inverted()@M
def m4(G,t): m=Matrix(np.asarray(G,float).tolist()).to_4x4(); m.translation=Vector([float(x) for x in t]); return m
D={n:np.load(f'mo/h_{n}.npz') for n in('idle','run','dash','combo','cross','burst','flip')}; ix=lambda n,k:int(np.argmin(np.abs(D[n]['keys']-k)))
def T_(n,L): return [(f,n,ix(n,k)) for f,k in L]
idle=[]; t=0
for i,h in enumerate(D['idle']['hold']): idle.append((t*6,'idle',i)); t+=int(h)
C={'Idle':(idle,120),'Walk':([(i*4.5,'run',i) for i in range(8)],36),
 'Slash':(T_('combo',[(0,0),(4,4),(16,9),(20,12),(40,16),(52,47)]),60),'Return':(T_('combo',[(0,12),(16,16),(20,18),(40,24),(52,47)]),60),'Cross':(T_('combo',[(0,24),(4,27),(16,29),(20,33),(40,40),(52,47)]),60),
 'Flip':(T_('cross',[(0,0),(1,23)])+T_('flip',[(2,0),(6,1),(11.5,2),(16,3)])+T_('cross',[(19,11),(20,16),(42,23),(54,28)]),60),'Dash':(T_('dash',[(0,0),(6,4),(11,8),(41,24),(50,25),(56,28)]),60),
 'Channel':(T_('burst',[(0,0),(4,43),(10,47),(32,52),(35,56),(41,98)]),48)}
S.render.fps=60; RIG.animation_data_create()
for a in list(bpy.data.actions): bpy.data.actions.remove(a)
for b in BN: RIG.pose.bones[b].rotation_mode='QUATERNION'
for name,(L,end) in C.items():
    act=bpy.data.actions.new(name); act.use_fake_user=True; RIG.animation_data.action=act; prev={}
    for f,n,k in L+[(end,L[-1][1],L[-1][2])]:
        G,P=D[n]['G'][k],D[n]['P'][k].copy(); MV=np.zeros(3)
        if n in('dash',): MV=np.array([P[0][0],P[0][1],0]); P=P-MV
        M={b:m4(G[i],P[i]-G[i]@J[i])@rest[b] for i,b in enumerate(BN)}
        for q,s in enumerate('RL'): w=D[n]['M'][k][q].copy(); w[:3,3]-=MV; M['blade.'+s]=Matrix(w.tolist())   # rest of the blade bone = blade standing up in its own axes
        for b in BN+['blade.R','blade.L']:
            pb=RIG.pose.bones[b]; pa=par[b]; X=rest[b].inverted()@M[b] if pa is None else (rest[pa].inverted()@rest[b]).inverted()@(M[pa].inverted()@M[b]); q=X.to_quaternion()
            if b in prev and prev[b].dot(q)<0: q.negate()
            prev[b]=q.copy(); pb.rotation_quaternion=q; pb.keyframe_insert('rotation_quaternion',frame=f)
            if pa is None: pb.location=X.to_translation(); pb.keyframe_insert('location',frame=f)
    for c in [c for l in act.layers for st in l.strips for cb in st.channelbags for c in cb.fcurves]:
        for kp in c.keyframe_points: kp.interpolation='CONSTANT'
RIG.scale=(K,K,K)
for o in list(S.objects):
    if o.type in('LIGHT','CAMERA'): bpy.data.objects.remove(o)
bpy.ops.export_scene.gltf(filepath=out,export_format='GLB',export_animations=True,export_animation_mode='ACTIONS',export_yup=True,export_force_sampling=False,export_optimize_animation_size=False); print('GLB',os.path.getsize(out)//1024,'KB')
