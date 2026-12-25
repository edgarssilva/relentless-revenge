import sys
from pathlib import Path
from PIL import Image
S=Path.home()/'.cache/rr-ui-system/sets'
def read(f):
    r=[]
    for part in f.read_text().rstrip().split('\n\n'):
        l=part.split('\n'); w,x,y=map(int,l[0].rsplit(' ',3)[1:]); r.append((w,x,y,l[1:]))
    return r
def put(p,L,x,y,s,c=(255,255,255)):
    for ch in s:
        w,l,t,a=L[ord(ch)-32]
        for j,r in enumerate(a):
            for i,v in enumerate(r):
                if v=='#' and 0<=x+l+i<p.size[0] and 0<=y+t+j<p.size[1]: p.putpixel((x+l+i,y+t+j),c)
        x+=w
    return x
if __name__=='__main__':
    ns=sys.argv[1]; im=Image.new('RGB',(640,len(ns)*62),(14,9,20))
    for k,n in enumerate(ns):
        H,T,B=[read(S/n/f) for f in('headline.txt','title.txt','body.txt')]; y=k*62+10
        put(im,H,6,y,'Paused Quit? 23'); put(im,T,260,y,'Blood Price  Demon Slime defeated'); put(im,T,260,y+18,'Level 13  Backblast  The Warden  Floor 7'); put(im,B,260,y+38,'40% more damage below half health. Quit to desktop')
    im.resize((im.width*3,im.height*3),0).save('view.png')
