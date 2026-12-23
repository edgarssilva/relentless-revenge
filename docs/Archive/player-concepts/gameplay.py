"""Run with uv run --with pillow draw.py. Coordinates are native pixels."""
import re
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

out = Path(__file__).resolve().parent
source = (out.parents[1] / 'src/rendering/palette.rs').read_text()
palette = re.findall(r'0x([0-9a-f]{6})', source.split('const SWATCHES:')[1].split('];')[0])
assert len(palette) == 64
colors = dict(zip('XabcdelfghijktuvwBCEIWrR', [0,1,4,5,6,7,8,9,10,11,13,15,16,32,33,34,35,36,37,28,29,30,31,12]))

def sprite(n):
    img = Image.new('RGBA', (56, 54))
    pen = ImageDraw.Draw(img)

    def ink(c):
        return '#' + palette[colors[c] if isinstance(c,str) else c]

    def patch(x,y,rows):
        for j,row in enumerate(rows.strip('\n').splitlines()):
            for i,c in enumerate(row):
                if c != '.':
                    pen.point((x+i,y+j),ink(c))

    def shape(c,*points):
        pen.polygon(points,ink(c))

    def line(c,*points):
        pen.line(points,ink(c))

    # Stagger the legs, with the weight over the back heel.
    shape('a',24,28,35,26,38,35,37,44,40,47,32,47,31,37,29,33,26,38,24,46,17,46,21,42,21,36)
    shape('b',23,30,29,30,23,38,22,42,21,37)
    shape('c',23,32,26,31,22,36)
    shape('b',31,31,35,29,38,36,34,41,34,37)
    line('c',36,32,37,36,34,38)
    patch(18,42,"""
...bbb
..ccba
.bbaaa
ddbbbb
aaaaaa""")
    patch(32,43,"""
.bbbbb
.cccba
.baaabb
ccbbbbbd
aaaaaaaa""")
    if n==1:
        shape('c',34,30,38,31,39,36,35,38,33,34)
        line('d',35,32,38,32)
        line('e',33,42,36,41)
        line('d',33,40,36,39)
    if n==2:
        shape('b',22,29,28,31,25,37,19,39)
        line('d',21,36,24,35)
        line('i',33,38,35,37)
        line('c',34,45,38,46)

    # Open jacket and layered shirt.
    shape('b',23,15,32,12,39,17,35,27,37,31,31,30,25,30,21,32,22,26,20,20)
    shape('a',23,16,31,17,29,26,33,29,23,29,25,23)
    shape('c',23,16,25,21,22,28,21,20)
    line('e',22,18,24,22,22,27)
    shape('c',29,19,36,15,33,23,36,28,29,26)
    line('d',29,20,28,26)
    line('b',30,24,34,21)
    line('c',24,26,28,25)
    line('d',24,28,30,28)
    if n==0:
        shape('b',31,24,38,29,43,35,37,33,37,35,30,30)
        line('c',32,27,39,32)
        line('e',26,19,26,23)
    if n==1:
        shape('a',24,24,33,17,34,18,25,26)
        line('d',26,23,30,20)
        patch(26,26,'ddbbdd\nbbaacc')
    if n==2:
        shape('c',30,18,37,19,35,25,42,31,46,32,39,33,40,35,31,31)
        shape('b',32,23,36,29,42,32,34,30)
        line('d',32,26,37,30)
        line('h',23,28,32,27)

    # Wrapped forearms and frayed cuffs.
    patch(17,16,"""
....bc
...cdc
..cdbb
..cbbb
.bbaaa
.ccbb
.ijj
.jii
.ddl
.elf
.lld
def
ffl
bbb
ii""")
    patch(33,15,("""
.bccc
cdeddc
cdddcbb
cccccbb
bcbbaab
.bcccb
.bbbba
..ijji
..jji
.iiih
.elfd
.lde
dlfd
flea
edb
bbi
.ii""","""
..bcc
.cdedc
.cdcbb
bbbaaba
.bjjii
.jjkii
..jji
..jji
..iid
.elfd
.fle
elfd
ldb
bba
ii""","""
..ccc
.cdddc
.cddcbb
.bccbbb
.ccbaab
..cccbc
..bbbba
...iji
...jji
..iih
..dlf
..fle
.elfd
.fld
.db
.bb
.ii""")[n])
    # Hood up, hood dropped, high collar with a windblown hood.
    if n!=1:
        shape('c',19,10,21,6,26,3,32,3,36,6,36,12,38,15,31,18,22,15)
        shape('d',20,8,26,3,32,3,34,5,29,5,25,8)
        line('e',23,5,27,3,31,3)
        shape('b',27,7,35,10,36,14,30,17)
        line('c',30,16,35,12)
        if n==2:
            shape('b',32,6,39,7,36,12,39,14,32,15)
            line('d',32,5,38,7)
    else:
        shape('c',21,14,34,12,39,15,31,19,24,18)
        line('d',30,16,35,14,38,15)
        patch(19,3,"""
.......b....b
....bbbbb.bba
..ababbbbbbacbb
...abbccbbbbba
.bbbbbaabbbbaab
..baaaabbaaaab
.aaaabaaaaaaaab
....aaaaaaaba""")
    patch(19,7,"""
....aaaaa
..aabbaaaba
.aabbaabaaab
abbaXaaXXXXX
.aXXXaXXXXXX
..XXXXXXXXXi
...XXXXXXii
...XXXXXii
....XXXii
.....XX""")
    if n==1:
        patch(22,12,"""iXhhXjjii
ijhhXjkii
.jiihjji
..iiiji
...iih""")
    if n==2:
        patch(17,8,"""....ccbbb
..ccbbbaa
bbbaabaa
..aaa.a
.a""")
        shape('h',21,14,27,15,35,12,31,17,25,19)
        line('i',23,15,28,16,34,13)
        line('h',34,15,43,17,48,15)
        line('i',36,15,43,16)
    else:
        line('b',22,15,26,18,33,15)
        line('d',27,18,33,15)
    # Light breaks across the brow, then dissipates.
    line(33,25,13,32,10,35,10)
    line(35,26,13,31,11,34,11)
    line(36,26,13,30,11)
    line(37,26,13,28,12)
    line(35,22,12,23,13)
    line(36,23,13,23,13)



    def blade(x,y,reverse):
        main, accent = ('a','f') if reverse else ('f','a')
        shape(main,x,y,x+2,y+2,x-3,y+8,x-9,y+12,x-16,y+14,x-12,y+9,x-8,y+4,x-3,y)
        line(accent,x-15,y+14,x-9,y+12,x-3,y+8,x+2,y+2)
        shape(accent,x-1,y+1,x,y+3,x-6,y+6)
        line(main,x-1,y+2,x-1,y+2)
        line('i',x-3,y-1,x+2,y+3)
        line('j',x-3,y-1,x-2,y)
        line('b',x+1,y-2,x+4,y-5)
    blade(18,31,False)
    if n==1:
        # Raised forearm crossing the chest.
        shape('a',32,24,39,22,39,26,34,29,25,24,25,20)
        shape('d',26,21,35,25,38,24,35,28,26,24)
        line('f',28,22,27,24)
        line('l',31,23,29,25)
        line('f',34,25,32,26)
        line('e',36,25,35,27)
        patch(23,19,'biii\nbjji\nabib')
        shape('X',24,18,19,17,11,15,4,10,8,16,15,20,23,23)
        shape('a',22,19,13,17,6,12,9,16,15,19,22,22)
        line('f',6,12,9,16,15,19,22,22)
        shape('f',21,19,21,21,14,18)
        line('i',23,18,21,23)
        line('j',23,18,22,20)
        line('a',26,21,30,23)
    else:
        blade(33,32,True)
    mask=img.getchannel('A').filter(ImageFilter.MaxFilter(3))
    rim=Image.new('RGBA',img.size,ink('X'))
    rim.putalpha(mask)
    rim.alpha_composite(img)
    tail=ImageDraw.Draw(rim)
    tail.line((34,11,38,10,40,8),ink(35))
    tail.line((41,8,42,8),ink(34))
    tail.point((45,7),ink(33))
    return rim

sheet=Image.new('RGBA',(168,54))
for index in range(3):
    sheet.alpha_composite(sprite(index),(56*index,0))
sheet.save(out/'gameplay-studies.png')
