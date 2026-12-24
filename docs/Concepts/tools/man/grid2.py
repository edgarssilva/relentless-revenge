"""grid2.py out name... : every held pose from the front corner (top) and his left side (below), with how long it is held"""
from PIL import Image,ImageDraw,ImageFont
import numpy as np,sys
ft=ImageFont.truetype('/usr/share/fonts/Adwaita/AdwaitaSans-Regular.ttf',18); out,c,*N=sys.argv[1:]; c=int(c); rows=[]
for n in N:
    d=np.load(f'mo/s_{n}.npz'); T=len(d['G'])
    for a in range(0,T,c):
        s=Image.new('RGB',(c*170,440))
        for i in range(a,min(a+c,T)):
            for r,y in enumerate((35,90)):
                im=Image.open(f'kp/{n}_{y}_{i:03d}.png').convert('RGB').crop((45,20,215,240)); 
                if r==0: ImageDraw.Draw(im).text((5,2),f"{n} {d['keys'][i]:g} x{d['hold'][i]}",fill='yellow',font=ft)
                s.paste(im,((i-a)*170,r*220))
        rows.append(s)
s=Image.new('RGB',(c*170,444*len(rows)),'white'); [s.paste(r,(0,444*i)) for i,r in enumerate(rows)]; s.save(out)
