"""Makes the two cape files the game loads, from the flat pieces unwrap.py leaves in ./cloth.

  cd <empty folder>; mkdir cloth
  python <here>/unwrap.py       (needs numpy, scipy, pillow)
  python <here>/pack.py 5       (5 is Fade 1, the one in the game)

Each pixel of cape.png is a color number times 40, so assets/colors.yaml decides the real colors:
0 hole, 1 gray, 2 gray_shade, 3 blue, 4 blue_shade, 5 line, 6 rags. Side by side: outside, inside, rags."""
import os,sys
import numpy as np
from PIL import Image
S=96; GAME=os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../../..'); pick=sys.argv[1] if len(sys.argv)>1 else '5'
COLOR=np.array([(92,96,112),(66,69,84),(186,215,232),(140,160,180),(14,11,20)])
def number(name,rags=False):
    a=np.fromfile(f'cloth/{name}.out' if rags else f'cloth/{name}','uint8').reshape(S,S,4).astype(int)
    near=((a[...,None,:3]-COLOR)**2).sum(-1).argmin(-1)+1
    return np.where(a[...,3]<.42*255,0,6 if rags else near)
sheet=np.hstack([number(pick+'.out'),number(pick+'.in'),number('rags',True)])
out=sys.argv[2] if len(sys.argv)>2 else GAME
png,txt=(os.path.join(out,p) for p in (('cape.png','cape.txt') if len(sys.argv)>2 else ('assets/models/player/cape.png','src/player/cape.txt')))
Image.fromarray((sheet*40).astype('uint8')).save(png)
open(txt,'w').writelines(open(f'cloth/{pick}.txt').readlines()[1:])
