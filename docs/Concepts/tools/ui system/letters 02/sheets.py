"""The two comparison pictures. Real menus on the left, the same words in every option on the right."""
import sys; from pathlib import Path; sys.path.insert(0,str(Path(__file__).parent))
from PIL import Image
from view import read,put,S
R=S.parent; INK=(10,6,14); NIGHT=(14,9,20); WHITE=(255,250,252); QUIET=(150,134,160); JADE=(84,196,150); LAV=(214,205,240)
def words(im,L,x,y,s,c):
    for dx,dy in((1,0),(-1,0),(0,1),(0,-1)): put(im,L,x+dx,y+dy,s,INK)
    return put(im,L,x,y,s,c)
big=read(S/'b/body.txt'); shot=lambda n,k,f='0360':Image.open(R/f'shots/f/{n}/{k}/{f}.png').convert('RGB').resize((640,360),0)
def board(rows,h): im=Image.new('RGB',(640,rows*h),NIGHT); return im
out=Path(sys.argv[1]); out.mkdir(parents=True,exist_ok=True)
h=92; T=[('0','Now'),('1','Title 1'),('2','Title 2'),('3','Title 3'),('4','Title 4'),('5','Title 5')]; im=board(len(T),h)
for k,(n,name) in enumerate(T):
    y=k*h; t=read(S/n/'title.txt'); im.paste(shot(n,'pause').crop((30,55,290,55+h-1)),(70,y))
    im.paste(shot(n,'boss','0240').crop((330,216,640,216+h-1)).point(lambda v:int(v*.8)),(330,y))
    words(im,big,8,y+36,name,WHITE if k else QUIET)
    words(im,t,346,y+16,'Blood Price',WHITE); words(im,t,346,y+38,'Demon Slime defeated',LAV); words(im,t,346,y+60,'Level 23',JADE); words(im,t,450,y+60,'Ambush',WHITE)
    for x in range(640): im.putpixel((x,y+h-1),(52,40,60))
im.resize((1920,im.height*3),0).save(out/'Titles.png')
h=126; T=[('2','Now'),('b','Text 1'),('c','Text 2'),('d','Text 3')]; im=board(4,h)
for k,(n,name) in enumerate(T):
    y=k*h; b=read(S/n/'body.txt'); p=shot(n,'pause'); im.paste(p.crop((462,64,640,64+h-1)),(70,y)); im.paste(p.crop((30,136,200,136+h-1)).point(lambda v:0) if 0 else Image.new('RGB',(392,h-1),(24,20,42)),(248,y))
    words(im,big,8,y+54,name,WHITE if k else QUIET)
    for i,(s,c) in enumerate((('Both blades reach 40% further',WHITE),('Right click to become smoke',WHITE),('Portal sealed - 19 left',QUIET),('Quit to desktop',QUIET),('Critical 15%   Gold 1892',QUIET))): words(im,b,266,y+16+i*20,s,c)
    for x in range(640): im.putpixel((x,y+h-1),(52,40,60))
im.resize((1920,im.height*3),0).save(out/'Texts.png')
for n,k,name in(('b','pause','My mix, paused'),('b','pick','My mix, a power')): shot(n,k).resize((1280,720),0).save(out/f'{name}.png')
