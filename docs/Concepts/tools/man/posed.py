"""blender --background man.blend --python posed.py -- out.png "idle0,combo3,..." "iso,front,side,back" [px] : him with the new daggers in held poses"""
import bpy, json, math, numpy as np, sys, os
from mathutils import Matrix, Vector
A=sys.argv[sys.argv.index('--')+1:]; out,names,views=A[0],A[1].split(','),A[2].split(','); px=int(A[3]) if len(A)>3 else 300; S=bpy.context.scene; RIG=bpy.data.objects['Player skeleton']; BN=[b for b,_ in json.load(open('bones.json'))]; J=np.load('j.npy'); rest={b:RIG.data.bones[b].matrix_local.copy() for b in BN}; par={b:RIG.data.bones[b].parent.name if RIG.data.bones[b].parent else None for b in BN}
with bpy.data.libraries.load('../../../../assets/models/player/blades.blend') as (a,b): b.objects=['red','blue']
HX=lambda h:[((int(h[i:i+2],16)/255+.055)/1.055)**2.4 for i in (0,2,4)]
C=dict(red=dict(body='ba141e',light='e84646',deep='6a0c16',shell='17131c',crack='d21a22',grip='3a2c33'),blue=dict(body='54b4e8',light='beeafa',deep='2462b0',shell='f0f3f8',crack='ffffff',grip='c3cde2'))
for n in C:
    S.collection.objects.link(bpy.data.objects[n])
    for c,h in C[n].items():
        m=bpy.data.materials[n+' '+c]; m.use_nodes=True; p=m.node_tree.nodes.get('Principled BSDF'); k=(*HX(h),1); p.inputs['Base Color'].default_value=k; p.inputs['Roughness'].default_value=.6; p.inputs['Emission Color'].default_value=k; p.inputs['Emission Strength'].default_value=.45 if c in('body','light','deep') else 1. if c=='crack' else 0
def m4(G,t): m=Matrix(np.asarray(G,float).tolist()).to_4x4(); m.translation=Vector([float(x) for x in t]); return m
base=[o for o in S.objects if o.type=='MESH']; dg=bpy.context.evaluated_depsgraph_get(); X=0; step=2.15
for b in BN: RIG.pose.bones[b].rotation_mode='QUATERNION'
D={}; col=[]
for nm in names:
    n=nm.rstrip('0123456789'); k=int(nm[len(n):]); q=D.setdefault(n,dict(np.load(f'mo/h_{n}.npz'))); G,P=q['G'][k],q['P'][k]; c=np.array([P[0][0],P[0][1],0])
    M={b:m4(G[i],P[i]-G[i]@J[i])@rest[b] for i,b in enumerate(BN)}
    for b in BN:
        pa=par[b]; x=rest[b].inverted()@M[b] if pa is None else (rest[pa].inverted()@rest[b]).inverted()@(M[pa].inverted()@M[b]); pb=RIG.pose.bones[b]; pb.rotation_quaternion=x.to_quaternion(); pb.location=x.to_translation()
    for s,o in enumerate(('red','blue')): bpy.data.objects[o].matrix_world=Matrix(q['M'][k][s].tolist())
    bpy.context.view_layer.update(); dg=bpy.context.evaluated_depsgraph_get(); g=[]
    for o in base:
        e=o.evaluated_get(dg); me=bpy.data.meshes.new_from_object(e); w=bpy.data.objects.new('c',me); w.matrix_world=e.matrix_world.copy(); g.append(w)
    root=bpy.data.objects.new('r',None); g.append(root); col.append((g,c))
for o in base: o.hide_render=True
VW=dict(front=(0,90),side=(90,90),back=(180,90),iso=(-45,55),iso2=(45,55),iso3=(135,55),iso4=(-135,55),top=(0,0),left=(-90,90),game=(0,55))
for r,vn in enumerate(views):
    az,_=VW[vn]
    for i,(g,c) in enumerate(col):
        for w in g:
            if w.type!='MESH': continue
            o=bpy.data.objects.new('i',w.data); o.matrix_world=Matrix.Translation((i*step,-r*40,0))@Matrix.Rotation(-math.radians(az),4,'Z')@Matrix.Translation((-c[0],-c[1],0))@w.matrix_world; S.collection.objects.link(o)
pl=bpy.data.meshes.new('p'); pl.from_pydata([(-3,-3,-.006),(99,-3,-.006),(99,3,-.006),(-3,3,-.006)],[],[(0,1,2,3)]); pm=bpy.data.materials.new('floor'); pm.use_nodes=True; pm.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value=(.13,.15,.19,1); pm.node_tree.nodes['Principled BSDF'].inputs['Roughness'].default_value=1; pl.materials.append(pm)
S.render.resolution_x=int(px*len(col)); S.render.resolution_y=px; cam=S.camera; cam.data.type='ORTHO'; cam.data.ortho_scale=step*len(col) if len(col)>1 else step; F=[]
S.view_settings.view_transform='Standard'
for r,vn in enumerate(views):
    f=bpy.data.objects.new('f',pl); f.location=(0,-r*40,0); S.collection.objects.link(f); el=math.radians(VW[vn][1]); tgt=Vector(((len(col)-1)*step/2,-r*40,.88)); d=Vector((0,-math.sin(el),math.cos(el))); cam.location=tgt+d*12; cam.rotation_euler=(el,0,0); cam.data.clip_end=30; S.render.filepath=f'{out}.{r}.png'; bpy.ops.render.render(write_still=True); F.append(S.render.filepath)
