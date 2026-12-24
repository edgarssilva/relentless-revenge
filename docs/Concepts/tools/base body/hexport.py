"""hexport.py fit.json out.pkl: the finished body, skeleton and six poses for Blender"""
from hfit import *; from human import _T; import pickle
s, qs, xs = load(sys.argv[1]); v, j = build(s); q0 = Q0*0; fr = {}
for n in NAMES: G, pos = pose_mats(qs[n], j); q = qs[n]; R = ras.rot(1, np.radians(q[PI['roll']]))@ras.rot(0, np.radians(q[PI['pitch']]))@ras.rot(2, np.radians(q[PI['yaw']])); x = xs[n]; fr[n] = dict(G=G, pos=pos, R=R, s=x[0]*4, tx=x[1]*4, ty=x[2]*4, k=max(x[3], .004))
P = (V0+(np.concatenate([np.maximum(-s[:NT], 0), np.maximum(s[:NT], 0)]).astype(np.float32)@_T).reshape(-1, 3)); m, w, size = s[NT:]
f = lambda x: np.array([max(1-2*x, 0), 2*x if x < .5 else 2-2*x, max(2*x-1, 0)], np.float32); P = (P+(np.outer(f(m), f(w)).ravel()@MAC.reshape(9, -1)).reshape(-1, 3))*np.float32(size); dz = P[:NV, 2].min(); jt = TJ@P-(0, 0, dz); jh = HJ@P-(0, 0, dz)
eyes = [(jh[MB.index('eye.'+S)], jt[MB.index('eye.'+S)]) for S in 'LR']; tails = np.array([jt[src(b)] for b in BONES])
pickle.dump(dict(V=v, F=F, UV=D['UV'], W=WT, J=j, tails=tails, bones=BONES, parent=PARENT, eyes=eyes, frames=fr, shape=dict(zip(SN, map(float, s)))), open(sys.argv[2], 'wb')); print('wrote', sys.argv[2])
