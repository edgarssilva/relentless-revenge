"""Lifts the cloak out of the Player 07 drawings and lays it flat: colors, ink lines and torn ends stay as drawn.
~/.cache/rr-base-model/venv/bin/python or uv run --with pillow --with numpy --with scipy python unwrap.py"""
import numpy as np, sys
from PIL import Image
from scipy import ndimage as nd
P=__import__('os').path.dirname(__import__('os').path.abspath(__file__))+'/../../../Media/Player 07/'
COLS,S,K,BIG=36,96,41,960
PAPER,INK,GRAY,SHADE,BLUE,DEEP=range(6)
COLOR={INK:(14,11,20),GRAY:(92,96,112),SHADE:(66,69,84),BLUE:(186,215,232),DEEP:(140,160,180)}
# side lines of every piece in the drawing, from his shoulder to the tip: (one side, other side)
MAIN={'R9':[(362,485,560,455),(310,520,470,515),(236,582,340,600),(165,603,215,705),(105,625,150,780),(52,642,95,860),(8,735,28,1005)],
 'R5':[(345,405,480,425),(290,465,380,480),(225,527,290,530),(160,592,225,590),(105,637,170,675),(48,680,105,795),(6,750,30,1005)],
 'R7':[(370,360,520,405),(320,430,400,478),(255,510,300,530),(175,590,235,595),(115,650,160,695),(55,715,115,790),(28,800,70,1005)],
 'R8':[(495,350,360,350),(555,440,430,440),(610,512,520,520),(690,540,610,585),(765,570,700,642),(830,598,790,690),(885,598,868,718)]}
LOOSE={'R9':[(318,498,305,515),(240,493,235,580),(165,493,175,590),(100,533,110,592),(42,580,42,592)],
 'R5':[(350,392,300,455),(250,458,250,470),(210,473,210,492),(150,498,160,535),(90,543,113,578),(40,588,60,592)],
 'R7':[(350,392,300,455),(280,438,250,480),(215,473,205,495),(150,498,165,530),(95,538,115,577),(44,585,50,594)],
 'R8':[(700,650,690,665),(745,690,725,730),(790,770,762,790),(830,840,772,822),(858,900,850,898)]}
# how gray turns into blue on the way down, before the torn ends
FADE={'R9':[(368,486,440,535),(315,520,385,570),(262,562,330,608),(222,592,275,655),(165,603,215,705)],
 'R8':[(500,358,385,392),(530,395,430,440),(575,462,490,497),(612,514,545,542),(680,536,610,585),(740,561,670,620)],
 'R5':[(365,397,470,435),(320,440,400,470),(275,485,330,508),(225,530,270,548),(175,578,225,592),(125,625,180,665)]}
ENDS=[(165,603,215,705),(105,625,150,780),(52,642,95,860),(8,735,28,1005)]
RAGS=[('R8',[(570,610,520,650),(615,680,590,715),(650,692,640,752),(690,745,665,758),(710,782,703,787)]),
 ('R8',[(520,670,480,700),(560,730,500,752),(600,780,560,775),(634,803,615,815),(655,855,648,855)]),
 ('R9',[(350,476,345,497),(300,458,300,482),(265,457,262,478),(203,480,204,482)]),
 ('R7',[(290,590,350,650),(235,650,300,705),(203,750,245,765),(196,808,204,810)]),
 ('R8',[(690,460,690,477),(750,459,745,492),(800,473,800,517),(858,499,858,507)])]
SHAWL={'R7':[(560,260,555,395),(520,255,490,420),(470,250,435,425),(430,250,400,400),(413,258,378,362)],
 'R5':[(413,266,360,376),(428,265,385,405),(450,265,430,425),(500,270,490,410),(556,275,552,385)]}

def read(n,cache={}):
    if n in cache: return cache[n]
    a=np.asarray(Image.open(P+n+'.png').convert('RGB')).astype(int); lum=a.mean(2); blue=a[...,2]-a[...,0]
    kind=np.full(lum.shape,PAPER); kind[lum<205]=GRAY; kind[lum<112]=SHADE; kind[blue>=13]=BLUE; kind[lum<78]=INK
    # white that ink closes in on all sides is cloth too
    paper=(kind==PAPER)&~nd.binary_dilation(kind==INK,iterations=1); lab,_=nd.label(paper); out=lab==lab[3,3]
    big=nd.sum(paper,lab,range(lab.max()+1)); out|=np.isin(lab,[i for i in range(1,lab.max()+1) if big[i]>1500])
    out=nd.binary_dilation(out,iterations=2)&(kind==PAPER); kind[(kind==PAPER)&~out]=BLUE
    # the wash is noisy, flat colors are not
    for c in (GRAY,SHADE,BLUE): pass
    votes=np.stack([nd.uniform_filter((kind==c).astype(float),9) for c in range(6)]); votes[INK]=0; votes[PAPER]=0
    soft=votes.argmax(0); keep=(kind==INK)|(kind==PAPER); cache[n]=np.where(keep,kind,soft); return cache[n]
def lay(n,pairs,w,h,black=False):
    """w by h picture of the piece laid flat"""
    p=np.array(pairs,float); step=np.r_[0,np.cumsum([(np.hypot(*(b[:2]-a[:2]))+np.hypot(*(b[2:]-a[2:])))/2 for a,b in zip(p,p[1:])])]; step/=step[-1]
    from scipy.interpolate import PchipInterpolator as Pc
    q=Pc(step,p)((np.arange(h)+.5)/h); u=((np.arange(w)+.5)/w)[None]
    x=q[:,0:1]*(1-u)+q[:,2:3]*u; y=q[:,1:2]*(1-u)+q[:,3:4]*u; k=read(n); H,W=k.shape
    out=k[np.clip(y.round().astype(int),0,H-1),np.clip(x.round().astype(int),0,W-1)]
    if black: out=np.where(out==INK,INK,PAPER)
    return out
def small(k,s=S):
    """shrinks, thin ink lines survive"""
    f=len(k)//s; g=k.reshape(s,f,s,f).transpose(0,2,1,3).reshape(s,s,f*f); n=np.stack([(g==c).mean(2) for c in range(6)]); solid=1-n[PAPER]
    m=n.copy(); m[PAPER]=0; line=n[INK]>.34; m[INK]=0; c=m.argmax(0); c[m.max(0)==0]=INK; 
    lab,q=nd.label(line,np.ones((3,3))); big=nd.sum(line,lab,range(q+1)); c[line&(big[lab]>=9)]=INK; return c,solid
def rgba(c,solid,swap=None):
    o=np.zeros((*c.shape,4),'uint8')
    for k,v in COLOR.items(): o[c==k,:3]=COLOR[(swap or {}).get(k,k)]
    o[...,3]=(solid*255).astype('uint8')
    return o
exec(open(P+'../../Concepts/tools/cape/cut.py').read().split('def runs(row):')[1].split('prev=[]')[0].join(['def runs(row):','']))

# number: name, big banner, loose banner, width and reach of the loose one, its side, how far each side of the big one hangs
R={1:('Banner 1  From R9','R9','R9',.30,.84,0,(.86,1.0)),
   2:('Banner 2  From R5','R5','R5',.26,.90,0,(.84,1.0)),
   3:('Banner 3  From R7','R7','R7',.26,.88,0,(.80,1.0)),
   4:('Banner 4  From R8','R8','R8',.26,1.0,0,(.98,.86)),
   5:('Fade 1  Brushed','R9','R9',.30,.84,'R9',(.86,1.0)),
   6:('Fade 2  Ink line','R9','R9',.30,.84,'R8',(.86,1.0)),
   7:('Fade 3  Mostly gray','R9','R9',.30,.84,'R9',(.86,1.0))}
if __name__=='__main__':
  prev=[]
  for n,(name,main,loose,share,reach,fade,(r0,r1)) in R.items():
    k=np.full((BIG,BIG),PAPER); x=int(share*BIG); start=.16
    def put(piece,x0,x1,a,b):
        h,w=piece.shape
        for i in range(x0,x1):
            u=(i-x0)/(x1-x0); end=(a+(b-a)*u)*BIG; top=start*BIG; ys=np.arange(int(top),int(end)); k[ys,i]=piece[((ys-top)/(end-top)*h).astype(int).clip(0,h-1),min(w-1,int(u*w))]
    big=lay(main,MAIN[main],600,1000)[120:]
    if fade:
        up=lay(fade,FADE[fade],600,2000); gray=((up==GRAY)|(up==SHADE)).mean(1); last=np.where(gray>.02)[0][-1]
        up=up[:last+40]; up=up[(np.arange(540)*len(up)/540).astype(int)]; big=np.vstack([up,lay('R9',ENDS,600,460)])
    put(big,x,BIG,r0,r1)
    put(lay(loose,LOOSE[loose],300,1000)[120:],0,x-6,reach,reach*.97)
    # whole gray cloth under the shawl, until the pieces part
    part=int(.33*BIG); top=k[:part]; top[(top==PAPER)]=GRAY; top[:int(.18*BIG)]=GRAY
    solid=k!=PAPER; lab,_n=nd.label(solid); k[lab!=lab[4,BIG//2]]=PAPER
    solid=k!=PAPER; lab,_n=nd.label(~solid); size=nd.sum(~solid,lab,range(_n+1)); low=set(lab[-1])
    for i in range(1,_n+1):
        if i not in low and size[i]<2500: k[lab==i]=BLUE
    if fade:
        yy,xx=np.mgrid[0:BIG,0:BIG]/BIG; far=((xx-share)/(1-share)).clip(0,1)
        # the loose banner starts gray as well
        k[(k==BLUE)&(xx<share)&(yy<.36+.10*xx/share)]=GRAY
        if n==7: k[(k==BLUE)&(xx>=share)&(yy<.92-.50*far)]=GRAY
        # gray runs into the blue in brush strokes: every hair of the brush stops somewhere else
        rng=np.random.default_rng(4); hair=np.repeat(rng.random(BIG//10),10)*.6+np.repeat(rng.random(BIG//40),40)*.4
        run=np.zeros(BIG); g=(k==GRAY)|(k==SHADE)
        for y in range(1,BIG):
            run=np.where(g[y],0,run+1); reach=(12+95*hair**1.6)*(1 if n!=6 else .0); row=k[y]; row[(row==BLUE)&(run<reach*.45)&(run<y*.5)]=GRAY; row[(row==BLUE)&(run<reach)&(run<y*.5)]=DEEP
    solid=k!=PAPER
    # an ink line around every torn edge
    rim=solid&~nd.binary_erosion(solid,iterations=5,border_value=1); k[rim]=INK
    cuts=[c for c in rips(~solid) if c[0]<.93 and c[1]>.035]; cuts.sort(key=lambda c:-c[1]); keep=[]
    for c in cuts:
        a=int(c[0]*BIG); at=float(np.mean(c[2][a:min(BIG,a+BIG//4)])); g=round(at*(COLS-1)-.5)
        if g<2 or g>COLS-4 or any(abs(g-q[0])<3 for q in keep): continue
        keep.append((g,c))
    keep.sort(key=lambda q:q[0]); idx=np.linspace(0,BIG-1,K).astype(int)
    L=[np.zeros(K)]+[q[1][2][idx] for q in keep]+[np.ones(K)]
    for i in range(1,len(L)): L[i]=np.maximum(L[i],L[i-1]+.004)
    L[-1]=np.ones(K); slit=[1.]+[max(.12,q[1][0]) for q in keep]+[1.]; g=[-1]+[q[0] for q in keep]+[COLS-1]
    with open(f'cloth/{n}.txt','w') as o:
        o.write(name+'\n')
        for i in range(len(g)-1): o.write(f"{g[i]+1} {g[i+1]} {slit[i]:.3f} {slit[i+1]:.3f} "+' '.join(f'{v:.4f}' for v in np.r_[L[i],L[i+1]])+'\n')
    c,a=small(k); rgba(c,a).tofile(f'cloth/{n}.out'); inside=np.where(c==INK,INK,np.where(c==SHADE,DEEP,BLUE)); rgba(inside,a).tofile(f'cloth/{n}.in')
    prev.append(rgba(c,a)); print(name,[(q[0],round(q[1][0],2),round(q[1][1],2)) for q in keep])
  # black rags side by side in one picture
  w=BIG//len(RAGS); k=np.full((BIG,BIG),PAPER)
  for i,(n,p) in enumerate(RAGS): k[:,i*w+6:(i+1)*w-6]=lay(n,p,w-12,BIG,True); k[:80,i*w+6:(i+1)*w-6]=INK
  c,a=small(k); rgba(c,a).tofile('cloth/rags.out'); prev.append(rgba(c,a))
  im=Image.new('RGB',(S*5*len(prev),S*5),(70,50,60))
  for i,p in enumerate(prev): q=Image.fromarray(p).resize((S*5,S*5),0); q.putalpha(q.getchannel('A').point(lambda v:255*(v>107))); im.paste(q,(i*S*5,0),q)
  im.save('cloth/preview.png')
