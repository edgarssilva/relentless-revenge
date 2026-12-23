"""Player round 01, parts. H = heads, D = daggers, G = how he shows stolen power (three stages).

Run like player_round_01.py. Options here can be combined with any body.
"""
import sys, os
from parts import *
from player_round_01 import OUT

FIG = {}
def fig(n, **kw):
    def d(f): FIG[n] = (f, kw); return f
    return d

FACE = [(-11,6),(-10.4,-4),(-5,-12),(1,-14.6),(7,-12),(11,-4),(11.5,6),(0,14)]

def bust(s, tone=DARK, neck=PALE, w=23):
    s.tube([(0,-8,9),(0,-19,10)], neck, sh=(2,1))
    return s.shape([(-8,-16),(-w+5,-20.6),(-w,-27),(-w-.6,-31,C),(-9,-29.4),(6,-32),(w+.6,-31,C),(w,-27),(w-5,-20.6),(8,-16),(0,-20.6)], tone, sh=(2.4,1.6))

def ex(s, x, y, tone=24):                 # the ordinary, unlit eye
    s.shape([(x-3.4,y+.4,C),(x-.4,y+1.7),(x+2.8,y-.2,C),(x-.6,y-1.2)], tone, sh=None, line=.3, cast=0, sil=False)

def nose(s, x=1.4, y=-3): s.fold([(x-.4,y+2),(x+1.4,y-1.2),(x-.6,y-1.8)], w=.45)


@fig('H1', name='Fringe')
def h1(s):
    s.shape([(-12,8),(-15,-6),(-13,-19,C),(0,-10),(13,-18,C),(15,-4),(12,8)], BLACK, sh=None)
    bust(s); f = s.shape(FACE, PALE, sh=(3,1.4)); nose(s, 1.8, -5); s.fold([(-2.6,-10),(1,-9.6),(3.6,-10.4)], w=.45); s.fold([(-7,-3),(-4,-8)], w=.5); s.eye(6,-.4,5.4,2,14,trail=0)
    s.shape([(2,17),(-7,17.4),(-14,11),(-17,1),(-20,-8,C),(-14,-5),(-14,-13,C),(-10,-4),(-7,-9,C),(-4,-1),(-1,-8.6,C),(1.6,2),(3,8,C),(6,3.6),(10,2.6,C),(11,6),(15,-9,C),(17,2),(15,11),(10,16)], DIM, sh=(3,2.2))
    for q in ([(0,16),(-9,10),(-13,-2)],[(1,16),(-4,9),(-6,-1)],[(3,16),(1,10),(0,2)],[(6,16),(12,9),(14,-1)]): s.fold(q, w=.42)

@fig('H2', name='Hood and mask')
def h2(s):
    s.shape([(-9,12),(-16,-3),(-18,-19),(18,-19),(17,-3),(11,12)], BLACK, sh=None); bust(s, DIM)
    s.shape(FACE, 30, sh=None); m = s.shape([(-11,-1,C),(1,1.4),(11.4,-1,C),(9,-10),(1,-16.4),(-8,-10)], PALE, sh=(3,1.4)); s.fold([(1,1),(2,-7),(1,-15)], clip=m); s.fold([(-9,-6),(-3,-7.6)], clip=m, w=.35); s.fold([(9,-6),(4,-8)], clip=m, w=.35)
    s.eye(5.6,4,5.6,2,16); s.eye(-4.6,4,5.6,2,16,flip=-1)
    h = unary_union([poly([(-17,-20,C),(-19,-3),(-15,12),(-4,21),(12,26,C),(12,18),(18,8),(19,-4),(17,-20,C),(0,-24)])]).difference(poly([(-11.6,3),(-7,11,C),(1,13.4),(8,11,C),(12.4,3),(12,-9),(1,-18.4),(-11,-9)]))
    s.shape(h, DARK, sh=(3,2)); s.fold([(-15,-14),(-15.4,0),(-9,13),(6,21)]); s.fold([(15,-14),(15.6,0),(11,12)]); s.fold([(-12,-18),(0,-21),(12,-18)])

@fig('H3', name='Bandaged')
def h3(s):
    bust(s, DIM); f = s.shape([(-13,4),(-11,-6),(-5,-13),(1,-15),(7,-13),(12,-6),(13,4),(9,13),(0,16),(-9,13)], LIGHT, sh=(3.4,1.6))
    for a,b in (((-14,10),(14,6)),((-14,13),(12,14)),((-14,-1),(14,-5)),((-13,-5),(12,-9.4)),((-12,-8),(10,-13)),((-14,5),(-2,-2)),((14,1),(2,-3)),((-9,14),(4,7)),((9,14),(-3,9))): s.fold([a,((a[0]+b[0])/2,(a[1]+b[1])/2-1.4),b], clip=f, w=.5)
    s.shape([(0,5,C),(7,6.6),(12.4,4,C),(10,-1.6),(2,-1,C)], 22, sh=None, cast=0, sil=False); s.eye(6.6,2.4,5,2.1,12)
    s.tube([(-12,3,4),(-20,1,4),(-23,-8,3.4),(-29,-10,1.6)], LIGHT, sh=(1,1)); s.shape([(-6,14.6,C),(-14,19),(-20,18,C),(-14,23),(-9,21.6),(-12,28,C),(-4,24),(0,20),(3,26),(10,28,C),(7,22),(13,22,C),(8,18),(6,14.6,C),(0,16)], BLACK, sh=None)

@fig('H4', name='Skull half-mask')
def h4(s):
    s.shape([(-9,14),(-16,2),(-19,-14,C),(-10,-10),(10,-10),(20,-15,C),(16,2),(9,14)], BLACK, sh=None); bust(s); s.shape(FACE, 34, sh=None); s.eye(6,3,5,1.9,14)
    m = s.shape([(-13,8),(-12,-1),(-8,-4),(-8,-10,C),(6,-10.6,C),(8,-4),(12,0),(13,8),(8,14.6),(-8,14.6)], LIGHT, sh=(3,1.4))
    for x in (-5.4,5.8): s.shape(sscale(Point(x,3).buffer(1),4.4,4), 22, sh=None, cast=0, sil=False)
    s.eye(6,3,4.6,2,12); s.shape([(.2,-1.6,C),(-1.6,-5,C),(.2,-4.4,C),(2,-5,C)], 22, sh=None, cast=0, sil=False)
    for x in (-5.6,-3,-.4,2.2,4.6): s.fold([(x,-10.8),(x,-7.8)], w=.55)
    s.fold([(-9,13),(-6,9),(-8,7)], clip=m, w=.5)
    s.shape([(-14,7),(-15,14),(-7,20.6),(6,20.6),(15,13),(14,6,C),(10,12,C),(6,9.6,C),(3,14,C),(-1,10,C),(-5,14,C),(-10,8.4,C)], DIM, sh=(3,2))

@fig('H5', name='Broken oni')
def h5(s):
    s.shape([(-10,14),(-16,0),(-15,-17,C),(0,-12),(15,-17,C),(16,0),(10,14)], BLACK, sh=None); bust(s); s.shape(FACE, PALE, sh=(3,1)); s.eye(6,1.6,5.2,2,14); s.fold([(2,5.4),(9.6,6.6)], w=.8); s.fold([(2,-10),(6,-9.4)], w=.45); nose(s,2,-4)
    s.shape([(-14,8),(6,8),(15,8),(12,16),(0,20.4),(-12,16)], DARK, sh=(2,2))
    m = s.shape([(-14,8),(-13,-4),(-9,-12),(-2,-16.4,C),(1,-11,C),(-1,-7,C),(3,-3,C),(.6,1,C),(4,6,C),(2,11,C),(6,15,C),(-4,16),(-11,13)], MID, sh=(2.4,1.6))
    s.shape([(-10.6,2,C),(-6,5),(-1.6,2.6,C),(-6,.4)], 22, sh=None, cast=0, sil=False); s.eye(-6.2,2.7,4.2,1.7,12,flip=-1); s.fold([(-12,8),(-6,7),(-1,4.4)], clip=m, w=.9)
    s.shape([(-10,-7,C),(-1.6,-6,C),(-2.4,-11),(-7,-12)], 22, sh=None, cast=0, sil=False)
    for x in (-8.6,-5.4,-2.6): s.shape([(x-1.1,-6.6,C),(x+1.1,-6.4,C),(x,-9.6 - (x<-8)*1.4,C)], 250, sh=None, line=.35, cast=0, sil=False)
    s.shape([(-11,11),(-17,16),(-19,25),(-16,33,C),(-13,25),(-5,17),(-5,13)], LIGHT, sh=(1.6,1)); s.fold([(-16,17),(-10,17)], w=.45); s.fold([(-18,21),(-13,21)], w=.45)
    s.shape([(7,14,C),(9,22,C),(10.6,20,C),(12.6,23,C),(14,12,C)], LIGHT, sh=(1.6,1))

@fig('H6', name='Old hand')
def h6(s):
    s.tube([(4,16,7),(8,24,8),(17,25,7),(24,18,2)], DIM); bust(s, MID); f = s.shape(FACE, PALE, sh=(3,1.4)); ex(s,-5,1); s.eye(6,1,4.8,1.7,12)
    s.fold([(-9,4),(-2,3)], w=1); s.fold([(2.6,3),(10,4.4)], w=1); nose(s,1.6,-3.4); s.fold([(8,7),(7,1),(8,-5)], w=.7); s.fold([(-7,-2),(-5,-3)], w=.35)
    s.shape([(-10.4,-2,C),(-7,-6),(-2,-6.4),(1.4,-5.6),(5,-6.4),(8.6,-5),(11,-1,C),(10,-8),(6,-14),(2,-21,C),(-4,-16),(-9,-9)], DIM, sh=(2,1.4)); s.fold([(-2.4,-8.6),(1.4,-8),(5,-8.8)], w=.7, tone=20)
    s.shape([(-11.4,4),(-12,12),(-4,17.6),(5,17.6),(12.6,11),(11.8,4,C),(10,9,C),(3,11.4),(-6,10.6),(-10,8.4,C)], DIM, sh=(2.4,1.6))
    for q in ([(4,17),(-2,14.6),(-9,10)],[(5,17),(5,14),(4,11.6)],[(6,17),(10,13),(11,9)]): s.fold(q)
    s.tube([(2.6,17.4,4),(7.6,18.4,4)], LIGHT, sh=None)

@fig('H7', name='Blindfold', cx=305)
def h7(s):
    s.shape([(-10,14),(-17,-2),(-18,-20,C),(-8,-15),(8,-15),(17,-20,C),(17,-2),(11,14)], DIM, sh=None); bust(s, MID); f = s.shape(FACE, PALE, sh=(3,1.4)); nose(s,1.4,-5.4); s.fold([(-2,-10),(1,-10.6),(4,-10)], w=.45)
    s.tube([(-11,2,6),(-20,-1,6),(-27,5,5),(-33,2,2)], LIGHT); s.tube([(-11,1,6),(-19,-7,5.6),(-26,-6,4.6),(-31,-12,1.8)], LIGHT)
    b = s.shape([(-12.4,5,C),(0,6.6),(12.4,5,C),(12.4,-3,C),(0,-2),(-12.4,-3,C)], LIGHT, sh=(2.4,1)); s.fold([(-12,1),(0,2.8),(12,1)], clip=b); s.fold([(-12,-1),(-4,0)], clip=b)
    s.bolt([(4,-2),(7,-9),(5,-15)], .55); s.bolt([(-6,-2.4),(-7,-8),(-10,-11)], .5); s.bolt([(7,6),(10,12),(16,14)], .55)
    s.shape([(-13,4),(-14,12),(-6,18.6),(6,18.6),(14,12),(13,4,C),(8,11,C),(1,15,C),(-7,10.6,C)], DIM, sh=(2.4,1.8)); s.fold([(1,18),(-6,14),(-11,8)]); s.fold([(2,18),(8,14),(12,8)])

@fig('H8', name='Blank mask')
def h8(s):
    bust(s, DIM, neck=BLACK); s.shape([(-15,6),(-14,-10),(-7,-18),(8,-18),(15,-10),(16,6),(9,18),(-8,18)], BLACK, sh=None)
    m = s.shape([(-12,7),(-11,-5),(-6,-14),(1,-18),(7,-14),(12,-5),(12.6,7),(6,14.6),(-6,14.6)], LIGHT, sh=(3.4,1.6))
    c = [(5,15),(3,9),(7,5),(4,0),(8,-4),(6,-10)]; s.stroke(c, 1.7, light=False, jit=0); s.stroke(c, .8, tone=255, light=False, jit=0)
    s.stroke([(7,5),(11,6)], .9, light=False); s.stroke([(4,0),(-1,-2),(-3,-6)], .7, light=False); s.fold([(-9,2),(-3,2)], w=.35, a=120)

@fig('H9', name='Ram horns')
def h9(s):
    bust(s); f = s.shape(FACE, 32, sh=None); s.eye(5.6,0,5.6,2.1,16); s.eye(-4.6,0,5.6,2.1,16,flip=-1)
    s.shape([(-1,18),(-9,15),(-14,8),(-16,-3,C),(-11,2),(-9,-6,C),(-6,3),(-3,-1.6,C),(0,5),(3,-1.4,C),(6,4),(9,-6,C),(11,2),(17,-3,C),(15,8),(9,15)], DARK, sh=(2.4,2))
    for d in (-1,1):
        h = s.tube([(d*8,13,9),(d*17,17,9.4),(d*25,10,8.4),(d*25,-1,7),(d*17,-5,5),(d*14,.6,2.4)], LIGHT, sh=(1.8,1.6))
        for q in (((8,17),(12,10)),((14,21),(15,12)),((20,20.6),(19,12)),((28.4,14),(21,9.6)),((30,6),(21.4,5)),((29,-1),(21.6,1.6)),((25,-6),(20.4,-1)),((18,-8),(17.6,-2.6))): s.fold([(d*q[0][0],q[0][1]),(d*q[1][0],q[1][1])], clip=h, w=.5)

@fig('H10', name='Storm hair', px=7.9)
def h10(s):
    bust(s); s.shape(FACE, PALE, sh=(3,1.4)); ex(s,-5,-1); s.eye(6,-1,5,2,14); nose(s,1.6,-5); s.fold([(-9,2.6),(-2,1.6)], w=.9); s.fold([(2.6,1.6),(10,3)], w=.9); s.fold([(-2,-10),(4,-10.4)], w=.45)
    puffs = [(-13,8,7),(-19,16,8),(-9,17,9),(-14,26,8),(0,25,10),(12,22,9),(20,14,8),(14,8,6.4),(6,13,7),(22,25,6),(6,34,7)]
    g = unary_union([Point(x,y).buffer(r) for x,y,r in puffs]).difference(poly([(-9,4),(0,8),(9,4),(9,-8),(-9,-8)])); s.shape(biggest(g), DARK, sh=(3.4,3))
    for x,y,r in puffs[1:9]: s.fold([(x+math.cos(a)*r*.86, y+math.sin(a)*r*.86) for a in (2.9,2.2,1.4,.7)], w=.5, tone=MID)
    s.bolt([(-12,21),(-5,14),(-8,8)], .8); s.bolt([(12,27),(16,19),(11,12)], .8); s.bolt([(-20,10),(-25,2),(-22,-6)], .7)

@fig('H11', name='Porthole')
def h11(s):
    bust(s, MID, w=25); s.tube([(-15,-15,7),(0,-19.6,8),(16,-15,7)], PALE, sh=(1.4,1.4))
    for x,y in ((-13,-16),(-5,-18.6),(5,-18.8),(13.6,-16)): s.shape(Point(x,y).buffer(1.1), DARK, sh=None, line=.3, cast=0, sil=False)
    s.shape(sscale(Point(0,1).buffer(1),18,18.6), MID, sh=(4.4,3)); s.fold([(-15,11),(0,14.6),(15,11)], w=.5); s.tube([(-3,20,4),(3,20,4)], PALE)
    s.shape(Point(1.6,-1).buffer(12.4), PALE, sh=(2,2)); s.shape(Point(1.6,-1).buffer(9.4), 26, sh=None, line=.7)
    s.eye(5,-1,4.6,1.9,14); s.eye(-2.4,-1,4.6,1.9,14,flip=-1); s.lite([(-5,2.6),(-3,5.6),(.4,7)], w=.8, a=150)
    for a in range(0,360,45): s.shape(Point(1.6+math.cos(math.radians(a+20))*11,-1+math.sin(math.radians(a+20))*11).buffer(.9), DARK, sh=None, line=.3, cast=0, sil=False)
    s.shape(Point(-18,2).buffer(4), PALE, sh=(1,1)); s.fold([(8,17),(11,13),(9,11)], w=.5)

@fig('H12', name='Stolen crown')
def h12(s):
    s.shape([(-10,14),(-16,0),(-13,-14,C),(0,-10),(13,-14,C),(16,0),(10,14)], BLACK, sh=None); bust(s); f = s.shape(FACE, PALE, sh=(3,1.4)); nose(s,1.4,-6); s.fold([(-3,-10.6),(1,-9.8),(5,-10.8)], w=.5); s.shape([(4.4,-10.4,C),(5.4,-10.6,C),(5,-12.2,C)], 250, sh=None, line=.3, cast=0, sil=False)
    s.shape([(-13,6),(-15,13),(-10,20,C),(-7,16),(-2,23,C),(1,17),(8,21,C),(9,16),(15,14),(13,6)], DARK, sh=(2.4,2))
    c = s.shape([(-14.6,-3,C),(-16,7,C),(-19,17,C),(-11.6,10.6,C),(-8,21,C),(-3.6,10,C),(1.6,23,C),(6,10,C),(11,20,C),(13.6,10.4,C),(20,15,C),(16,6,C),(14.6,-4,C),(0,-1.4)], LIGHT, sh=(3,1.4))
    s.fold([(-15,1),(0,3),(15,.4)], clip=c); s.fold([(-15.6,6),(0,8),(15.6,5.4)], clip=c); s.fold([(8,20),(7,9),(10,3),(8,-3)], clip=c, w=.7)
    s.shape([(2,5.6,C),(6,6.2,C),(9.4,5.2,C),(6,3.6,C)], 22, sh=None, cast=0, sil=False); s.eye(5.8,4.9,4.6,1.3,6); s.eye(-5.6,5.2,4.6,1.2,6,flip=-1)


for i, (k, nm) in enumerate([('fang','Fang'),('karambit','Claw'),('leaf','Leaf'),('cleaver','Cleaver'),('fork','Fork'),('shear','Split shears'),('katar','Punch blade'),('shard','Broken sword'),('sickle','Sickle'),('tusk','Tusk'),('glass','Glass shard'),('bolt','Bolt')], 1):
    def f(s, k=k):
        dagger(s, k, 9, -9, -18, 1.0, tone=.78); dagger(s, k, -8, -10, 16, 1.0, flip=-1, cast=1.4)
    FIG[f'D{i}'] = (f, dict(name=nm, w=560, h=480, px=8.2, ground=236, lw=.92))


# ---- G: the same plain figure three times, so only the power changes
def man(s, ox, tone=PALE, arms=PALE, head=None, blade=.66, bt=None, eyes=True, w=.5):
    O = lambda p: [(x + ox, y, *r) for x, y, *r in p]
    head = tone if head is None else head
    for d in (-1,1):
        s.tube(O([(d*5,40,10),(d*9,22,8),(d*10,4,6)]), tone, line=w, hatch=False); s.shape(O([(d*7,0,C),(d*6.6,5),(d*12,5),(d*17,1.6),(d*17,0,C)]), tone, sh=(1,1), line=w, hatch=False)
    for d in (-1,1):
        dagger(s, 'fang', ox+d*22, 35, 180+d*22, blade, flip=-d, tone=bt, line=.42)
        s.tube(O([(d*11,63,7.4),(d*18,51,6.6),(d*22,37,5.4)]), arms, line=w, hatch=False); s.shape(translate(Point(0,0).buffer(3.4), ox+d*22, 35), arms, sh=(1,1), line=w, hatch=False)
    s.shape(O([(-12,65),(-11,52),(-9,38,C),(9,38,C),(11,52),(12,65),(0,69)]), tone, sh=(3,1.4), line=w, hatch=False)
    s.shape(O([(-10,84),(-8,74),(0,69),(8,74),(10,84),(0,95)]), head, sh=(2.6,1.4), line=w, hatch=False)
    if eyes: s.eye(ox+4.6,81,4.6,1.7,14); s.eye(ox-4,81,4.6,1.7,14,flip=-1) if eyes == 2 else None
    return O

def three(s, f):
    for i, ox in enumerate((-91, -8, 80)):
        s.sil = []; f(i, ox)
    for x in (-50, 36): s.stroke([(x-4,-7),(x+3,-7)], .5, light=False, jit=0); s.stroke([(x,-4.8),(x+3.4,-7),(x,-9.2)], .5, light=False, jit=0)

GK = dict(w=1240, h=700, px=4.6, ground=92, lw=1.05)

@fig('G1', name='Ink climbs his arms', **GK)
def g1(s):
    def f(i, ox):
        ground(s, ox, 20)
        if i == 2:
            s.shape([(ox+a, b, *c) for a,b,*c in [(-14,60),(-26,66,C),(-15,70),(-22,82,C),(-11,82),(-14,99,C),(-3,95),(2,107,C),(6,95),(16,101,C),(12,84),(24,82,C),(15,70),(27,64,C),(14,58),(17,44,C),(9,44),(0,30,C),(-9,44),(-18,42,C)]], 26, sh=None)
            O = man(s, ox, 36, 30, 30, bt=.45, eyes=2)
        else:
            O = man(s, ox, PALE, (PALE, 36)[i], eyes=1)
            if i == 0:
                for d in (-1,1): s.tube(O([(d*20,44,6.6),(d*22,37,5.8)]), 34, sh=None, line=.4, cast=0); s.shape(translate(Point(0,0).buffer(3.5), ox+d*22, 35), 34, sh=None, line=.4, cast=0)
            else: s.shape(O([(-12.4,65),(-11.4,55),(-8,50,C),(-6,57,C),(-3,48,C),(0,58,C),(4,51,C),(6,59,C),(10,53,C),(11.6,56),(12.4,65),(6,68.6),(4,74,C),(0,69),(-4,76,C),(-6,68.6)]), 34, sh=None, line=.4, cast=0)
    three(s, f)

@fig('G2', name='Wears a trophy from every boss', **GK)
def g2(s):
    def f(i, ox):
        ground(s, ox, 20); O = lambda p: [(x + ox, y, *r) for x, y, *r in p]
        if i == 2:
            for d in (-1,1): s.shape(O([(d*6,64),(d*24,84),(d*38,92,C),(d*36,76),(d*40,66,C),(d*31,66),(d*31,56,C),(d*22,58),(d*8,50)]), DARK); s.fold(O([(d*8,62),(d*24,76),(d*37,90)]), tone=MID); s.fold(O([(d*8,60),(d*24,66),(d*38,67)]), tone=MID)
            s.tube(O([(4,40,7),(18,22,6),(30,12,5),(40,18,3),(43,27,1)]), DARK)
        man(s, ox, PALE, eyes=1)
        s.tube(O([(-9,41,3.4),(0,39.6,3.4),(9,41,3.4)]), DARK, cast=.4, line=.4)
        for x in ((0,),( -5,0,5),(-7,-3,1,5))[i]: s.shape(O([(x-1.4,39,C),(x+1.6,39,C),(x+.4,31,C)]), LIGHT, sh=None, line=.4)
        if i:
            s.shape(O([(-6,70),(-16,74),(-24,67),(-25,57,C),(-15,57),(-8,62)]), DIM, sh=(2,2)); s.fold(O([(-23,64),(-15,65),(-8,67)])); s.shape(O([(-22,70),(-30,79,C),(-17,74)]), LIGHT, sh=(1,.6), line=.45)
            s.shape(O([(19,46),(17,34),(20,29,C),(22,33),(25,28,C),(26,35),(25,47)]), DIM, sh=(1.4,1), line=.5)
        if i == 2:
            s.shape(O([(-11,86),(-9,79,C),(-5,84,C),(0,77,C),(5,84,C),(9,79,C),(11,86),(8,97),(-8,97)]), LIGHT, sh=(2.4,1.4))
            for d in (-1,1): s.shape(O([(d*7,95),(d*16,98),(d*21,108),(d*18,116,C),(d*13,106),(d*4,100)]), LIGHT, sh=(1.4,1))
            s.shape(O([(8,70),(18,73),(24,64),(24,56,C),(15,57),(8,61)]), DIM, sh=(2,2))
    three(s, f)

@fig('G3', name='Rebuilds the crown over his head', **GK)
def g3(s):
    def f(i, ox):
        ground(s, ox, 20); n = (1,3,7)[i]; A = {1:[62],3:[128,90,40],7:[175,148,120,90,60,32,5]}[n]
        def shard(a, r, k): 
            t = math.radians(a); x, y = ox + math.cos(t)*r*1.12, 84 + math.sin(t)*r; s.shape(pl([(-3,-4,C),(-3.6,3,C),(0,11,C),(3.4,2,C),(2.6,-4.6,C)], x, y, a - 90, k), LIGHT, sh=(1.2,.8), line=.5); return x, y
        P = [shard(a, (17,19,24)[i], (.7,.85,1.12)[i]) for a in A]
        man(s, ox, (PALE,PALE,MID)[i], eyes=(1,1,2)[i])
        if i == 2:
            for p, q in zip(P, P[1:]): s.bolt([p, q], .45, fork=False)
    three(s, f)

@fig('G4', name='Cracks open, light inside', **GK)
def g4(s):
    def f(i, ox):
        ground(s, ox, 20); O = man(s, ox, (PALE,MID,50)[i], (PALE,MID,50)[i], eyes=(1,1,2)[i])
        L = [[[(-14,58),(-19,50),(-22,40)]], [[(-20,50),(-17,56),(-21,41)],[(-5,64),(0,55),(-4,46)],[(6,62),(3,56)]], [[(-20,42),(-17,54),(-9,62),(0,56),(8,62),(18,52),(21,40)],[(0,56),(-4,46),(2,40)],[(-6,36),(-9,24),(-8,10)],[(6,36),(9,22),(10,8)],[(-3,72),(0,79),(-3,90)],[(0,79),(5,74)]]][i]
        for q in L: s.bolt(O(q), (.8,.75,.8)[i], fork=i > 0)
        if i == 2:
            for x,y,r in ((-17,71,2.2),(-27,58,1.7),(15,74,2),(27,55,1.6),(12,95,1.7),(-13,94,1.5),(20,84,1.3)): s.shape(O([(x-r,y,C),(x,y+r*1.2,C),(x+r,y+.4,C),(x+.3,y-r,C)]), DARK, sh=None, line=.4)
    three(s, f)

@fig('G5', name='His shadow stands up behind him', **GK)
def g5(s):
    def f(i, ox):
        O = lambda p: [(x + ox, y, *r) for x, y, *r in p]
        if i == 0: s.fill(unary_union([poly(O([(-13,0),(-6,2.4),(8,3),(20,8.6),(32,9.4),(33,5),(24,0),(8,-3),(-6,-2.6)])), poly(O([(31,7),(36,12.4),(45,12),(46,7.4),(38,4.4)])), tube(O([(20,7,3.4),(16,12,2.8),(24,14.4,2.4)])), tube(O([(26,2,3.4),(34,-.4,2.8),(42,1,2.4)]))]), 34)
        if i == 1: s.shape(O([(-16,0,C),(-12,30),(-16,58),(-8,72),(-4,96),(6,106),(17,98),(18,78),(27,62),(24,30),(26,0,C)]), 36, sh=None, line=.4, cast=0); s.eye(ox+11,95,4,1.5,14); s.eye(ox+3.4,95,4,1.5,14,flip=-1)
        if i == 2:
            s.shape(O([(-22,0,C),(-19,30),(-32,44),(-38,30,C),(-40,52),(-30,74),(-14,82),(-13,96),(-24,110),(-22,122,C),(-13,112),(-4,106),(8,106),(17,112),(26,123,C),(28,110),(17,96),(18,82),(34,74),(43,52),(42,28,C),(34,44),(22,30),(26,0,C)]), 30, sh=None, line=.4, cast=0)
            s.eye(ox+8.4,100,6.4,2.3,18); s.eye(ox-4.4,100,6.4,2.3,18,flip=-1)
            for d,x in ((-1,-39),(1,42.6)):
                for q in (-3,0,3): s.shape(O([(x+q-1,31,C),(x+q+1,31,C),(x+q+d*.8,24,C)]), 30, sh=None, line=.3, cast=0)
        ground(s, ox, 16); man(s, ox, PALE, eyes=1)
    three(s, f)

@fig('G6', name='Hair turns into a storm', **GK)
def g6(s):
    def f(i, ox):
        ground(s, ox, 20); O = lambda p: [(x + ox, y, *r) for x, y, *r in p]; T = (DIM, DARK, 34)[i]
        if i == 1: s.shape(O([(8,96),(18,94),(28,86,C),(22,84),(34,72,C),(22,74),(28,60,C),(16,68),(6,78)]), T, sh=(2,1.4))
        if i == 2:
            s.shape(O([(-6,96),(4,110),(18,110),(30,118,C),(28,106),(41,104,C),(34,96),(47,86,C),(36,82),(46,66,C),(33,68),(38,48,C),(27,58),(26,38,C),(18,54),(4,70)]), T, sh=(2.4,1.6))
            for q in ([(10,104),(22,100),(30,90)],[(16,92),(26,80),(30,66)],[(14,78),(20,66),(24,50)]): s.bolt(O(q), .6)
        man(s, ox, PALE, eyes=1)
        s.shape(O([(-11,82,C),(-13,90),(-8,98),(0,101),(9,99),(13,92),(11.6,81,C),(7,88,C),(3,84,C),(-1,90,C),(-6,84,C)]), T, sh=(2,1.6))
        if i: s.shape(O([(-10,94),(-17,100,C),(-8,99),(-9,108,C),(0,100)]), T, sh=None)
    three(s, f)

@fig('G7', name='The blades do the growing', **GK)
def g7(s):
    def f(i, ox):
        ground(s, ox, 20); O = man(s, ox, PALE, eyes=1, blade=(.44,.74,.01)[i], bt=(1,.75,.6)[i])
        if i == 2:
            for d in (-1,1):
                dagger(s, 'fang', ox+d*22, 36, 180+d*31, 1.16, flip=-d, tone=.5, line=.5); s.shape(translate(Point(0,0).buffer(3.6), ox+d*22, 35), PALE, sh=(1,1), line=.5)
                s.bolt(O([(d*24,31),(d*32,20),(d*37,7)]), .7)
        if i == 1:
            for d in (-1,1): s.bolt(O([(d*24,30),(d*29,18)]), .5, fork=False)
    three(s, f)

@fig('G8', name='Borrows the arms of the dead', **GK)
def g8(s):
    def f(i, ox):
        ground(s, ox, 20); O = lambda p: [(x + ox, y, *r) for x, y, *r in p]
        if i == 2:
            for d in (-1,1):
                dagger(s, 'sickle', ox+d*30, 100, -d*8, .8, flip=d, line=.42); s.tube(O([(d*7,66,6),(d*24,78,6.6),(d*30,99,5)]), 40, sh=None, line=.4); s.shape(translate(Point(0,0).buffer(3.6), ox+d*30, 100), 40, sh=None, line=.4)
        if i:
            for d in (-1,1):
                if i == 1 and d > 0: continue
                dagger(s, 'tusk', ox+d*36, 68, -d*42, .8, line=.42); s.tube(O([(d*7,62,6),(d*22,57,7),(d*35,67,5)]), 40, sh=None, line=.4); s.shape(translate(Point(0,0).buffer(3.8), ox+d*36, 68), 40, sh=None, line=.4)
        man(s, ox, PALE, eyes=1); 
        if i == 0: s.tube(O([(-20,46,6.6),(-22,37,5.8)]), 40, sh=None, line=.4, cast=0); s.shape(translate(Point(0,0).buffer(4), ox-22, 35), 40, sh=None, line=.4, cast=0)
    three(s, f)


def draw(n):
    f, kw = FIG[n]
    s = Sketch(kw.get('w', 560), kw.get('h', 660), px=kw.get('px', 8.6), ground=kw.get('ground', 338), cx=kw.get('cx'), seed=int(n[1:])*11 + ord(n[0]))
    s.lw = kw.get('lw', .82); f(s); return s


if __name__ == '__main__':
    run(FIG, draw, OUT, sys.argv[1:])
