"""blender --background --python hcheck.py -- model.glb poses.pkl out_prefix : load the GLB in an empty file, bend it, compare with the maths, take clay pictures"""
import bpy, sys, pickle, math, numpy as np
from mathutils import Matrix, Vector
from mathutils.kdtree import KDTree
g, pk, out = sys.argv[sys.argv.index('--')+1:]; D = pickle.load(open(pk, 'rb')); bpy.ops.wm.read_factory_settings(use_empty=True); S = bpy.context.scene; bpy.ops.import_scene.gltf(filepath=g)
RIG = next(o for o in S.objects if o.type == 'ARMATURE'); body = bpy.data.objects['Body']; J = D['J']; B = {b: i for i, b in enumerate(D['bones'])}; print('IN FILE', {o.name: (len(o.data.vertices), len(o.data.polygons)) for o in S.objects if o.type == 'MESH' and o.parent}, 'bones', len(RIG.data.bones), 'missing', [b for b in B if b not in RIG.data.bones], 'animations', [a.name for a in bpy.data.actions])
def verts():
    d = bpy.context.evaluated_depsgraph_get(); e = body.evaluated_get(d); m = e.to_mesh(); n = np.empty(len(m.vertices)*3); m.vertices.foreach_get('co', n); M = np.array(body.matrix_world); e.to_mesh_clear(); return n.reshape(-1, 3)@M[:3, :3].T+M[:3, 3]
def dist(a, b): t = KDTree(len(a)); [t.insert(p, i) for i, p in enumerate(a)]; t.balance(); return np.array([t.find(p)[2] for p in b])
for a in ('front hit1', 'front hit3', 'back run1', 'back hit3', 'back ready', 'front idle'):   # the animations inside the file
    RIG.animation_data_create(); act = next(x for x in bpy.data.actions if x.name.lower().startswith(a)); [setattr(t, 'mute', True) for t in RIG.animation_data.nla_tracks]; RIG.animation_data.action = act; RIG.animation_data.action_slot = act.slots[0]; S.frame_set(int(act.frame_range[0])); bpy.context.view_layer.update(); e = dist(verts(), D['poses'][a]['P'])*1000; print(f'ANIMATION {act.name:12s} off by mean {e.mean():.2f} mm, worst {e.max():.2f} mm')
RIG.animation_data_clear(); rest = {b: RIG.data.bones[b].matrix_local.copy() for b in B}; pa = lambda b: RIG.data.bones[b].parent
S.render.engine = 'BLENDER_WORKBENCH'; S.display.shading.light = 'STUDIO'; S.display.shading.color_type = 'MATERIAL'; S.display.shading.show_cavity = True; S.display.shading.show_backface_culling = True; S.render.resolution_x, S.render.resolution_y = 560, 640; S.view_settings.view_transform = 'Standard'; S.render.film_transparent = True
for n, m in bpy.data.materials.items(): m.diffuse_color = (.06, .06, .065, 1) if n.startswith('Shorts') else (.62, .62, .62, 1)
cam = bpy.data.objects.new('c', bpy.data.cameras.new('c')); S.collection.objects.link(cam); S.camera = cam; cam.data.type = 'ORTHO'; cam.data.ortho_scale = 2.15
for n, p in D['poses'].items():
    M = {}
    for b, i in B.items():
        m = Matrix(p['G'][i].tolist()).to_4x4(); m.translation = Vector(p['pos'][i]-p['G'][i]@J[i]); M[b] = m@rest[b]; q = pa(b); pb = RIG.pose.bones[b]; pb.rotation_mode = 'QUATERNION'; pb.matrix_basis = rest[b].inverted()@M[b] if q is None else (rest[q.name].inverted()@rest[b]).inverted()@(M[q.name].inverted()@M[b])
    bpy.context.view_layer.update(); v = verts(); e = dist(v, p['P'])*1000; print(f'POSE {n:12s} off by mean {e.mean():.2f} mm, worst {e.max():.2f} mm')
    if p['test']:
        c = Vector((v.min(0)+v.max(0))/2)
        for k, yaw in enumerate((-35, 145)): a = math.radians(yaw); d = Vector((math.sin(a), -math.cos(a), .3)).normalized(); cam.location = c+d*5; cam.rotation_euler = d.to_track_quat('Z', 'Y').to_euler(); S.render.filepath = f'{out} {n} {k}.png'; bpy.ops.render.render(write_still=True)
