"""blender --background man.blend --python make_hero.py -- hero.blend : man + hood + both blades in his hands + the eight clips of the game, one file to open and edit.
moves: mo/h_*.npz (hold.py). frames are at 60 a second, because the game reads them that way (src/player/visual.rs)"""
import bpy, json, math, numpy as np, os, sys; sys.path.insert(0,os.getcwd()); import hair
from mathutils import Matrix, Vector
out=os.path.abspath(sys.argv[-1]); BLADES=os.environ.get('BLADES','../../../../assets/models/player/blades.blend')
S=bpy.context.scene; RIG=bpy.data.objects['Player skeleton']; BN=[b for b,_ in json.load(open('bones.json'))]; bo=RIG.data.bones; J=np.load('j.npy'); EYE=hair.eye()
SIDES=(('R','red','Red blade'),('L','blue','Blue blade'))
with bpy.data.libraries.load(BLADES) as (a,b): b.objects=['red','blue']
# each blade hangs on a bone of its own, so the grip can slide in his fist
bpy.context.view_layer.objects.active=RIG; bpy.ops.object.mode_set(mode='EDIT')
for s,_,_ in SIDES:
    h=RIG.data.edit_bones['hand.'+s]; b=RIG.data.edit_bones.new('blade.'+s); b.head=h.tail; b.tail=h.tail+Vector((0,0,.1)); b.roll=0; b.parent=h; b.use_connect=False
bpy.ops.object.mode_set(mode='OBJECT'); ALL=BN+['blade.R','blade.L']; rest={b:bo[b].matrix_local.copy() for b in ALL}; par={b:bo[b].parent.name if bo[b].parent else None for b in ALL}
def hang(o,bone,M):   # M: where it stands when he is in his building pose
    b=bo[bone]; o.parent=RIG; o.parent_type='BONE'; o.parent_bone=bone; o.matrix_parent_inverse=Matrix(); o.matrix_basis=(rest[bone]@Matrix.Translation((0,b.length,0))).inverted()@M
HX=lambda h:[((int(h[i:i+2],16)/255+.055)/1.055)**2.4 for i in (0,2,4)]
PAINT=dict(red=dict(body='ba141e',light='e84646',deep='6a0c16',shell='17131c',crack='e0303a',grip='3a2c33'),blue=dict(body='54b4e8',light='beeafa',deep='2462b0',shell='dfe6f2',crack='ffffff',grip='b7c3db'))   # only for Blender, the game reads colors.yaml
for s,n,name in SIDES:
    o=bpy.data.objects[n]; o.name=o.data.name=name; S.collection.objects.link(o); hang(o,'blade.'+s,rest['blade.'+s])
    for c,h in PAINT[n].items(): m=bpy.data.materials[n+' '+c]; m.use_nodes=True; p=m.node_tree.nodes['Principled BSDF']; k=(*HX(h),1); p.inputs['Base Color'].default_value=k; p.inputs['Emission Color'].default_value=k; p.inputs['Emission Strength'].default_value=.45 if c in('body','light','deep') else 1. if c=='crack' else 0; m.diffuse_color=k
# the glow of his left eye hangs here
e=bpy.data.objects.new('Eye',None); e.empty_display_size=1; S.collection.objects.link(e); hang(e,'head',Matrix.Translation(EYE+Vector((0,-.012,0)))@Matrix.Scale(.052,4))
def m4(G,t): m=Matrix(np.asarray(G,float).tolist()).to_4x4(); m.translation=Vector([float(x) for x in t]); return m
D={n:dict(np.load(f'mo/h_{n}.npz')) for n in('idle','run','dash','combo','cross','burst','flip')}; ix=lambda n,k:int(np.argmin(np.abs(D[n]['keys']-k)))
def T_(n,L): return [(f,n,ix(n,k)) for f,k in L]
idle=[]; t=0
for i,h in enumerate(D['idle']['hold']): idle.append((t*6,'idle',i)); t+=int(h)
C={'Idle':(idle,120),'Walk':([(i*4.5,'run',i) for i in range(8)],36),
 'Slash':(T_('combo',[(0,0),(4,4),(16,9),(20,12),(40,16),(52,47)]),60),'Return':(T_('combo',[(0,12),(16,16),(20,18),(40,24),(52,47)]),60),'Cross':(T_('combo',[(0,24),(4,27),(16,29),(20,33),(40,40),(52,47)]),60),
 'Flip':(T_('cross',[(0,0),(1,23)])+T_('flip',[(2,0),(6,1),(11.5,2),(16,3)])+T_('cross',[(19,11),(20,16),(42,23),(54,28)]),60),'Dash':(T_('dash',[(0,0),(6,4),(11,8),(41,24),(50,25),(56,28)]),60),
 'Channel':(T_('burst',[(0,0),(4,43),(10,47),(32,52),(35,56),(41,98)]),48)}
S.render.fps=60; RIG.animation_data_create()
for a in list(bpy.data.actions): bpy.data.actions.remove(a)
for b in ALL: RIG.pose.bones[b].rotation_mode='QUATERNION'
for name,(L,end) in C.items():
    act=bpy.data.actions.new(name); act.use_fake_user=True; RIG.animation_data.action=act; prev={}
    for f,n,k in L+[(end,L[-1][1],L[-1][2])]:
        G,P=D[n]['G'][k],D[n]['P'][k].copy(); MV=np.zeros(3)
        if n=='dash': MV=np.array([P[0][0],P[0][1],0]); P=P-MV   # the game moves him
        M={b:m4(G[i],P[i]-G[i]@J[i])@rest[b] for i,b in enumerate(BN)}
        for q,s in enumerate('RL'): w=D[n]['M'][k][q].copy(); w[:3,3]-=MV; M['blade.'+s]=Matrix(w.tolist())
        for b in ALL:
            pb=RIG.pose.bones[b]; pa=par[b]; X=rest[b].inverted()@M[b] if pa is None else (rest[pa].inverted()@rest[b]).inverted()@(M[pa].inverted()@M[b]); q=X.to_quaternion()
            if b in prev and prev[b].dot(q)<0: q.negate()
            prev[b]=q.copy(); pb.rotation_quaternion=q; pb.keyframe_insert('rotation_quaternion',frame=f)
            if pa is None: pb.location=X.to_translation(); pb.keyframe_insert('location',frame=f)
    for c in [c for l in act.layers for st in l.strips for cb in st.channelbags for c in cb.fcurves]:
        for kp in c.keyframe_points: kp.interpolation='CONSTANT'
    act.use_frame_range=True; act.frame_start,act.frame_end=0,end; act.use_cyclic=name in('Idle','Walk'); print('CLIP',name,len(L),'poses')
RIG.animation_data.action=bpy.data.actions['Idle']; S.frame_start,S.frame_end=0,119; S.frame_set(0); cam=S.camera; w=Vector((math.sin(.7)*.97,-math.cos(.7)*.97,.24)); cam.location=Vector((0,0,.8))+w*6.4; cam.rotation_mode='QUATERNION'; cam.rotation_quaternion=w.to_track_quat('Z','Y'); RIG.show_in_front=True; RIG.data.display_type='STICK'
for n in[x for x in bpy.data.objects.keys() if x[:4]in('Hood','Hair') and x not in('Hood','Hair')]: bpy.data.objects[n].hide_viewport=bpy.data.objects[n].hide_render=True   # Revenge only, the game picks which one shows
for col in (bpy.data.materials,bpy.data.meshes,bpy.data.objects):
    for x in [x for x in col if x.users==0]: col.remove(x)
print('materials',{o.name:[m.name for m in o.data.materials] for o in S.objects if o.type=='MESH'},'bones',len(bo)); bpy.ops.wm.save_as_mainfile(filepath=out,compress=True); print('BLEND',os.path.getsize(out)//1024,'KB')
