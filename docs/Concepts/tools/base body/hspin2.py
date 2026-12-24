"""blender --background final.blend --python hspin2.py -- outdir frames "pose" ... : poses turning on a floor disc, level camera a little above"""
import bpy, sys, math, numpy as np
from mathutils import Matrix, Vector
o, n, *names = sys.argv[sys.argv.index('--')+1:]; n = int(n); S = bpy.context.scene; mk = {m.name: m.frame for m in S.timeline_markers}; cam = S.camera; sun = bpy.data.objects['Key light']; RIG = bpy.data.objects['Player skeleton']; body = bpy.data.objects['Body']; zr = lambda a: Matrix.Rotation(a, 3, 'Z')
S.render.film_transparent = True; S.render.resolution_x, S.render.resolution_y = 520, 520; S.render.resolution_percentage = 100
fl = bpy.data.materials.new('Floor'); fl.use_nodes = True; t = fl.node_tree; t.nodes.clear(); e = t.nodes.new('ShaderNodeEmission'); e.inputs[0].default_value = (.56, .56, .56, 1); u = t.nodes.new('ShaderNodeOutputMaterial'); t.links.new(e.outputs[0], u.inputs[0])
bpy.ops.mesh.primitive_circle_add(vertices=96, radius=.95, fill_type='NGON'); d = bpy.context.object; d.data.materials.append(fl)
for x in (cam, cam.data, sun): x.animation_data_clear()
for name in names:
    S.frame_set(mk[name]); dg = bpy.context.evaluated_depsgraph_get(); ev = body.evaluated_get(dg); me = ev.to_mesh(); v = np.empty(len(me.vertices)*3); me.vertices.foreach_get('co', v); v = v.reshape(-1, 3); ev.to_mesh_clear(); z = float(v[:, 2].min())+.004; c = Vector(((v[:, 0].min()+v[:, 0].max())/2, (v[:, 1].min()+v[:, 1].max())/2, z)); d.location = c; m = c+Vector((0, 0, .62)); p = math.radians(14)
    for i in range(n):
        a = 2*math.pi*i/n; w = zr(a)@Vector((0, -math.cos(p), math.sin(p))); cam.location = m+w*9; cam.rotation_mode = 'QUATERNION'; cam.rotation_quaternion = w.to_track_quat('Z', 'Y'); cam.data.sensor_width = 36; cam.data.lens = 9*36/2.15; cam.data.shift_x = cam.data.shift_y = 0; l = (zr(a)@Vector((-.5, -.55, .66))).normalized(); sun.rotation_mode = 'QUATERNION'; sun.rotation_quaternion = l.to_track_quat('Z', 'Y'); S.render.filepath = f'{o}/{name} {i:03d}.png'; bpy.ops.render.render(write_still=True)
