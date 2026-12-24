"""blender --background blades.blend --python see.py -- out.png : both daggers from several sides, flat like in the game (three tones per color)"""
import bpy, math, sys
from mathutils import Vector
S=bpy.context.scene; C=dict(red=dict(body='ba141e',light='e84646',deep='6a0c16',shell='17131c',crack='d21a22',grip='3a2c33'),blue=dict(body='54b4e8',light='beeafa',deep='2462b0',shell='f0f3f8',crack='ffffff',grip='c3cde2'))
hx=lambda h:[((int(h[i:i+2],16)/255+.055)/1.055)**2.4 if int(h[i:i+2],16)>10 else int(h[i:i+2],16)/255/12.92 for i in (0,2,4)]
for n in C:
    for c,h in C[n].items():
        m=bpy.data.materials[n+' '+c]; m.use_nodes=True; t=m.node_tree; t.nodes.clear(); o=t.nodes.new('ShaderNodeOutputMaterial'); e=t.nodes.new('ShaderNodeEmission'); g=t.nodes.new('ShaderNodeNewGeometry'); d=t.nodes.new('ShaderNodeVectorMath'); d.operation='DOT_PRODUCT'; d.inputs[1].default_value=Vector((-.45,-.62,.64)).normalized(); r=t.nodes.new('ShaderNodeValToRGB'); r.color_ramp.interpolation='CONSTANT'; k=hx(h); r.color_ramp.elements[0].color=(*[x*.55 for x in k],1) if c not in('crack',) else (*k,1); r.color_ramp.elements[1].position=.30; r.color_ramp.elements[1].color=(*k,1); q=r.color_ramp.elements.new(.80); q.color=(*[min(1,x*1.25+.02) for x in k],1); t.links.new(g.outputs['Normal'],d.inputs[0]); t.links.new(d.outputs['Value'],r.inputs[0]); t.links.new(r.outputs[0],e.inputs[0]); t.links.new(e.outputs[0],o.inputs[0])
src={n:bpy.data.objects[n] for n in C}; x=0
for n in C:
    src[n].hide_render=True
    for a,b in ((0,0),(50,0)):
        o=src[n].copy(); o.hide_render=False; S.collection.objects.link(o); o.rotation_euler=(math.radians(b),0,math.radians(a)); o.location=(x,0,0); x+=.5
S.render.engine='BLENDER_EEVEE'; w=bpy.data.worlds.new('w'); S.world=w; w.use_nodes=True; w.node_tree.nodes['Background'].inputs[0].default_value=(.16,.17,.2,1); c=bpy.data.objects.new('c',bpy.data.cameras.new('c')); S.collection.objects.link(c); S.camera=c; c.data.type='ORTHO'; c.data.ortho_scale=x+.05; c.location=(x/2-.23,-5,.32); c.rotation_euler=(math.pi/2,0,0); S.render.resolution_x=2300; S.render.resolution_y=1300; S.view_settings.view_transform='Standard'; S.render.use_freestyle=False; S.render.filepath=sys.argv[-1]; bpy.ops.render.render(write_still=True)
