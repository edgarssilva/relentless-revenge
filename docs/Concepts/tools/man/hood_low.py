"""blender --background --python hood_low.py : fewer, bigger faces -> hood.npz. with -- down: the steps of hood_down.py -> down1.npz to down6.npz"""
import bpy, numpy as np, os, sys
for a,b in [(f'down0_{k}.npz',f'down{k}.npz') for k in range(1,7)] if 'down' in sys.argv else [('hood0.npz','hood.npz')]:
    h=np.load(a); m=bpy.data.meshes.new('h'); m.from_pydata(h['v'].tolist(),[],h['f'].tolist()); o=bpy.data.objects.new('h',m); bpy.context.collection.objects.link(o); q=o.modifiers.new('d','DECIMATE'); q.ratio=float(os.environ.get('RATIO','.07'))
    e=o.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh(); print('hood low',b,len(e.vertices)); np.savez(b,v=np.array([v.co[:] for v in e.vertices]),f=np.array([[*p.vertices]+[-1]*(4-len(p.vertices)) for p in e.polygons]))
