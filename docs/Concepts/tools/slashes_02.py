"""Slash shapes for player round 02: wind for one dagger, red for the other, then both together and the red one growing.

PYTHONDONTWRITEBYTECODE=1 uv run -q --with skia-python --with numpy --with scipy --with shapely --with pillow python slashes_02.py
"""
import os
from figure import *
from PIL import Image, ImageDraw, ImageFont
import player_round_02 as P

W, H, PX = 800, 600, 4.1
SL = {}
def sl(n, name, who='P14'):
    def d(f): SL[n] = (f, name, who); return f
    return d
R = lambda v: RED + v

def brush(s, pts, w, tone, a=255, head=.35):
    """Stroke that swells and thins out at both ends."""
    q = spline(pts, closed=False, step=10); n = len(q) - 1
    k = [w*max(.03, (t/head)**.8 if t < head else ((1-t)/(1-head))**.9) for t in (i/n for i in range(n + 1))]
    L, M = [], []
    for i, (x, y) in enumerate(q):
        a0, b0 = q[max(0, i-1)], q[min(n, i+1)]; d = math.dist(a0, b0) or 1; nx, ny = -(b0[1]-a0[1])/d, (b0[0]-a0[0])/d
        L.append((x + nx*k[i]/2, y + ny*k[i]/2)); M.append((x - nx*k[i]/2, y - ny*k[i]/2))
    g = unary_union([Polygon([L[i], L[i+1], M[i+1], M[i]]).buffer(.02) for i in range(n)]); s.fill(g, tone, a); return g

def ring(cx, cy, r, a0, a1, n=12, sq=1.0): return [(cx + r*math.cos(math.radians(a0 + (a1-a0)*i/n)), cy + sq*r*math.sin(math.radians(a0 + (a1-a0)*i/n))) for i in range(n + 1)]
def halo(s, g, tone, steps=((5, 16), (3, 26), (1.4, 44))): [s.fill(g.buffer(b), tone, a) for b, a in steps]

def torn(s, cx, cy, r0, r1, a0, a1, tone, teeth=9, depth=9, core=None, a=255):
    """Crescent with a clean leading edge and a ripped trailing one."""
    n = teeth*2; o = ring(cx, cy, r1, a0, a1, 40); inn = []
    for i in range(n + 1):
        t = i/n; r = r1 - (r1-r0)*math.sin(math.pi*t)**.7; r -= (depth*s.rnd.uniform(.5, 1.2)*math.sin(math.pi*t)**.5 if i % 2 else 0); q = math.radians(a0 + (a1-a0)*(t - (.018 if i % 2 else 0))); inn.append((cx + r*math.cos(q), cy + r*math.sin(q)))
    g = biggest(Polygon(o + inn[::-1]).buffer(0)); s.fill(g, tone, a)
    if core: arc(s, cx, cy, r1 - (r1-r0)*.42, r1 - .6, a0 + (a1-a0)*.08, a1 - (a1-a0)*.08, core)
    return g

def spark(s, x, y, n, spread, tone, k=1.0, ang=0, wide=60):
    for _ in range(n):
        a = math.radians(ang + s.rnd.uniform(-wide, wide)); d = s.rnd.uniform(.25, 1)*spread; p = (x + math.cos(a)*d, y + math.sin(a)*d); l = s.rnd.uniform(2, 6)*k
        s.fill(lock(p, (p[0]+math.cos(a)*l*.5, p[1]+math.sin(a)*l*.5), (p[0]+math.cos(a)*l, p[1]+math.sin(a)*l), l*.42), tone)


@sl('S1', 'Clean crescents')
def s1(s):
    for r, a0, a1, w, t in ((52, 118, -62, 9, 255), (43, 100, -44, 4.6, 226), (60, 84, -34, 3, 200)): g = arc(s, 8, 50, r - w, r, a0, a1, t); halo(s, g, 235, ((2.4, 22),))
@sl('S2', 'Gust')
def s2(s):
    for i, (r, a0, a1, w) in enumerate(((54, 128, -58, 6), (47, 112, -70, 3.4), (40, 92, -40, 5), (61, 78, -30, 2.4))):
        q = ring(8, 48, r, a0, a1, 14); e = q[-1]; c = [(e[0] + dx, e[1] + dy) for dx, dy in ((-7, -5), (-14, -3), (-15, 4), (-9, 6), (-6, 2))]; brush(s, q + (c if i % 2 == 0 else []), w, (255, 214, 240, 196)[i], head=.4)
    brush(s, [(20,102),(34,112),(48,106),(46,97),(39,99)], 3, 220); brush(s, [(62,86),(76,88),(84,78),(77,73),(73,78)], 3, 220)
@sl('S3', 'Feathers')
def s3(s):
    arc(s, 8, 50, 44, 54, 124, 10, 250)
    for i in range(20):
        a = 44 - i*5; t = math.radians(a); r = 52 + s.rnd.uniform(-7, 12)*min(1, i/5); x, y = 8 + r*math.cos(t), 50 + r*math.sin(t); l = s.rnd.uniform(9, 19); q = math.radians(a - 78 + s.rnd.uniform(-16, 16))
        g = s.shape(lock((x, y), (x+math.cos(q)*l*.6, y+math.sin(q)*l*.6), (x+math.cos(q+.2)*l, y+math.sin(q+.2)*l), l*.27), (255, 226, 200)[i % 3], sh=None, line=0, cast=0, sil=False)
@sl('S4', 'Late cut')
def s4(s):
    A, B = (26, 104), (104, 22); g = brush(s, [A, (66, 64.5), B], 1.6, 255, head=.5); halo(s, g, 235, ((1.6, 40),))
    q = [(58, 72), (72, 60.4), (86, 42)]; m = brush(s, q, 11, 255, head=.5); halo(s, m, 240, ((3, 24),)); brush(s, [(61, 69.6), (72, 60), (84, 45)], 5, 24, head=.5)
    for d in (-1, 1): brush(s, [(52 + d*9, 60 + d*8), (66 + d*10, 47 + d*9)] if d < 0 else [(66 + d*10, 74 + d*3), (80 + d*10, 60 + d*3)], 1.4, 205, head=.5)
@sl('S5', 'Torn')
def s5(s):
    g = torn(s, 8, 50, 40, 55, 124, -60, R(120), 10, 9); halo(s, g, R(150), ((3, 26),)); torn(s, 8, 50, 46, 55, 112, -48, R(170), 8, 4); arc(s, 8, 50, 50.6, 54.6, 100, -36, R(252)); spark(s, 40, 10, 9, 26, R(165), 1, -40, 50)
@sl('S6', 'Ink')
def s6(s):
    for i in range(11): brush(s, ring(10, 46 + s.rnd.uniform(-1.5, 1.5), 40 + i*1.75, 132 - s.rnd.uniform(0, 16), -48 - s.rnd.uniform(0, 26) + (i % 3)*9, 12, 1.05), s.rnd.uniform(2.2, 4.2), R((96, 130, 160, 112)[i % 4]), head=.22)
    for _ in range(20): a = math.radians(s.rnd.uniform(-70, 60)); d = 58 + abs(s.rnd.gauss(0, 9)); s.fill(Point(10 + d*math.cos(a), 46 + d*math.sin(a)).buffer(s.rnd.uniform(.4, 1.8)), R(s.rnd.choice((110, 150))))
    for x, y, l in ((52, 22, 13), (60, 40, 9), (43, 10, 8)): s.fill(tube([(x, y, 1.8), (x, y-l*.7, 1.2), (x, y-l, 2.2)]), R(130))
@sl('S7', 'Claw')
def s7(s):
    for i, (dx, dy, w) in enumerate(((0, 0, 8), (14, 8, 10), (29, 11, 7))):
        q = [(24+dx, 98+dy), (44+dx, 72+dy), (52+dx, 44+dy), (44+dx, 14+dy)]; g = brush(s, q, w, R(112), head=.42); halo(s, g, R(150), ((2.4, 30),)); brush(s, [(a+.9, b) for a, b in q], w*.55, R(200), head=.42); brush(s, [(a+1.4, b) for a, b in q[:3]], w*.2, R(255), head=.5)
@sl('S8', 'Crackle')
def s8(s):
    g = arc(s, 8, 50, 42, 54, 122, -58, R(104)); halo(s, g, R(150), ((4, 22), (2, 36))); arc(s, 8, 50, 46, 53, 112, -48, 22)
    for a, l in ((96, 20), (66, 26), (40, 24), (14, 30), (-12, 24), (-38, 20)):
        t = math.radians(a); x, y = 8 + 53*math.cos(t), 50 + 53*math.sin(t); u = math.radians(a - 24); q = [(x, y)]
        for k in range(1, 5): q.append((x + math.cos(u)*l*k/4 + s.rnd.uniform(-3, 3), y + math.sin(u)*l*k/4 + s.rnd.uniform(-3, 3)))
        for v, c in ((2.4, R(130)), (1.1, R(248))): s.stroke(q, v, tone=c, light=False, taper='out', jit=0)
    s.stroke([(p[0] + s.rnd.uniform(-1.6, 1.6), p[1] + s.rnd.uniform(-1.6, 1.6)) for p in ring(8, 50, 49, 112, -48, 16)], 1.3, tone=R(240), light=False, jit=0)
def wind(s, k=1.0, cx=8, cy=50, a0=118, a1=-62):
    for r, d0, d1, w, t in ((52, 0, 0, 9, 255), (43, -18, 18, 4.6, 226), (60, -34, 28, 3, 200)): arc(s, cx, cy, (r - w)*k, r*k, a0 + d0, a1 + d1, t)
@sl('S9', 'Both at once')
def s9(s):
    wind(s, 1.0, 14, 34, 104, -16); g = torn(s, 14, 74, 40, 56, 22, -106, R(120), 9, 9); halo(s, g, R(150), ((3, 26),)); torn(s, 14, 74, 47, 56, 12, -94, R(170), 7, 4); arc(s, 14, 74, 51.4, 55.6, 4, -84, R(252))
    x, y = 65, 54
    for a, l in ((0, 24), (45, 13), (90, 22), (135, 12), (180, 14), (225, 12), (270, 20), (315, 14)): t = math.radians(a); s.fill(lock((x, y), (x+math.cos(t)*l*.5, y+math.sin(t)*l*.5), (x+math.cos(t)*l, y+math.sin(t)*l), 5), 255)
@sl('S10', 'First floor', 'P13')
def s10(s): wind(s, .94); arc(s, 10, 48, 47, 49.4, 74, -40, R(150))
@sl('S11', 'Three kings in', 'P13')
def s11(s): wind(s, .94); g = torn(s, 10, 46, 47, 61, 104, -60, R(120), 9, 8); torn(s, 10, 46, 53, 61, 92, -48, R(172), 7, 3); arc(s, 10, 46, 57, 60.6, 80, -36, R(250))
@sl('S12', 'Near the end', 'P13')
def s12(s):
    g = torn(s, 10, 46, 48, 78, 134, -58, R(98), 12, 15); halo(s, g, R(140), ((5, 18), (2.4, 30)))
    for a, l in ((112, 20), (88, 27), (62, 24), (34, 30), (8, 24), (-20, 26), (-40, 16)): t = math.radians(a); u = math.radians(a - 26); x, y = 10 + 76*math.cos(t), 46 + 76*math.sin(t); s.fill(lock((x, y), (x+math.cos(u)*l*.5, y+math.sin(u)*l*.5), (x+math.cos(u-.3)*l, y+math.sin(u-.3)*l), 11), R(110))
    torn(s, 10, 46, 60, 77, 120, -60, R(170), 10, 6); arc(s, 10, 46, 70, 76, 104, -46, R(252)); wind(s, .94); spark(s, 60, 16, 12, 40, R(190), 1.2, -30, 60)


def body(s, who):
    """Only the dark outline of a character, so the slash is what you look at."""
    b = Pixel(700, 500, 3, 350, 60, seed=P.SEED(who)); P.FIG[who][0](b); g = unary_union([q.buffer(.05) for q in b.sil]); s.fill(translate(g, 0, 0).buffer(.7), 104); s.fill(g, 20)

def render(n):
    f, name, who = SL[n]; k = dict(P13=(250, 1), P14=(296, 1), )[who]; s = Sketch(W, H, px=PX*(.8 if n == 'S12' else 1), ground=90 if n == 'S12' else 70, cx=k[0], seed=int(n[1:])*13 + 5)
    s.fill(poly([(-40, 0), (0, 4), (46, 0), (4, -5)]), 30, 150); body(s, who); f(s); C, A = s.image_rgb(); bg = paper(W, H, 4, 64)
    return Image.fromarray(np.clip(bg[..., None]*(1 - A[..., None]) + C, 0, 255).astype(np.uint8)), name

if __name__ == '__main__':
    g = 8; cols = 4; im = [(n, *render(n)) for n in SL]; hd = 46; rows = ('Wind · for the pale dagger', 'Red · for the other dagger', 'Together, and the red one growing through a run')
    S = Image.new('RGB', (cols*W + (cols+1)*g, 3*(H + g + hd) + g), (30, 30, 32)); d = ImageDraw.Draw(S); B = '/usr/share/fonts/liberation/LiberationSans-Bold.ttf'; f1, f2, f3 = (ImageFont.truetype(B, k) for k in (34, 25, 28))
    for r, t in enumerate(rows): d.text((g + 10, g + r*(H + g + hd) + 6), t, font=f3, fill=(214, 214, 214))
    for n, m, name in im:
        c = m.copy(); q = ImageDraw.Draw(c); q.text((20, 16), n, font=f1, fill=(236, 236, 236)); q.text((34 + q.textlength(n, font=f1), 24), name, font=f2, fill=(170, 170, 170)); c.save(os.path.join(P.OUT, n + '.png'), optimize=True)
    for i, (n, m, name) in enumerate(im):
        x, y = g + i % cols*(W + g), g + hd + i//cols*(H + g + hd); S.paste(m, (x, y)); d.text((x + 20, y + 16), n, font=f1, fill=(236, 236, 236)); d.text((x + 34 + d.textlength(n, font=f1), y + 24), name, font=f2, fill=(170, 170, 170))
    S = S.resize((S.width*3//4, S.height*3//4), Image.LANCZOS); S.save(os.path.join(P.OUT, 'Slashes.png'), optimize=True)
