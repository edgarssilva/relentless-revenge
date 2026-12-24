import bpy, numpy as np, sys
o=bpy.data.objects['GEO-body_male_realistic']; M=o.modifiers[0]; print(M.type, M.levels, M.render_levels, M.total_levels)
off=o.matrix_world.translation.copy()
def grab(ob):
    d=ob.data; v=np.empty(len(d.vertices)*3); d.vertices.foreach_get('co',v); v=v.reshape(-1,3); f=[tuple(p.vertices) for p in d.polygons]; return v,f
for lv in (0,1,2):
    M.levels=lv; dg=bpy.context.evaluated_depsgraph_get(); dg.update(); e=o.evaluated_get(dg); me=e.to_mesh(); v=np.empty(len(me.vertices)*3); me.vertices.foreach_get('co',v); print(lv,len(me.vertices),v.reshape(-1,3).min(0),v.reshape(-1,3).max(0))
    f=np.array([list(p.vertices)+[-1]*(4-len(p.vertices)) for p in me.polygons]); np.savez(f'mesh{lv}.npz',v=v.reshape(-1,3),f=f); e.to_mesh_clear()
fs=o.data.attributes.get('.sculpt_face_set')
if fs: a=np.empty(len(o.data.polygons),int); fs.data.foreach_get('value',a); np.save('faceset.npy',a); print('sets',len(set(a.tolist())))
E={}
for s in 'LR': eo=bpy.data.objects[f'GEO-body_male_realistic.eye.{s}']; v,f=grab(eo); mw=np.array(o.matrix_world.inverted()@eo.matrix_world); v=v@mw[:3,:3].T+mw[:3,3]; E['v'+s]=v; E['f'+s]=np.array([list(x)+[-1]*(4-len(x)) for x in f])
np.savez('eyes.npz',**E)
