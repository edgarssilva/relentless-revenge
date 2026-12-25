"""the same hood, coming off: his side view is pulled from the points in A to the ones of each step -> down0_*.npz, hood_low.py makes them light"""
import numpy as np
from scipy.interpolate import RBFInterpolator
h=np.load('hood0.npz'); v,f=h['v'],h['f']
# side view, y to the back and z up:      brim top      edge, mid      edge, low       roof          corner        back of head   nape
A=dict(B=(-.150,1.675),E=(-.105,1.575),J=(-.060,1.495),M=(0.,1.675),C=(.138,1.668),H=(.126,1.58),N=(.106,1.49))
FIX=[(-.20,1.42),(-.19,1.30),(-.16,1.20),(-.05,1.18),(-.05,1.32),(-.03,1.43),(.05,1.18),(.05,1.34),(.17,1.18),(.15,1.30),(.106,1.40)]
S={ # where they go, how much wider the opening gets
 1:(dict(B=(-.115,1.735),E=(-.080,1.605),J=(-.055,1.500),M=(.030,1.750),C=(.180,1.700),H=(.155,1.59),N=(.115,1.49)),1.08),
 2:(dict(B=(.110,1.910),E=(.030,1.680),J=(-.030,1.515),M=(.270,1.870),C=(.400,1.720),H=(.265,1.590),N=(.145,1.480)),1.30),   # further than cloth goes, or it hides behind his hair
 3:(dict(B=(.275,1.620),E=(.095,1.540),J=(-.020,1.480),M=(.370,1.470),C=(.340,1.300),H=(.230,1.345),N=(.150,1.415)),1.32),
 # down on his back, and the wind has it: three drawings of one wave, the bag fills, lifts and drops
 4:(dict(B=(.170,1.645),E=(.055,1.550),J=(-.030,1.490),M=(.255,1.520),C=(.285,1.350),H=(.190,1.350),N=(.130,1.420)),1.24),
 5:(dict(B=(.190,1.665),E=(.060,1.555),J=(-.030,1.490),M=(.300,1.560),C=(.375,1.430),H=(.220,1.370),N=(.132,1.420)),1.28),
 6:(dict(B=(.165,1.630),E=(.055,1.545),J=(-.030,1.490),M=(.275,1.530),C=(.350,1.365),H=(.205,1.350),N=(.130,1.420)),1.22)}
P=np.array([*A.values(),*FIX])
for k,(T,wide) in S.items():
    Q=np.array([*(T[n] for n in A),*FIX]); q=RBFInterpolator(P,Q-P,kernel='thin_plate_spline')(v[:,1:]); o=v.copy(); o[:,1:]+=q
    up=np.clip((v[:,2]-1.43)/.10,0,1); up=up*up*(3-2*up); o[:,0]*=1+(wide-1)*up
    if k>2:   # two folds across the cloth where it lies on his back, and a lower middle so it hangs like a bag
        b=np.clip((o[:,1]-.13)/.06,0,1); o[:,1]+=.016*b*np.sin((o[:,2]-.55*np.abs(o[:,0]))*2*np.pi/.105+(k-4)*2.1); o[:,2]-=.10*b*np.clip(np.abs(o[:,0])-.05,0,1)
    np.savez(f'down0_{k}.npz',v=o,f=f)
