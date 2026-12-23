"""Round 02 additions: posed limbs, layered hair, coats, new blades, and a pixel version of any drawing."""
from parts import *

BLADES['gale'] = ([([(-1.2,-6),(1.2,-6),(1.1,4),(-1.1,4)], DARK), ([(-2,-7.6),(2,-7.6),(1.5,-5.4),(-1.5,-5.4)], PALE), ([(-3.6,3.6,C),(4.4,4.6,C),(3,6.6),(-3,6.2,C)], DIM),
                   ([(-2.6,6.2,C),(-4.4,14),(-3.6,24),(1.4,33),(9,39,C),(6,30),(5,22),(4.6,14),(2.6,6.4,C)], LIGHT)],
                  [[(-.4,8),(-1,18),(1.4,27),(6,35)]], [[(3.2,9),(3.8,19),(5,28)]])
BLADES['thorn'] = ([([(-1.3,-7),(1.3,-7),(1.2,4),(-1.2,4)], BLACK), ([(-1.6,-7),(1.6,-7),(0,-10.5,C)], DIM), ([(-7,9,C),(-3,3.4),(3,3.2),(7.4,0,C),(4.6,7),(-2,7.6,C)], DIM),
                    ([(-2.8,7,C),(-4.6,11,C),(-7.4,12,C),(-4.6,16,C),(-5,20,C),(-8,22,C),(-4.4,26,C),(-1.4,33),(8,41,C),(6.4,31),(6.8,25,C),(5,18),(5.6,12,C),(2.8,7,C)], DARK),
                    ([(1.4,7.2,C),(3,14),(3.4,24),(8,41,C),(6.4,31),(6.8,25,C),(5,18),(5.6,12,C),(2.8,7,C)], RED+118),
                    ([(-1,8.6,C),(-2.2,14,C),(-.6,17,C),(-1.8,23,C),(1.6,33,C),(1,23,C),(1.6,17,C),(.6,14,C),(1,8.6,C)], RED+215)], [], [])


def limb(s, pts, tone, **k):
    """pts: joints as (x, y, width). Smooth muscle between them."""
    return s.shape(tube(pts, step=10), tone, **k)


def lock(a, m, b, w):
    """One lock of hair or strip of cloth: root a, bend m, sharp tip b."""
    n = 14; P = [((1-t)**2*a[0] + 2*t*(1-t)*m[0] + t*t*b[0], (1-t)**2*a[1] + 2*t*(1-t)*m[1] + t*t*b[1]) for t in (i/n for i in range(n + 1))]
    L, R = [], []
    for i, (x, y) in enumerate(P):
        p, q = P[max(0, i-1)], P[min(n, i+1)]; d = math.dist(p, q) or 1; nx, ny = -(q[1]-p[1])/d, (q[0]-p[0])/d
        t = i/n; k = w/2*(1 - t**1.7)*(.82 + .5*math.sin(math.pi*min(1, t*1.25))); L.append((x + nx*k, y + ny*k)); R.append((x - nx*k, y - ny*k))
    return biggest(Polygon(L + R[::-1]).buffer(0))


def locks(s, rows, tone, line=.5, **k):
    for a, m, b, w in rows:
        g = s.shape(lock(a, m, b, w), tone, sh=(1.1, .9), line=line, cast=.5, hatch=False, **k)
        s.fold([(a[0]*.6+m[0]*.4, a[1]*.6+m[1]*.4), m, (m[0]*.35+b[0]*.65, m[1]*.35+b[1]*.65)], clip=g, w=.26, a=150)


def foot(s, x, y, ang=0, d=1, k=1.0, tone=DARK, cuff=None, h=11):
    """Soft pointed boot. (x, y) is the ankle, the toe points to d."""
    q = lambda P: pl([(a*d, b, *r) for a, b, *r in P], x, y, ang, k)
    s.shape(q([(-3.4,-6,C),(-3.8,-2),(-3.6,h-6,C),(3.6,h-5.6,C),(3.2,0),(6.6,-2.8),(10.4,-5),(10.6,-6.2,C)]), tone, sh=(1, 1.1))
    s.fold(q([(-3.4,1.4),(0,.4),(3.4,1.8)]), w=.32); s.fold(q([(-3.7,-3.6),(2,-3.4),(9,-5)]), w=.32)
    if cuff: s.shape(q([(-4.4,h-8),(-4.2,h-4.6),(4.2,h-4),(4.4,h-7.6)]), cuff, sh=(.8, .8), line=.45)


def face(s, x, y, k=1.0, tone=PALE, eye=True, dark=False, other=True, trail=0, mouth=True, red=False):
    """Three-quarter anime face looking right. (x, y) is the middle of the head."""
    q = lambda P: [(x + a*k, y + b*k, *r) for a, b, *r in P]
    f = s.shape(q([(-8,6),(-8,-1),(-5.4,-6.4),(1.6,-11,C),(4.4,-10.4),(8.6,-4.6),(9.2,2),(8,8),(0,10)]), 30 if dark else tone, sh=None if dark else (2.4, 1))
    if other: s.shape(q([(-5.6,1.4,C),(-2.6,1.8),(.2,.2,C),(-2.6,-.7)]), 26, sh=None, line=.3, cast=0, sil=False)
    if eye: s.eye(x + 5.2*k, y + .2*k, 5*k, 2*k, 14, trail=trail)
    if not dark:
        s.fold(q([(-6,4),(-.8,2.4)]), w=.7); s.fold(q([(3,2.6),(8,4.6)]), w=.7); s.fold(q([(3.2,-1),(4.2,-3.8),(3,-4.2)]), w=.34)
        if mouth: s.fold(q([(1,-7),(3.4,-7.2),(5,-6.6)]), w=.42)
    return f


def glow(s, x, y, w=5, h=2, tilt=14, trail=0, tone=RED+225, flip=1):
    """Lit eye with a tail of light."""
    e = Polygon(spline([(-w/2,-.1,'c'), (0,h*.62), (w/2,h*.5,'c'), (w*.1,-h*.55)])); e = translate(rotate(sscale(e, flip, 1, origin=(0,0)), tilt*flip, origin=(0,0)), x, y)
    s.fill(e.buffer(.75), 26, 235); s.fill(e.buffer(1.3), tone, 60); s.fill(e, tone)
    if trail:
        a = (x + flip*w*.35, y + h*.3); s.fill(lock(a, (a[0]+flip*trail*.55, a[1]+trail*.02), (a[0]+flip*trail, a[1]+trail*.42), h*1.15), tone)


def cloth(s, a, b, c, d, tone, n=4, depth=8, bulge=2, folds=2, **k):
    """Hanging panel: a-b is the top edge, d-c the torn hem below it (a above d, b above c)."""
    ux, uy = c[0]-d[0], c[1]-d[1]; L = math.hypot(ux, uy); ux, uy = ux/L, uy/L; out = (uy, -ux) if ((d[0]-a[0])*uy - (d[1]-a[1])*ux) > 0 else (-uy, ux)
    H = [(d[0], d[1], C)]
    for i in range(n):
        t = (i + s.rnd.uniform(.35, .65))/n; e = depth*s.rnd.uniform(.5, 1.1); H.append((d[0]+(c[0]-d[0])*t + out[0]*e, d[1]+(c[1]-d[1])*t + out[1]*e, C))
        t = (i + 1)/n; e = 0 if i == n-1 else -depth*s.rnd.uniform(0, .5); H.append((d[0]+(c[0]-d[0])*t + out[0]*e, d[1]+(c[1]-d[1])*t + out[1]*e, C))
    mid = lambda p, q, w: ((p[0]+q[0])/2 + w*bulge*uy*0 - w*bulge*ux, (p[1]+q[1])/2 - w*bulge*uy)
    g = s.shape([(*a, C), mid(a, d, 1)] + H + [mid(c, b, -1), (*b, C)], tone, sh=(2.6, 1.4), **k)
    for i in range(folds):
        t = (i + 1)/(folds + 1); p = (a[0]+(b[0]-a[0])*t, a[1]+(b[1]-a[1])*t); q = (d[0]+(c[0]-d[0])*t, d[1]+(c[1]-d[1])*t); s.fold([(p[0]*.85+q[0]*.15, p[1]*.85+q[1]*.15), ((p[0]+q[0])/2+1, (p[1]+q[1])/2), (q[0]*.95+p[0]*.05, q[1]*.95+p[1]*.05)], clip=g, w=.5)
    return g


def furry(s, pts, tone, size=5, lean=(-.35, -1), sh=(3, 2), every=4.2, **k):
    """Pelt: the outline of pts broken into tufts that lean one way."""
    ring = poly(pts).exterior; n = max(6, int(ring.length/every)); ctr = poly(pts).centroid; P = []
    for i in range(n):
        a = ring.interpolate((i)/n, normalized=True); m = ring.interpolate((i + .5)/n, normalized=True); d = math.dist((m.x, m.y), (ctr.x, ctr.y)) or 1
        ox, oy = (m.x-ctr.x)/d, (m.y-ctr.y)/d; e = size*s.rnd.uniform(.6, 1.2); P += [(a.x, a.y, C), (m.x + (ox*.7 + lean[0])*e, m.y + (oy*.7 + lean[1]*.7)*e, C)]
    g = s.shape(P, tone, sh=sh, **k); x0, y0, x1, y1 = g.bounds
    for _ in range(int(g.area/60)):
        x, y = s.rnd.uniform(x0, x1), s.rnd.uniform(y0, y1)
        if g.buffer(-3).contains(Point(x, y)): s.fold([(x, y), (x + lean[0]*1.2 + .5, y - 1.8), (x + lean[0]*3.4, y - 3.6)], clip=g, w=.45)
    return g


def ribbon(s, pts, w, tone, **k):
    """Flat strip with a cut end."""
    g = tube([(*p, w) for p in pts], cap=False); g = s.shape(g, tone, sh=(.9, .8), line=.5, hatch=False, **k); s.fold([((a[0]+b[0])/2, (a[1]+b[1])/2) for a, b in zip(pts, pts[1:])], clip=g, w=.28); return g


def arc(s, x, y, r0, r1, a0, a1, tone, a=255, line=0):
    """Tapered crescent, for slashes."""
    n = 28; A = [math.radians(a0 + (a1-a0)*i/n) for i in range(n + 1)]
    o = [(x + r1*math.cos(t), y + r1*math.sin(t)) for t in A]
    i = [(x + (r1 - (r1-r0)*math.sin(math.pi*k/n)**.8)*math.cos(t), y + (r1 - (r1-r0)*math.sin(math.pi*k/n)**.8)*math.sin(t)) for k, t in enumerate(A)]
    g = biggest(Polygon(o + i[::-1]).buffer(0)); s.fill(g, tone, a)
    if line: s.outline(g, line)
    return g


class Pixel(Sketch):
    """Draws the same character with flat, unsmoothed shapes a few dozen pixels tall."""
    def __init__(s, w, h, scale, cx, gy, seed=1):
        super().__init__(w, h, px=scale/2, ground=0, seed=seed)
        s.surf = skia.Surface(w, h); s.c = s.surf.getCanvas(); s.c.clear(skia.Color(0, 0, 0, 0)); s.px = scale; s.cx, s.gy = cx, h - gy

    def fill(s, g, tone, a=255):
        if a < 200 or g.is_empty: return
        s.c.drawPath(s.path(g), skia.Paint(AntiAlias=False, Color=skia.Color(*rgb(tone), 255)))

    def shape(s, g, tone, sh=(2.2, 1.6), line=.62, dark=None, hatch=True, cast=1.0, sil=True):
        if not hasattr(g, 'exterior'): g = poly(g) if isinstance(g, list) else biggest(g)
        if g.is_empty: return g
        if line and sil: s.fill(g.buffer(.55/s.px), shade(tone, .45))        # a darker rim keeps layers apart
        s.fill(g, tone)
        if sh: s.fill(g.difference(translate(g, -sh[0]*1.5, sh[1]*1.5)), shade(tone, .66) if dark is None else dark)
        if sil: s.sil.append(g)
        return g

    def stroke(s, pts, w=.55, tone=INK, a=255, **k):
        if w < .55 or len(pts) < 2 or a < 130 or tone == INK: return
        p = skia.Path(); p.moveTo(*s.XY(pts[0])); [p.lineTo(*s.XY(q)) for q in pts[1:]]
        c = k.get('clip')
        if c is not None and not c.is_empty: s.c.save(); s.c.clipPath(s.path(c), False)
        s.c.drawPath(p, skia.Paint(AntiAlias=False, Color=skia.Color(*rgb(tone), 255), Style=skia.Paint.kStroke_Style, StrokeWidth=max(1, w*s.px*1.1)))
        if c is not None and not c.is_empty: s.c.restore()

    def outline(s, *a, **k): pass

    def wraps(s, g, a, b, n, slant=.35, w=.36):
        ux, uy = b[0]-a[0], b[1]-a[1]; L = math.hypot(ux, uy); ux, uy = ux/L, uy/L; m = max(2, min(n, int(L*s.px/3.4)))
        for i in range(m):
            t = (i + .5)/m*L; c = (a[0]+ux*t, a[1]+uy*t); s.stroke([(c[0]-uy*12 + ux*2.4, c[1]+ux*12 + uy*2.4), (c[0]+uy*12 - ux*2.4, c[1]-ux*12 - uy*2.4)], .9, tone=126, clip=g)

    def array(s, rim=(18, 18, 24)):
        a = s.surf.makeImageSnapshot().toarray(); c = a[..., [2, 1, 0]].copy(); m = a[..., 3] > 127
        lv = np.array([18, 34, 52, 74, 98, 126, 160, 200, 230, 252]); gray = (abs(c[..., 0].astype(int) - c[..., 1]) < 8)
        q = lv[np.abs(c[..., :1].astype(int) - lv).argmin(-1)]; c[gray] = np.clip(q[gray][:, None]*np.array([.94, .97, 1.06]), 0, 255)
        out = np.zeros((*m.shape, 4), np.uint8); out[..., :3][m] = c[m]; out[..., 3][m] = 255
        e = np.zeros_like(m); e[1:] |= m[:-1]; e[:-1] |= m[1:]; e[:, 1:] |= m[:, :-1]; e[:, :-1] |= m[:, 1:]; e &= ~m
        out[e] = (*rim, 255); return out
