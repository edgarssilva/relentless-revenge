"""blender --background --factory-startup --python rig.py : the sculpted man + our skeleton, joints on the sculptor's own joint lines, Blender's automatic weights"""
import bpy, numpy as np, json, sys
from mathutils import Vector
d=np.load('mesh0.npz'); V,F=d['v'],[tuple(int(x) for x in q if x>=0) for q in d['f']]
J=dict(pelvis=(0,-.004,.900),spine=(0,.012,.985),spine2=(0,.018,1.070),chest=(0,.020,1.155),chest2=(0,.020,1.250),neck=(0,.022,1.402),neck2=(0,.008,1.447),head=(0,-.008,1.492))
S={'shoulder':(.022,-.030,1.368),'upper':(.165,.010,1.345),'fore':(.294,.004,1.091),'hand':(.376,-.063,.882),
 'finger1-1':(.372,-.088,.868),'finger1-2':(.368,-.131,.842),'finger1-3':(.370,-.158,.818),
 'thigh':(.088,-.004,.868),'shin':(.139,.012,.452),'foot':(.171,.042,.080),'toe':(.227,-.058,.018)}
W=dict(f2=[(.410,-.130,.805),(.419,-.148,.783),(.420,-.160,.760)],f3=[(.419,-.111,.796),(.430,-.123,.769),(.432,-.136,.739)],f4=[(.419,-.088,.789),(.430,-.098,.759),(.428,-.106,.733)],f5=[(.411,-.066,.786),(.421,-.063,.758),(.424,-.063,.739)])
for k,(a,b,c) in W.items():   # the knuckle sits behind the skin between the fingers
    a,b,c=map(np.array,(a,b,c)); hand=np.array(S['hand']); kn=a+(hand-a)/np.linalg.norm(hand-a)*.020; n=k[1]; S[f'finger{n}-1'],S[f'finger{n}-2'],S[f'finger{n}-3']=tuple(kn),tuple(b),tuple(c)
mix=lambda a,b,t: tuple(np.array(a)*(1-t)+np.array(b)*t)
S['upper2']=mix(S['upper'],S['fore'],.45); S['fore2']=mix(S['fore'],S['hand'],.5); S['thigh2']=mix(S['thigh'],S['shin'],.45); S['knee']=tuple(np.array(S['shin'])+[0,0,.0005])
import os; sys.path.insert(0,os.getcwd()); from prop import move
BONES=json.load(open('bones.json')); fing=lambda k: 1. if k.startswith('finger') else 0.
S={k:tuple(move(p,0,fing(k))[0]) for k,p in S.items()}; J={k:tuple(move(p,0,0)[0]) for k,p in J.items()}

for s,g in (('L',1),('R',-1)):
    for k,p in S.items(): J[f'{k}.{s}']=(g*p[0],p[1],p[2])
j=np.array([J[b] for b,_ in BONES]); np.save('j.npy',j)
bpy.ops.wm.read_factory_settings(use_empty=True); C=bpy.context
me=bpy.data.meshes.new('Body'); me.from_pydata(V.tolist(),[],F); me.update(); body=bpy.data.objects.new('Body',me); C.collection.objects.link(body)
arm=bpy.data.armatures.new('Skeleton'); rig=bpy.data.objects.new('Player skeleton',arm); C.collection.objects.link(rig); C.view_layer.objects.active=rig; bpy.ops.object.mode_set(mode='EDIT'); names=[b for b,_ in BONES]
tail={'head':tuple(move((0,-.02,1.68),1.)[0])}; NEXT=dict(pelvis='spine',spine='spine2',spine2='chest',chest='chest2',chest2='neck',neck='neck2',neck2='head',shoulder='upper',upper='upper2',upper2='fore',fore='fore2',fore2='hand',hand='finger3-1',thigh='thigh2',thigh2='shin',shin='foot',foot='toe')
for i,(b,p) in enumerate(BONES):
    e=arm.edit_bones.new(b); e.head=j[i]; base,_,s=b.partition('.'); s='.'+s if s else ''
    if base in NEXT: t=J[NEXT[base]+s]
    elif base=='head': t=tail['head']
    elif base=='toe': t=tuple(np.array(J['toe'+s])+np.array([.028*(1 if s=='.L' else -1),-.062,-.004]))
    elif base=='knee': t=tuple(np.array(j[i])+[0,-.03,0])
    elif base.startswith('finger'):
        k=int(base[-1]); t=J[base[:-1]+str(k+1)+s] if k<3 else tuple(2*np.array(j[i])-np.array(J[base[:-1]+'2'+s]))
    e.tail=t
    if p>=0: e.parent=arm.edit_bones[names[p]]
    if base=='knee': e.use_deform=False
bpy.ops.object.mode_set(mode='OBJECT'); body.select_set(True); rig.select_set(True); C.view_layer.objects.active=rig; print(bpy.ops.object.parent_set(type='ARMATURE_AUTO'))
nv=len(V); WT=np.zeros((nv,len(names)),np.float32); gi={g.index:names.index(g.name) for g in body.vertex_groups if g.name in names}
for vv in me.vertices:
    for g in vv.groups: WT[vv.index,gi[g.group]]=g.weight
print('verts without weight',int((WT.sum(1)<.01).sum()),'per bone min',{names[i]:round(float(x),1) for i,x in enumerate(WT.sum(0)) if x<5}); np.save('wt_raw.npy',WT); bpy.ops.wm.save_as_mainfile(filepath='//rig0.blend' if False else sys.path[0]+'/rig0.blend' if False else __import__('os').getcwd()+'/rig0.blend')
