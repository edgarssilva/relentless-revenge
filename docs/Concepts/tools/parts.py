"""Reusable bits: daggers, fists, shoes, hair. Everything else is drawn per character."""
from sketch import *


def place(g, x, y, ang, k=1, flip=1):
    return translate(rotate(sscale(g, k*flip, k, origin=(0, 0)), ang, origin=(0, 0)), x, y)


def pl(pts, x, y, ang, k=1, flip=1):
    r = math.radians(ang); c, n = math.cos(r), math.sin(r)
    return [(x + (p[0]*flip*k)*c - p[1]*k*n, y + (p[0]*flip*k)*n + p[1]*k*c, *p[2:]) for p in pts]


# Blades point up from the fist at (0, 0). Each entry: list of (points, tone), then ink folds, then light edges.
C = 'c'
BLADES = {
 'fang': ([([(-1.2,-5),(1.2,-5),(1.1,4),(-1.1,4)], DARK),
           ([(-4.4,5.4,C),(-1.5,3.6),(1.8,3.7),(4.6,2.6,C),(3.2,6.4),(-2,7,C)], DIM),
           ([(-2.4,6.4,C),(-3.8,10,C),(-3,11,C),(-4.4,15,C),(-3.3,16,C),(-3.9,20,C),(-.6,26),(7,33,C),(5.6,24),(4.2,15),(2.6,6.4,C)], MID)],
          [[(-.6,8),(-1,16),(1.4,24),(5,30)]], [[(2.4,8),(4,16),(5.4,25),(6.6,31.5)]]),
 'karambit': ([([(-1.3,-3.5),(1.3,-3.5),(1.5,5),(-1.5,5)], DARK),
           ([(-3.2,-6),(0,-3.2),(3.2,-6),(0,-9.4)], MID),
           ([(-2.1,5,C),(-3.4,11),(-1.4,18),(5,22.5),(13,21,C),(7,17.5),(3.6,12),(2.4,5,C)], PALE)],
          [[(-.6,7),(-.9,12),(1.6,17),(6,20)]], []),
 'cleaver': ([([(-1.2,-6),(1.2,-6),(1.2,4),(-1.2,4)], DARK),
           ([(-1.6,4,C),(-2,8,C),(-6.8,9,C),(-7.4,25),(-5,27.5,C),(3.2,29,C),(3,4,C)], PALE)],
          [[(-4.4,10),(-4.9,24)],[(-1.2,25.6),(.2,25.7)]], []),
 'bolt': ([([(-1.1,-5),(1.1,-5),(1.1,4),(-1.1,4)], DARK),
           ([(-3,4.6,C),(3,4,C),(2.4,6.6,C),(-2.4,7,C)], DIM),
           ([(-2.6,6.6,C),(-5.4,17,C),(-1.6,16.4,C),(-3.6,24,C),(6.4,34,C),(3.4,22,C),(6,21.6,C),(2.8,6.4,C)], PALE)],
          [[(.2,8),(-1.6,14.6),(2.2,17),(1,23),(4.6,30)]], []),
 'katar': ([([(-5,-4,C),(-3.4,-4,C),(-3.4,5,C),(-5,5,C)], DIM), ([(5,-4,C),(3.4,-4,C),(3.4,5,C),(5,5,C)], DIM),
           ([(-4,-1),(4,-1),(4,1.2),(-4,1.2)], DARK),
           ([(-6,4.6,C),(6,4.6,C),(5.2,12),(0,27,C),(-5.2,12)], PALE)],
          [[(0,6),(0,24)]], []),
 'shard': ([([(-1.3,-8),(1.3,-8),(1.2,4),(-1.2,4)], DARK), ([(-2,-10),(2,-10),(1.6,-7),(-1.6,-7)], DIM),
           ([(-7.5,5.6,C),(-7,3.4,C),(7,3.4,C),(7.5,5.6,C)], DIM),
           ([(-4,5.6,C),(-4.2,17,C),(-1.6,20.5,C),(-.6,18.4,C),(2,24.6,C),(4.2,19.6,C),(4,5.6,C)], PALE)],
          [[(-1.3,6.4),(-1.4,17)],[(1.3,6.4),(1.4,19)]], []),
 'sickle': ([([(-1.1,-7),(1.1,-7),(1.1,15),(-1.1,15)], DARK),
           ([(-2.6,13,C),(-2,17.4),(4,21.5),(12,19),(17.5,9.5,C),(10.5,14.4),(4.6,14.6),(2,12.4,C)], PALE)],
          [[(0,16),(5,18.6),(11,16.8),(15.4,12)]], []),
 'tusk': ([([(-1.5,-5),(1.5,-5),(1.8,4.6),(-1.8,4.6)], DIM),
           ([(-2.6,3.6,C),(2.8,3.2,C),(4.6,12),(3.4,22),(-3.6,30.5,C),(-1.6,22),(-1.8,12)], LIGHT)],
          [[(-1.6,7.4),(.6,6.6),(3,7)],[(-1,10),(1.4,9.4),(3.6,9.8)]], []),
 'leaf': ([([(-1.1,-6),(1.1,-6),(1,4),(-1,4)], DARK), ([(-3.6,3.6),(3.6,3.6),(3,5.6),(-3,5.6)], DIM),
           ([(-1.8,5.4,C),(-4.9,15),(0,32,C),(4.9,15),(1.8,5.4,C)], PALE)],
          [[(0,7),(0,28)]], []),
 'fork': ([([(-1.2,-6),(1.2,-6),(1.2,5),(-1.2,5)], DARK),
           ([(-1.4,4.6,C),(-5.6,8),(-5.4,18),(-6.6,30,C),(-2.8,20),(-2.6,11.4),(0,8.8),(2.6,11.4),(2.8,20),(6.6,30,C),(5.4,18),(5.6,8),(1.4,4.6,C)], PALE)],
          [], []),
 'shear': ([([(-6.4,-5.4),(-2.4,-9.6),(2.6,-8.2),(2.4,-2.6),(-1.6,-1)], DIM),
           ([(-1.3,-3,C),(1.6,-3,C),(3.4,8,C),(5.2,33,C),(-2.6,12),(-2.6,6)], PALE)],
          [[(1,5),(2,14),(4.2,28)]], []),
 'glass': ([([(-1.5,-5),(1.5,-5),(1.5,4),(-1.5,4)], MID),
           ([(-3.4,4,C),(-5.6,12,C),(-2.4,17,C),(-3,25,C),(1.2,33,C),(5.8,20,C),(3,12,C),(4.6,5,C)], LIGHT)],
          [[(-1,5),(.8,14),(-.8,22),(1,31)],[(.8,14),(5,19)],[(-2.4,17),(.4,15)]], []),
}


def dagger(s, kind, x, y, ang, k=1.0, flip=1, tone=None, cast=.8, line=.55):
    """tone (0..1) darkens the steel."""
    layers, folds, lites = BLADES[kind]
    out = []
    for pts, t in layers:
        g = poly(pl(pts, x, y, ang, k, flip))
        if kind == 'karambit' and pts[0] == (-3.2, -6):
            g = g.difference(place(Point(0, -6.2).buffer(1.5), x, y, ang, k, flip))
        if kind == 'shear' and pts[0] == (-6.4, -5.4):
            g = g.difference(place(Point(-1.2, -5.6).buffer(2.1), x, y, ang, k, flip))
        s.shape(g, int(t*tone) if tone else t, sh=(1.1*k, .9*k), line=line, cast=cast, hatch=False)
        out.append(g)
    for f in folds: s.fold(pl(f, x, y, ang, k, flip), clip=out[-1], w=.4)
    for f in lites: s.lite(pl(f, x, y, ang, k, flip), clip=out[-1], w=.8)
    return out


def fist(s, x, y, ang=0, r=3.1, tone=PALE, flip=1):
    """Closed hand around a grip that runs along ang."""
    g = poly(pl([(-3.2,-2.6),(-3.4,2.4),(0,3.2),(3,2.4),(3.3,-2.4),(0,-3.3)], x, y, ang, r/3, flip))
    s.shape(g, tone, sh=(1.2, 1), cast=.6, line=.55)
    for q in (-1.3, .1, 1.4):
        s.fold(pl([(-.6, q), (3.6, q - .3)], x, y, ang, r/3, flip), clip=g, w=.34)
    return g


def shoe(s, x, y, d=1, k=1.0, tone=DARK, sole=PALE):
    p = lambda q: [(x + a*d*k, y + b*k, *r) for a, b, *r in q]
    s.shape(p([(-4.4,.2,C),(-4.6,4.6),(-3.2,7.4,C),(2.4,7.6,C),(4,5),(8.6,3.6),(10,1.6),(9.6,.2,C)]), tone, sh=(1, 1.2))
    s.shape(p([(-4.7,0,C),(-4.6,1.5),(2,1.3),(9.9,1.6),(9.9,0,C)]), sole, sh=None, line=.45, cast=0)
    s.fold(p([(1.6,6),(3.6,4.2)]), w=.4, tone=PALE); s.fold(p([(3,5.4),(5,3.6)]), w=.4, tone=PALE)


def boot(s, x, y, d=1, k=1.0, tone=DARK, h=13, cuff=None):
    p = lambda q: [(x + a*d*k, y + b*k, *r) for a, b, *r in q]
    s.shape(p([(-4.2,0,C),(-4.4,4),(-4.2,h,C),(4,h+.6,C),(3.4,6),(8,3.8),(9.6,1.6),(9.4,0,C)]), tone, sh=(1.3, 1.2))
    s.fold(p([(-3.8,5),(0,4.2),(3.4,5.6)])); s.fold(p([(-4.2,1.6),(2,1.4),(9.4,1.6)]))
    if cuff: s.shape(p([(-5,h-1.6),(-4.8,h+2.4),(4.8,h+3),(4.8,h-1)]), cuff, sh=(1, 1))


def bare(s, x, y, d=1, k=1.0, tone=PALE):
    p = lambda q: [(x + a*d*k, y + b*k, *r) for a, b, *r in q]
    g = s.shape(p([(-3.6,.2),(-3.4,4.4),(-2,7,C),(2,7,C),(4,4),(8.6,1.8),(8.4,0),(2,.3)]), tone, sh=(1, 1))
    for q in (5.2, 6.5, 7.6): s.fold(p([(q, 0), (q-.3, 1.7)]), w=.34)


def hair(cx, cy, rx, ry, tips):
    """Spiky mass. tips are (angle, extra length, sweep), listed around the head."""
    pts = []
    for i, (a, e, w) in enumerate(tips):
        b = tips[(i + 1) % len(tips)][0]
        if b < a: b += 360
        t = math.radians(a + w); m = math.radians((a + b)/2)
        pts.append((cx + (rx + e)*math.cos(t), cy + (ry + e)*math.sin(t), 'c'))
        pts.append((cx + rx*.98*math.cos(m), cy + ry*.98*math.sin(m), 'c'))
    q = []
    for i in range(0, len(pts), 2):        # belly each lock slightly
        a, b, c = pts[i], pts[i+1], pts[(i+2) % len(pts)]
        q += [a, ((a[0]*.5 + b[0]*.5) + (a[0]-cx)*.04, (a[1]*.5 + b[1]*.5) + (a[1]-cy)*.04), b,
              ((c[0]*.5 + b[0]*.5) - (c[0]-cx)*.03, (c[1]*.5 + b[1]*.5) - (c[1]-cy)*.03)]
    return poly(q)


def ground(s, x=0, w=30, y=0):
    e = poly([(x-w, y), (x, y+2.4), (x+w+4, y-.4), (x+4, y-3.4)])
    s.fill(e, 60, 70)
    k = -w
    while k < w: s.stroke([(x+k, y-1.8), (x+k+5, y+.8)], .22, tone=70, a=110, light=False); k += 2.6


def guide(s, head, r, foot=0):
    """Loose construction marks under the ink."""
    for i in range(2):
        s.stroke(spline([(head[0]+math.cos(t)*r*1.12, head[1]+math.sin(t)*r*1.12) for t in np.linspace(0, 5.9, 9)]), .22, tone=90, a=90, light=False, jit=.5)
    s.stroke([(head[0]+1, head[1]+r+9), (head[0]*.4, foot-5)], .2, tone=90, a=90, light=False, jit=.4)


def chain(s, pts, r=1.7, tone=MID):
    L = LineString(spline(pts, closed=False)); n = max(2, int(L.length/(r*1.75)))
    for i in range(n + 1):
        a = L.interpolate(i/n, normalized=True); b = L.interpolate(min(1, i/n + .02), normalized=True); c = L.interpolate(max(0, i/n - .02), normalized=True)
        ang = math.degrees(math.atan2(b.y - c.y, b.x - c.x))
        e = rotate(sscale(Point(a.x, a.y).buffer(1), r*1.25, r*(.85 if i % 2 else .42)), ang)
        if i % 2: e = e.difference(rotate(sscale(Point(a.x, a.y).buffer(1), r*.68, r*.34), ang))
        s.shape(e, tone, sh=None, line=.4, cast=.5, hatch=False)


def feathers(s, a, b, n, L, tone, spread=0, w=4.4, sag=2, rows=1):
    """A row of overlapping feathers hanging from a to b."""
    order = sorted(range(n), key=lambda i: -abs(i - (n-1)/2))
    for i in order:
        t = i/(n - 1); x = a[0]+(b[0]-a[0])*t; y = a[1]+(b[1]-a[1])*t - sag*4*t*(1-t)
        k = (t - .5)*2; ang = 180 + k*spread + s.rnd.uniform(-4, 4); l = L*s.rnd.uniform(.86, 1.12)
        g = s.shape(pl([(-w*.35,-2),(-w*.62,-0+l*.55),(-w*.2,l*.9),(w*.1,l,C),(w*.6,l*.6),(w*.35,-2)], x, y, ang), int(tone*s.rnd.uniform(.88, 1.1)), sh=(1.2,.8), line=.45, cast=.7, hatch=False)
        s.fold(pl([(0,0),(.2,l*.85)], x, y, ang), clip=g, w=.3)


def tag(img, n, name=''):
    from PIL import ImageDraw, ImageFont
    d = ImageDraw.Draw(img); B = '/usr/share/fonts/liberation/LiberationSans-Bold.ttf'
    try: f1, f2 = ImageFont.truetype(B, 34), ImageFont.truetype(B, 23)
    except OSError: f1 = f2 = ImageFont.load_default(28)
    x, y = 22, img.height - 48
    d.text((x, y), n, font=f1, fill=34); d.text((x + d.textlength(n, font=f1) + 12, y + 9), name, font=f2, fill=84)
    return img


def run(FIG, draw, OUT, names):
    import os
    from PIL import Image
    os.makedirs(OUT, exist_ok=True)
    for n in names or FIG:
        tag(Image.fromarray(compose(draw(n))), n, FIG[n][1].get('name', '')).save(os.path.join(OUT, n + '.png'), optimize=True)
