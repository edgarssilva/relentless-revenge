"""Outfit 01: how much of each floor around him has nearly the same color as his cloak or hood, in percent.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python floor_colors_12.py captures_dir
"""
import sys
from color_12 import *
shots=sys.argv[1]
def lab(c):
    c=np.asarray(c,float)/255; c=np.where(c>.04045,((c+.055)/1.055)**2.4,c/12.92); m=np.array([[.4124,.3576,.1805],[.2126,.7152,.0722],[.0193,.1192,.9505]]); x=c@m.T/np.array([.9505,1,1.089]); f=np.where(x>.008856,np.cbrt(x),7.787*x+16/116); return np.stack([116*f[...,1]-16,500*(f[...,0]-f[...,1]),200*(f[...,1]-f[...,2])],-1)
F=['Keep','Choir','Kiln','Crown','Cathedral','Crypt','Garden']; X,Y=round(SPOT[0]*2/3),round(SPOT[1]*2/3)
fl=[lab(np.asarray(floor(shots,i,2).convert('RGB').crop((X-170,Y-140,X+170,Y+40))).reshape(-1,3)) for i in range(7)]
print('floor L ',[round(float(np.median(f[:,0]))) for f in fl])
print('share of floor pixels that look close (dE<18) to the cloak / hood')
for c,v in SETS.items():
    cl=v[3] if isinstance(v[3],tuple) else (v[3],)
    share=lambda h:[round(100*float(np.mean([(np.linalg.norm(f-lab(rgb(x)),axis=1)<18).mean() for x in h]))) for f in fl]
    print(c,v[0].ljust(15),'cloak L',[round(float(lab(rgb(x))[0])) for x in cl],share(cl),'hood',share((v[2],)))
