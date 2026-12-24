"""blender --background in.blend --python hglb.py -- out.glb : body, shorts, eyes and skeleton for the game, each pose its own short animation"""
import bpy, sys, os
out = os.path.abspath(sys.argv[sys.argv.index('--')+1]); S = bpy.context.scene; RIG = bpy.data.objects['Player skeleton']; PB = RIG.pose.bones
P = [(0, 'Rest')]+[(m.frame, m.name.capitalize()) for m in sorted(S.timeline_markers, key=lambda m: m.frame)]; keep = {}
for f, n in P: S.frame_set(f); keep[n] = {b.name: (b.location.copy(), b.rotation_quaternion.copy()) for b in PB}
for o in list(S.objects):
    if o.type in ('CAMERA', 'LIGHT'): bpy.data.objects.remove(o)
COL = dict(Skin=(.62, .62, .62), Shorts=(.02, .02, .022), Eyes=(.8, .8, .8), Ink=(.004, .004, .004))
for n, c in COL.items(): m = bpy.data.materials[n]; m.node_tree.nodes.clear(); b = m.node_tree.nodes.new('ShaderNodeBsdfPrincipled'); o = m.node_tree.nodes.new('ShaderNodeOutputMaterial'); m.node_tree.links.new(b.outputs[0], o.inputs[0]); b.inputs['Base Color'].default_value = (*c, 1); b.inputs['Roughness'].default_value = .9; m.use_backface_culling = True
for o in S.objects:
    if o.type == 'MESH':
        for m in [m for m in o.modifiers if m.type == 'SOLIDIFY']: o.modifiers.remove(m)
        if o.name in ('Body', 'Shorts'): o.data.materials.pop(index=len(o.data.materials)-1)   # the outline material is only for Blender
        if 'Ink' in o.vertex_groups: o.vertex_groups.remove(o.vertex_groups['Ink'])
RIG.animation_data_clear(); [bpy.data.actions.remove(a) for a in list(bpy.data.actions)]; ad = RIG.animation_data_create()
for f, n in P:
    ad.action = bpy.data.actions.new(n)
    for b in PB:
        b.location, b.rotation_quaternion = keep[n][b.name]
        for k in (0, 1): b.keyframe_insert('rotation_quaternion', frame=k); (b.name == 'pelvis' and b.keyframe_insert('location', frame=k))
    a = ad.action; s = ad.action_slot; ad.action = None; t = ad.nla_tracks.new(); t.name = n; st = t.strips.new(n, 0, a); st.action_slot = s; t.mute = True
for b in PB: b.location = (0, 0, 0); b.rotation_quaternion = (1, 0, 0, 0)
bpy.ops.export_scene.gltf(filepath=out, export_format='GLB', export_apply=False, export_animations=True, export_animation_mode='NLA_TRACKS', export_skins=True, export_def_bones=False, export_optimize_animation_size=False, export_yup=True)
print('GLB', os.path.getsize(out)//1024, 'KB')
