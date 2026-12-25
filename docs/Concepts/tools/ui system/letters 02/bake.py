"""Bakes every option of round Letters 02 into the letter files the game reads."""
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
F=Path.home()/'.cache/rr-ui-system'; REPO=Path.home()/'repos/relentless-revenge'
def font(f,cap=None,size=None,w=None):
    def at(z):
        x=ImageFont.truetype(str(F/f),z)
        if w: x.set_variation_by_axes(w)
        return x
    if size: return at(size)
    ok=[]
    for z in range(6,90):
        b=at(z).getmask('H',mode='1').getbbox()
        if b: ok.append((abs(b[3]-b[1]-cap),z))
    m=min(ok)[0]; ok=[z for k,z in ok if k==m]
    return at(ok[len(ok)//2])
def bake(out,x,track=0,space=None):
    art={}; rows=int(x.size*2.4)
    for c in map(chr,range(32,127)):
        wide=max(1,round(x.getlength(c))); im=Image.new('L',(wide+24,rows)); d=ImageDraw.Draw(im); d.fontmode='1'; d.text((10,4),c,font=x,fill=255); p=im.load()
        dots={(i-10,j) for j in range(rows) for i in range(wide+24) if p[i,j]}
        if c==' ' and space: wide=space
        # one clear pixel to the next letter
        if dots and c not in ' Qf': wide=max(wide,max(i for i,_ in dots)+2)
        art[c]=(wide+(track if c!=' ' else 0),dots)
    top=min(j for _,j in art['H'][1]); o=[]
    for c,(wide,dots) in art.items():
        h='space' if c==' ' else c
        if not dots: o.append(f'{h} {wide} 0 0'); continue
        x0,x1=min(i for i,_ in dots),max(i for i,_ in dots); y0,y1=min(j for _,j in dots),max(j for _,j in dots)
        o.append(f'{h} {wide} {x0} {y0-top}\n'+'\n'.join(''.join('#' if (i,j) in dots else '.' for i in range(x0,x1+1)) for j in range(y0,y1+1)))
    out.parent.mkdir(parents=True,exist_ok=True); out.write_text('\n\n'.join(o)+'\n')
S=F/'sets'
import shutil
def copy(n,name): (S/n).mkdir(parents=True,exist_ok=True); shutil.copy(REPO/'assets/letters'/name,S/n/name)
T={'1':(font('fonts2/Pirata.ttf',27),font('fonts2/Alagard.ttf',size=16)),
   '2':(font('fonts2/AlmendraB.ttf',26),font('fonts2/AlmendraB.ttf',12)),
   '3':(font('fonts2/Cinzel.ttf',24,w=[700]),font('fonts2/Cinzel.ttf',11,w=[700])),
   '4':(font('fonts2/Bebas.ttf',27),font('fonts2/Bebas.ttf',13)),
   '5':(font('fonts2/Marker.ttf',25),font('fonts2/Marker.ttf',12))}
if __name__=='__main__':
    for n in '012345': [copy(n,f) for f in ('body.txt','title.txt','headline.txt')]
    for n,(h,t) in T.items(): bake(S/n/'headline.txt',h,space=10); bake(S/n/'title.txt',t,space=5)
    f=S/'2/title.txt'; parts=f.read_text().split('\n\n'); at=ord('l')-32; assert parts[at].startswith('l ')
    parts[at]='l 6 1 -1\n...#.\n####.'+'\n.###.'*11+'\n.####'
    at=ord('u')-32; w=parts[at].split(' ',2); parts[at]=f'u {int(w[1])-1} {w[2]}'; f.write_text('\n\n'.join(parts))
    B={'b':font('fonts/Jersey10-Regular.ttf',size=19),'c':font('fonts2/Departure.otf',size=11),'d':font('fonts2/Romulus.ttf',size=16)}
    for n,x in B.items(): bake(S/n/'body.txt',x); [shutil.copy(S/'2'/f,S/n/f) for f in ('title.txt','headline.txt')]
