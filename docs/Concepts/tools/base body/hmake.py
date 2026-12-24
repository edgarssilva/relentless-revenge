"""blender --background --python hmake.py -- in.pkl out.blend render_prefix : skinned human body, plain shorts, eyes, six poses, ink look"""
import bpy, bmesh, sys, pickle, numpy as np, os, math
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree
a = sys.argv[sys.argv.index('--')+1:]; D = pickle.load(open(a[0], 'rb')); V, F, W, J, T = D['V'], D['F'], D['W'], D['J'], D['tails']; BN = D['bones']; B = {b: i for i, b in enumerate(BN)}; NAMES = list(D['frames'])
bpy.ops.wm.read_factory_settings(use_empty=True); S = bpy.context.scene
def lin(v): v /= 255; return v/12.92 if v <= .04045 else ((v+.055)/1.055)**2.4
def toon(name, tones, cuts):
    m = bpy.data.materials.new(name); m.use_nodes = True; n = m.node_tree; n.nodes.clear(); L = n.links; out = n.nodes.new('ShaderNodeOutputMaterial'); em = n.nodes.new('ShaderNodeEmission'); df = n.nodes.new('ShaderNodeBsdfDiffuse'); sr = n.nodes.new('ShaderNodeShaderToRGB'); rp = n.nodes.new('ShaderNodeValToRGB'); rp.color_ramp.interpolation = 'CONSTANT'; df.inputs[0].default_value = (1, 1, 1, 1); e = rp.color_ramp.elements; e[0].position = 0; e[1].position = cuts[0]; [e.new(c) for c in cuts[1:]]
    for k, v in zip(sorted(e, key=lambda q: q.position), tones): k.color = (lin(v),)*3+(1,)
    L.new(df.outputs[0], sr.inputs[0]); L.new(sr.outputs[0], rp.inputs[0]); L.new(rp.outputs[0], em.inputs[0]); L.new(em.outputs[0], out.inputs[0]); m.diffuse_color = (lin(tones[-1]),)*3+(1,); return m
SK = toon('Skin', (128, 172, 214, 244), (.10, .30, .52)); SH = toon('Shorts', (22, 34, 46), (.15, .45)); EY = toon('Eyes', (225, 240), (.2,)); IN = toon('Ink', (6, 6), (.5,)); IN.use_backface_culling = True
arm = bpy.data.armatures.new('Player skeleton'); RIG = bpy.data.objects.new('Player skeleton', arm); S.collection.objects.link(RIG); bpy.context.view_layer.objects.active = RIG; bpy.ops.object.mode_set(mode='EDIT')
for b, i in B.items():
    e = arm.edit_bones.new(b); e.head = J[i]; t = Vector(T[i]); kids = [k for k, p in zip(BN, D['parent']) if p == i]
    if b.split('.')[0] in ('upper', 'upper2', 'fore', 'fore2', 'thigh', 'thigh2', 'knee', 'shin', 'foot', 'pelvis', 'spine', 'spine2', 'chest', 'chest2', 'neck', 'neck2', 'shoulder') and kids: t = Vector(J[B[[k for k in kids if not k.startswith(('thigh', 'shoulder')) or b.startswith('thigh')][0] if b != 'shoulder' else kids[0]]])
    e.tail = t if (t-e.head).length > .004 else e.head+Vector((0, 0, .03))
for b, pa in zip(BN, D['parent']):
    if pa >= 0: e = arm.edit_bones[b]; e.parent = arm.edit_bones[BN[pa]]; e.use_connect = (e.head-e.parent.tail).length < 1e-5
bpy.ops.object.mode_set(mode='OBJECT'); arm.display_type = 'STICK'; RIG.show_in_front = True
def obj(name, v, f, mats, w=None, uv=None):
    me = bpy.data.meshes.new(name); me.from_pydata([tuple(map(float, x)) for x in v], [], [tuple(dict.fromkeys(map(int, x))) for x in f]); [me.materials.append(m) for m in mats]; o = bpy.data.objects.new(name, me); S.collection.objects.link(o); [setattr(p, 'use_smooth', True) for p in me.polygons]
    if uv is not None: l = me.uv_layers.new(name='UVMap'); l.data.foreach_set('uv', np.concatenate([uv[i][:len(p.vertices)] for i, p in enumerate(me.polygons)]).ravel())
    if w is not None: bind(o, w)
    return o
def bind(o, w):
    w = np.where(w < .001, 0, w); k4 = np.argsort(-w, 1)[:, 4:]; np.put_along_axis(w, k4, 0, 1); w = w/w.sum(1, keepdims=True)
    for b, i in B.items():
        k = np.flatnonzero(w[:, i] > 0)
        if len(k): g = o.vertex_groups.new(name=b); [g.add([int(x)], float(w[x, i]), 'REPLACE') for x in k]
    m = o.modifiers.new('Skeleton', 'ARMATURE'); m.object = RIG; o.parent = RIG
def shell(o, th, hem=False):
    n = len(o.data.materials)
    if hem:   # the outline thins out to nothing at the hem, so no loose ends stick out
        e_ = bmesh.new(); e_.from_mesh(o.data); r0 = {v.index for v in e_.verts if v.is_boundary}; r1 = {w.index for v in e_.verts if v.index in r0 for e in v.link_edges for w in e.verts}-r0; g_ = o.vertex_groups.new(name='Ink'); g_.add([v.index for v in e_.verts if v.index not in r0|r1], 1, 'REPLACE'); g_.add(list(r1), .8, 'REPLACE'); g_.add(list(r0), .02, 'REPLACE'); e_.free()
    o.data.materials.append(IN); m = o.modifiers.new('Ink outline', 'SOLIDIFY'); m.thickness = th; m.offset = 1; m.use_flip_normals = True; m.use_rim = False; m.material_offset = n+3
    if hem: m.vertex_group = 'Ink'
body = obj('Body', V, F, [SK], W, D['UV'])
# shorts: the same skin cut clean at the belt and mid thigh, a few millimetres out
hi, lo = J[B['pelvis']][2]+.075, J[B['shin.L']][2]+(J[B['thigh.L']][2]-J[B['shin.L']][2])*.5; bm = bmesh.new(); bm.from_mesh(body.data); dl = bm.verts.layers.deform.verify()
armw = [g.index for g in body.vertex_groups if g.name.split('.')[0].rstrip('0123456789-') in ('upper', 'fore', 'hand', 'finger', 'shoulder')]
bmesh.ops.delete(bm, geom=[v for v in bm.verts if sum(v[dl].get(g, 0) for g in armw) > .3 or v.co.z > hi+.1 or v.co.z < lo-.12], context='VERTS')
for z, inn in ((hi, True), (lo, False)): bmesh.ops.bisect_plane(bm, geom=bm.verts[:]+bm.edges[:]+bm.faces[:], plane_co=(0, 0, z), plane_no=(0, 0, 1), clear_outer=inn, clear_inner=not inn)
inner = [v for v in bm.verts if not v.is_boundary]; [bmesh.ops.smooth_vert(bm, verts=inner, factor=.5, use_axis_x=True, use_axis_y=True, use_axis_z=True) for _ in range(8)]; me = bpy.data.meshes.new('Shorts'); bm.normal_update(); skin_ = BVHTree.FromPolygons([x.co for x in body.data.vertices], [p.vertices[:] for p in body.data.polygons])
for _ in range(3):
    for v in bm.verts:
        c_, n_, _i, _d = skin_.find_nearest(v.co); g_ = (v.co-c_).dot(n_); v.co += n_*max(0, .007-g_)
bm.to_mesh(me); bm.free(); me.materials.clear(); me.materials.append(SH); so = bpy.data.objects.new('Shorts', me); S.collection.objects.link(so); [so.vertex_groups.new(name=g.name) for g in body.vertex_groups]; m = so.modifiers.new('Skeleton', 'ARMATURE'); m.object = RIG; so.parent = RIG; [setattr(p, 'use_smooth', True) for p in me.polygons]
for S_, (c, t) in zip('LR', D['eyes']):
    bm = bmesh.new(); r = float(np.sort(np.linalg.norm(V-c, axis=1))[20]); bmesh.ops.create_uvsphere(bm, u_segments=16, v_segments=10, radius=r*.99, matrix=Matrix.Translation(Vector(c))@Matrix.Rotation(math.pi/2, 4, 'X')); me = bpy.data.meshes.new('Eye.'+S_); bm.to_mesh(me); bm.free(); me.materials.append(EY); me.materials.append(IN); o = bpy.data.objects.new('Eye.'+S_, me); S.collection.objects.link(o)
    for p in me.polygons: p.use_smooth = True; p.material_index = int((Vector(p.center)-Vector(c)).normalized().dot(Vector((0, -1, 0))) > .88)
    w = np.zeros((len(me.vertices), len(BN))); w[:, B['head']] = 1; bind(o, w)
shell(body, .0045); shell(so, .0045, True)
# ---------- six poses with their cameras, frame 0 rests
cam = bpy.data.objects.new('Drawing camera', bpy.data.cameras.new('Drawing camera')); S.collection.objects.link(cam); S.camera = cam; cam.data.sensor_width = 36; cam.data.clip_start = .1; cam.data.clip_end = 600
sun = bpy.data.objects.new('Key light', bpy.data.lights.new('Key light', 'SUN')); S.collection.objects.link(sun); sun.data.energy = math.pi; sun.data.angle = .02; sun.data.use_shadow = False; S.render.resolution_x, S.render.resolution_y = 1152, 1024
rest = {b: arm.bones[b].matrix_local.copy() for b in B}
def m4(G, t): m = Matrix(np.asarray(G).tolist()).to_4x4(); m.translation = Vector(t); return m
def key(f, G, pos):
    M = {b: m4(G[i], pos[i]-G[i]@J[i])@rest[b] for b, i in B.items()}
    for b, i in B.items(): pb = RIG.pose.bones[b]; pa = D['parent'][i]; pb.rotation_mode = 'QUATERNION'; pb.matrix_basis = rest[b].inverted()@M[b] if pa < 0 else (rest[BN[pa]].inverted()@rest[b]).inverted()@(M[BN[pa]].inverted()@M[b]); pb.keyframe_insert('rotation_quaternion', frame=f); pb.keyframe_insert('location', frame=f)
def look(f, R, org, dist, lens, sx, sy):
    A = np.array([[1, 0, 0], [0, 0, -1], [0, 1, 0]], float); cam.matrix_world = m4(R.T@A, org+R.T@np.array([0, -dist, 0])); cam.data.lens = lens; cam.data.shift_x = sx; cam.data.shift_y = sy; l = np.array([-.5, -.55, .66]); l /= np.linalg.norm(l); sun.rotation_mode = 'QUATERNION'; sun.rotation_quaternion = Vector(R.T@l).to_track_quat('Z', 'Y')
    for o, ps in ((cam, ('location', 'rotation_euler')), (cam.data, ('lens', 'shift_x', 'shift_y')), (sun, ('rotation_quaternion',))): [o.keyframe_insert(x, frame=f) for x in ps]
zr = lambda d: np.array([[math.cos(d), -math.sin(d), 0], [math.sin(d), math.cos(d), 0], [0, 0, 1]])
key(0, [np.eye(3)]*len(B), J)
for i, n in enumerate(NAMES, 1): d = D['frames'][n]; key(i, d['G'], d['pos']); dist = 1/d['k']; look(i, d['R'], d['pos'][0], dist, dist*d['s']*36/1152, (576-d['tx'])/1152, (d['ty']-512)/1152); S.timeline_markers.new(n, frame=i)
TURN = (0, -40, -90, 180)
for i, y in enumerate(TURN): look(100+i, zr(math.radians(y)), np.array([0, 0, .93]), 9., 9*500*36/1152, 0, 0); key(100+i, [np.eye(3)]*len(B), J)
look(0, zr(math.radians(-35)), np.array([0, 0, .93]), 9., 9*500*36/1152, 0, 0)
for act in bpy.data.actions:
    for fc in [c for l in act.layers for s in l.strips for b in s.channelbags for c in b.fcurves]:
        for k in fc.keyframe_points: k.interpolation = 'CONSTANT'
S.frame_start, S.frame_end = 0, len(NAMES); w = bpy.data.worlds.new('Page'); S.world = w; w.use_nodes = True; bg = w.node_tree.nodes.get('Background') or w.node_tree.nodes.new('ShaderNodeBackground'); bg.inputs[0].default_value = (0, 0, 0, 1); S.render.film_transparent = True; S.view_settings.view_transform = 'Standard'; S.render.image_settings.color_mode = 'RGBA'
S.render.use_freestyle = True; S.render.line_thickness_mode = 'ABSOLUTE'; fs = bpy.context.view_layer.freestyle_settings; fs.crease_angle = math.radians(100)
while fs.linesets: fs.linesets.remove(fs.linesets[0])
l = fs.linesets.new('Inside')
for k in ('silhouette', 'border', 'crease', 'contour', 'external_contour', 'material_boundary'): setattr(l, 'select_'+k, k in ('silhouette',))
st = l.linestyle; st.color = (.002,)*3; st.thickness = 2.6; st.use_length_min = True; st.length_min = 34; m = st.thickness_modifiers.new('taper', 'ALONG_STROKE'); m.mapping = 'CURVE'; c = m.curve.curves[0]; c.points[0].location = (0, .3); c.points[-1].location = (1, .2); c.points.new(.5, 1); m.curve.update(); m.value_min = .6; m.value_max = 2.6
S.frame_set(0); bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(a[1]), compress=True); print('FACES', {o.name: len(o.data.polygons) for o in S.objects if o.type == 'MESH'}, 'BONES', len(B))
if len(a) > 2:
    for f, n in list(enumerate(NAMES, 1))+[(100+i, f'turn {i}') for i in range(4)]: S.frame_set(f); S.render.filepath = f'{os.path.abspath(a[2])} {n}.png'; bpy.ops.render.render(write_still=True)
