"""blender --background man.blend --python play.py -- motion.npz out_prefix size yaw,yaw step [first last] : shows a motion on a floor that rolls under him. yaw 0 = from the front, 90 = his left side"""
import bpy, sys, math, numpy as np, json, os
from mathutils import Matrix, Vector
f,o,px,yaws,step,*r=sys.argv[sys.argv.index('--')+1:]; px=int(px); step=int(step); D=np.load(f); S=bpy.context.scene; cam=S.camera; RIG=bpy.data.objects['Player skeleton']; BN=[b for b,_ in json.load(open('bones.json'))]; bo=RIG.data.bones; rest={b:bo[b].matrix_local.copy() for b in BN}; J=np.load('j.npy'); par={b:bo[b].parent.name if bo[b].parent else None for b in BN}
S.render.resolution_x=S.render.resolution_y=px; S.render.resolution_percentage=100; sp=float(D['speed']) if 'speed' in D else 0; fps=float(D['fps']) if 'fps' in D else 30
fl=bpy.data.materials.new('Floor'); fl.use_nodes=True; t=fl.node_tree; N=t.nodes; L=t.links.new; g=N.new('ShaderNodeNewGeometry'); mp=N.new('ShaderNodeMapping'); ck=N.new('ShaderNodeTexChecker'); ck.inputs['Scale'].default_value=1/(float(D['sq']) if 'sq' in D else .45); ck.inputs['Color1'].default_value=(.30,.31,.33,1); ck.inputs['Color2'].default_value=(.26,.27,.29,1); L(g.outputs['Position'],mp.inputs[0]); L(mp.outputs[0],ck.inputs[0]); L(ck.outputs[0],N['Principled BSDF'].inputs['Base Color']); N['Principled BSDF'].inputs['Roughness'].default_value=.95; mp.inputs['Location'].default_value[2]=.2
bpy.ops.mesh.primitive_plane_add(size=60); bpy.context.object.data.materials.append(fl)
S.world.node_tree.nodes['Background'].inputs[0].default_value=(.42,.44,.47,1)
def m4(G,t): m=Matrix(np.asarray(G,float).tolist()).to_4x4(); m.translation=Vector([float(x) for x in t]); return m
K=range(0,len(D['G']),step) if not r else range(int(r[0]),int(r[1]),step); n=0; FOL=0 if 'nofollow' in D else 1
for k in K:
    G,P=D['G'][k],D['P'][k]; M={b:m4(G[i],P[i]-G[i]@J[i])@rest[b] for i,b in enumerate(BN)}
    for b in BN: pb=RIG.pose.bones[b]; pa=par[b]; pb.matrix_basis=rest[b].inverted()@M[b] if pa is None else (rest[pa].inverted()@rest[b]).inverted()@(M[pa].inverted()@M[b])
    mp.inputs['Location'].default_value[1]=-sp*k/fps
    for y in yaws.split(','):
        pit=math.radians(14); a=math.radians(float(y)); w=Vector((math.sin(a)*math.cos(pit),-math.cos(a)*math.cos(pit),math.sin(pit))); m=Vector((float(P[0][0])*FOL,float(P[0][1])*FOL,.80)); cam.location=m+w*6.4; cam.rotation_mode='QUATERNION'; cam.rotation_quaternion=w.to_track_quat('Z','Y'); S.render.filepath=f'{o}_{y}_{n:03d}.png'; bpy.ops.render.render(write_still=True)
    n+=1
