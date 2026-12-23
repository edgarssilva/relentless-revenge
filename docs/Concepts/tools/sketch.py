"""Small sketching kit for concept rounds: marker tones and ink on toned paper.

Units: the figure stands on y=0, x=0 is its middle, y goes up, about 100 units tall.
Light comes from the upper left. Everything is grayscale on purpose.
"""
import math, random
import numpy as np, skia
from scipy.ndimage import gaussian_filter, map_coordinates
from shapely.geometry import Polygon, MultiPolygon, LineString, Point
from shapely.affinity import translate, rotate, scale as sscale
from shapely.ops import unary_union

PAPER, INK, WHITE = 186, 24, 246
BLACK, DARK, DIM, MID, PALE, LIGHT = 40, 66, 96, 134, 206, 228


RED = 1000                                       # RED + brightness gives the one accent color
def rgb(t):
    """Gray for 0-255. Tones from 1000 up are the red accent at that brightness."""
    if t < RED: t = max(0, min(255, int(t))); return t, t, t
    k = max(0, min(255, t - RED)); return tuple(int(np.interp(k, (0, 60, 130, 200, 255), c)) for c in ((26, 104, 196, 238, 255), (6, 14, 30, 84, 214), (10, 24, 38, 72, 196)))

def shade(t, k): return RED + (t - RED)*k if t >= RED else t*k


def spline(pts, closed=True, step=9):
    """Smooth curve through pts. A third item 'c' makes that point a hard corner."""
    P = [(p[0], p[1]) for p in pts]
    C = [len(p) > 2 and p[2] == 'c' for p in pts]
    n = len(P)
    if closed and any(C):
        k = C.index(True); P, C = P[k:] + P[:k] + [P[k]], C[k:] + C[:k] + [True]
    elif closed:
        P, C = P + [P[0]], C + [False]
    out = []
    m = len(P)
    for i in range(m - 1):
        a, b = P[i], P[i + 1]
        if C[i]: p0 = a
        elif i > 0: p0 = P[i - 1]
        else: p0 = P[-2] if closed else a
        if C[i + 1]: p3 = b
        elif i + 2 < m: p3 = P[i + 2]
        else: p3 = P[1] if closed else b
        d = math.dist(a, b)
        d0, d1 = max(math.dist(p0, a), 1e-6), max(math.dist(b, p3), 1e-6)
        t1 = [(b[k] - p0[k]) / (d + d0) * d if p0 != a else (b[k] - a[k]) for k in (0, 1)]
        t2 = [(p3[k] - a[k]) / (d + d1) * d if p3 != b else (b[k] - a[k]) for k in (0, 1)]
        for s in range(step):
            t = s / step
            h1, h2 = 2*t**3 - 3*t**2 + 1, t**3 - 2*t**2 + t
            h3, h4 = -2*t**3 + 3*t**2, t**3 - t**2
            out.append(tuple(h1*a[k] + h2*t1[k] + h3*b[k] + h4*t2[k] for k in (0, 1)))
    if not closed: out.append(P[-1])
    return out


def tube(pts, step=8, cap=True):
    """Limb or cord. pts are (x, y, width) along the middle."""
    mid = spline([(p[0], p[1]) for p in pts], closed=False, step=step)
    ws = []
    for i in range(len(pts) - 1):
        for s in range(step):
            t = s / step; t = t*t*(3 - 2*t)
            ws.append(pts[i][2]*(1 - t) + pts[i + 1][2]*t)
    ws.append(pts[-1][2])
    L, R = [], []
    for i, (x, y) in enumerate(mid):
        a, b = mid[max(i - 1, 0)], mid[min(i + 1, len(mid) - 1)]
        d = math.hypot(b[0]-a[0], b[1]-a[1]) or 1
        nx, ny = -(b[1]-a[1])/d, (b[0]-a[0])/d
        w = ws[i]/2
        L.append((x + nx*w, y + ny*w)); R.append((x - nx*w, y - ny*w))
    p = Polygon(L + R[::-1]).buffer(0)
    if cap:
        p = unary_union([p, Point(mid[0]).buffer(ws[0]/2*.98), Point(mid[-1]).buffer(ws[-1]/2*.98)])
    return biggest(p)


def biggest(g):
    if g.is_empty: return g
    if hasattr(g, 'geoms'):
        g = [q for q in g.geoms if q.geom_type == 'Polygon']
        return max(g, key=lambda q: q.area) if g else Polygon()
    return g


def poly(pts):
    return biggest(Polygon(spline(pts)).buffer(0))


def ragged(a, b, n, depth, rnd):
    """Torn hem from a to b, hanging down the page by depth."""
    out = []
    for i in range(n):
        t0, t1 = i/n, (i + .55 + rnd.uniform(-.12, .12))/n
        x0, y0 = a[0] + (b[0]-a[0])*t0, a[1] + (b[1]-a[1])*t0
        x1, y1 = a[0] + (b[0]-a[0])*t1, a[1] + (b[1]-a[1])*t1
        if i: out.append((x0, y0 + depth*rnd.uniform(.1, .45), 'c'))
        else: out.append((x0, y0, 'c'))
        out.append((x1, y1 - depth*rnd.uniform(.55, 1.1), 'c'))
    out.append((b[0], b[1], 'c'))
    return out


class Sketch:
    def __init__(s, w, h, px=6.0, ground=60, cx=None, seed=1):
        s.W, s.H, s.px = w, h, px*2           # drawn at 2x, scaled down at the end
        s.cx = (w/2 if cx is None else cx)*2; s.gy = (h - ground)*2
        s.surf = skia.Surface(w*2, h*2); s.c = s.surf.getCanvas()
        s.c.clear(skia.Color(0, 0, 0, 0))
        s.rnd = random.Random(seed); s.nr = np.random.default_rng(seed)
        s.sil = []; s.cast = True; s.seed = seed; s.lw = 1.0

    # ---- plumbing
    def XY(s, p): return s.cx + p[0]*s.px, s.gy - p[1]*s.px

    def path(s, g):
        path = skia.Path(); path.setFillType(skia.PathFillType.kEvenOdd)
        gs = getattr(g, 'geoms', [g])
        for q in gs:
            if q.geom_type != 'Polygon' or q.is_empty: continue
            for ring in [q.exterior, *q.interiors]:
                pts = [s.XY(p) for p in ring.coords]
                path.addPoly([skia.Point(*p) for p in pts], True)
        return path

    def fill(s, g, tone, a=255):
        if g.is_empty: return
        s.c.drawPath(s.path(g), skia.Paint(AntiAlias=True, Color=skia.Color(*rgb(tone), a)))

    def noise(s, n, scale):
        k = max(2, int(n/scale) + 3)
        return np.interp(np.linspace(0, k - 1, n), np.arange(k), s.nr.normal(0, 1, k))

    def stroke(s, pts, w=.55, tone=INK, a=255, taper=False, light=True, jit=.12, clip=None):
        """Pen line whose weight grows on the shadow side."""
        if len(pts) < 2: return
        L = LineString(pts); n = max(3, int(L.length/.7))
        q = [L.interpolate(i/(n - 1), normalized=True).coords[0] for i in range(n)]
        jx, jy, jw = s.noise(n, 12)*jit, s.noise(n, 12)*jit, s.noise(n, 7)
        if clip is not None and not clip.is_empty:
            s.c.save(); s.c.clipPath(s.path(clip), True)
        paint = skia.Paint(AntiAlias=True, Color=skia.Color(*rgb(tone), a), Style=skia.Paint.kStroke_Style, StrokeCap=skia.Paint.kRound_Cap)
        if a < 255: s.c.saveLayerAlpha(None, a); paint.setAlpha(255)
        for i in range(n - 1):
            (x0, y0), (x1, y1) = q[i], q[i + 1]
            d = math.hypot(x1-x0, y1-y0) or 1
            k = 1.0
            if light: k = .62 + .75*max(0, s.ori*((y1-y0)/d*.75 + -(x1-x0)/d*-.65)) if False else 1.0
            ww = w*(1 + .16*jw[i])
            if taper:
                t = i/(n - 1); ww *= max(.12, math.sin(math.pi*min(1, .12 + t*.88))) if taper is True else max(.1, 1 - t)
            if light and hasattr(s, '_nrm'):
                nx, ny = s._nrm(i, q); ww *= .6 + .8*max(0, nx*.6 - ny*.8)
            paint.setStrokeWidth(max(.6, ww*s.px*s.lw))
            a0 = s.XY((x0 + jx[i], y0 + jy[i])); a1 = s.XY((x1 + jx[i+1], y1 + jy[i+1]))
            s.c.drawLine(*a0, *a1, paint)
        if a < 255: s.c.restore()
        if clip is not None and not clip.is_empty: s.c.restore()

    def outline(s, g, w=.62):
        for q in getattr(g, 'geoms', [g]):
            if q.geom_type != 'Polygon': continue
            ring = q.exterior; ccw = ring.is_ccw; pts = list(ring.coords)
            def nrm(i, r):
                (x0, y0), (x1, y1) = r[i], r[min(i + 1, len(r) - 1)]
                d = math.hypot(x1-x0, y1-y0) or 1
                nx, ny = (y1-y0)/d, -(x1-x0)/d
                return (nx, ny) if ccw else (-nx, -ny)
            s._nrm = nrm; s.stroke(pts, w); del s._nrm
            s.stroke(pts, w*.4, a=95, light=False, jit=.42)   # second, searching line

    # ---- what a drawing is made of
    def shape(s, g, tone, sh=(2.2, 1.6), line=.62, dark=None, hatch=True, cast=1.0, sil=True):
        """Fill, form shadow, cast shadow on whatever is already there, ink."""
        if not hasattr(g, 'exterior'):
            g = poly(g) if isinstance(g, list) else biggest(g)
        if g.is_empty: return g
        if cast and s.sil:
            below = unary_union(s.sil[-14:])
            s.fill(translate(g, 1.5*cast, -1.9*cast).intersection(below), 10, 95)
        s.fill(g, tone)
        if sh:
            sd = g.difference(translate(g, -sh[0], sh[1])).buffer(-.12).buffer(.12)
            d = dark if dark is not None else int(shade(tone, .62))
            s.fill(sd, d, 235)
            if hatch and tone > 60:
                x0, y0, x1, y1 = g.bounds
                ring = g.difference(translate(g, -sh[0]*2.1, sh[1]*2.1))
                k = x0 - (y1 - y0)
                while k < x1:
                    s.stroke([(k, y0), (k + (y1-y0), y1)], .2, tone=max(RED if d >= RED else 0, d - 20), a=130, light=False, clip=ring)
                    k += 1.5
        if line: s.outline(g, line)
        if sil: s.sil.append(g)
        return g

    def tube(s, pts, tone, **k): return s.shape(tube(pts), tone, **k)

    def fold(s, pts, clip=None, w=.42, tone=INK, a=215):
        s.stroke(spline(pts, closed=False), w, tone=tone, a=a, taper=True, light=False, clip=clip)

    def lite(s, pts, clip=None, w=.7, tone=WHITE, a=220):
        s.stroke(spline(pts, closed=False), w, tone=tone, a=a, taper=True, light=False, clip=clip)

    def wraps(s, g, a, b, n, slant=.35, w=.36):
        """Bandage lines across a limb running a -> b."""
        ux, uy = b[0]-a[0], b[1]-a[1]; L = math.hypot(ux, uy); ux, uy = ux/L, uy/L
        for i in range(n):
            t = (i + .5)/n*L; c = (a[0]+ux*t, a[1]+uy*t); k = slant*(1 if i % 3 else -1.2)
            s.fold([(c[0]-uy*9 + ux*9*k, c[1]+ux*9 + uy*9*k), c, (c[0]+uy*9 - ux*9*k, c[1]-ux*9 - uy*9*k)], clip=g, w=w)

    def eye(s, x, y, w=4.2, h=1.5, tilt=18, trail=0, flip=1):
        """Slanted light in a dark face, with an optional tail of light."""
        e = Polygon(spline([(-w/2, -.1, 'c'), (0, h*.62), (w/2, h*.5, 'c'), (w*.1, -h*.55)]))
        e = translate(rotate(sscale(e, flip, 1, origin=(0, 0)), tilt*flip, origin=(0, 0)), x, y)
        s.fill(e.buffer(.9), WHITE, 60); s.fill(e, 255)
        if trail:
            a = (x + flip*w*.4, y + h*.35)
            s.stroke(spline([a, (a[0]+flip*trail*.4, a[1]+trail*.1), (a[0]+flip*trail*.7, a[1]+trail*.42), (a[0]+flip*trail, a[1]+trail*.38)], closed=False), 1.05, tone=255, taper='out', light=False)
        return e

    def bolt(s, pts, w=1.0, fork=True):
        """White lightning with an ink edge, so it holds on toned paper."""
        q = [pts[0]]
        for a, b in zip(pts, pts[1:]):
            d = math.dist(a, b); m = max(2, int(d/4.2)); nx, ny = -(b[1]-a[1])/d, (b[0]-a[0])/d
            for i in range(1, m + 1):
                j = 0 if i == m else s.rnd.uniform(.9, 1.7)*(1 if i % 2 else -1)
                q.append((a[0]+(b[0]-a[0])*i/m + nx*j, a[1]+(b[1]-a[1])*i/m + ny*j))
        rays = [q]
        if fork and len(q) > 4:
            for i in range(2, len(q) - 1, 3):
                dx, dy = q[i][0]-q[i-1][0], q[i][1]-q[i-1][1]
                f = s.rnd.choice((-1, 1)); rays.append([q[i], (q[i][0]+dx*.7 - dy*.7*f, q[i][1]+dy*.7 + dx*.7*f), (q[i][0]+dx*1.7 - dy*.5*f, q[i][1]+dy*1.7 + dx*.5*f)])
        for r in rays: s.stroke(r, w*2.0, tone=INK, light=False, taper='out', jit=0)
        for r in rays: s.stroke(r, w, tone=255, light=False, taper='out', jit=0)

    # ---- output
    def image(s):
        a = s.surf.makeImageSnapshot().toarray().astype(np.float32)   # BGRA
        h, w = a.shape[:2]
        k = s.nr.normal(0, 1, (2, h//24 + 2, w//24 + 2)); yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
        d = [gaussian_filter(np.kron(q, np.ones((24, 24)))[:h, :w], 16) for q in k]
        d = [q/(q.std() + 1e-6)*1.7 for q in d]                        # hand wobble
        prem = a.copy(); prem[..., :3] *= a[..., 3:]/255
        out = np.stack([map_coordinates(prem[..., i], [yy + d[0], xx + d[1]], order=1, mode='constant') for i in (0, 3)], -1)
        out = out[:h//2*2, :w//2*2].reshape(h//2, 2, w//2, 2, 2).mean((1, 3))
        return out[..., 0], out[..., 1]/255                           # premultiplied tone, alpha

    def image_rgb(s):
        a = s.surf.makeImageSnapshot().toarray().astype(np.float32); h, w = a.shape[:2]
        k = s.nr.normal(0, 1, (2, h//24 + 2, w//24 + 2)); yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
        d = [gaussian_filter(np.kron(q, np.ones((24, 24)))[:h, :w], 16) for q in k]; d = [q/(q.std() + 1e-6)*1.4 for q in d]
        a[..., :3] *= a[..., 3:]/255
        out = np.stack([map_coordinates(a[..., i], [yy + d[0], xx + d[1]], order=1, mode='constant') for i in (2, 1, 0, 3)], -1)
        out = out[:h//2*2, :w//2*2].reshape(h//2, 2, w//2, 2, 4).mean((1, 3))
        return out[..., :3], out[..., 3]/255

    def silhouette(s):
        return s.image()[1]


def paper(w, h, seed=5, tone=PAPER):
    r = np.random.default_rng(seed)
    g = gaussian_filter(r.normal(0, 1, (h, w)), .8)*5 + gaussian_filter(r.normal(0, 1, (h, w)), 14)*22
    return np.clip(tone + g, 0, 255)


def compose(sk, bg=None):
    """Put a sketch on toned paper, with the grain showing through the marker."""
    L, A = sk.image(); h, w = L.shape
    bg = paper(w, h, sk.seed) if bg is None else bg
    r = np.random.default_rng(sk.seed + 9)
    g = gaussian_filter(r.normal(0, 1, (h, w)), .7)*7*A
    return np.clip(bg*(1 - A) + L + g, 0, 255).astype(np.uint8)


def compose_rgb(sk):
    """Same as compose, keeping the red accent."""
    C, A = sk.image_rgb(); h, w = A.shape; bg = paper(w, h, sk.seed); r = np.random.default_rng(sk.seed + 9)
    g = gaussian_filter(r.normal(0, 1, (h, w)), .7)*6*A
    return np.clip((bg*(1 - A) + g)[..., None] + C, 0, 255).astype(np.uint8)
