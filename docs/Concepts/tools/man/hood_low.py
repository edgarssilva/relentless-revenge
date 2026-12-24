"""blender --background --python hood_low.py : fewer, bigger faces -> hood.npz"""
import bpy, numpy as np, os
h=np.load('hood0.npz'); m=bpy.data.meshes.new('h'); m.from_pydata(h['v'].tolist(),[],h['f'].tolist()); o=bpy.data.objects.new('h',m); bpy.context.collection.objects.link(o); q=o.modifiers.new('d','DECIMATE'); q.ratio=float(os.environ.get('RATIO','.07'))
e=o.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh(); print('hood low',len(e.vertices)); np.savez(os.environ.get('OUT','hood.npz'),v=np.array([v.co[:] for v in e.vertices]),f=np.array([[*p.vertices]+[-1]*(4-len(p.vertices)) for p in e.polygons]))
