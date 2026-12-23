"""Revenge 02: the liked W2 drawing without the crown, with one effect idea at a time laid over it. Krea 2 then inks over the rough effects.

    uv run -q --with pillow --with numpy python revenge_10.py out_dir guide [Y1 ...]            rough effects only
    uv run -q --with pillow --with numpy python revenge_10.py out_dir 0.3 [Y1 ...]              inked, needs serve.sh
"""
import base64, io, json, os, random, sys, time, urllib.request
import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter
from sketch_round_09 import P as ROUND9

HERE = os.path.dirname(os.path.abspath(__file__)); W2 = os.path.join(HERE, '../../Media/Hood 01/W2.png')
K, W, H = 2, 896, 1152
CORE, ICE, DEEP, INK = (232, 246, 255), (166, 214, 250), (70, 120, 190), (3, 3, 6)

def plain():
    """W2 with the crown painted out in the cloak's own gray."""
    im = Image.open(W2).convert('RGB'); a = np.asarray(im).astype(int); box = np.zeros((H, W), bool); box[376:572, 548:812] = True
    crown = box & (a.min(-1) > 148) & (a.max(-1) - a.min(-1) < 14); m = Image.fromarray((crown * 255).astype('uint8')).filter(ImageFilter.MinFilter(3)).filter(ImageFilter.MaxFilter(23))
    m = ImageChops.multiply(m, Image.fromarray((box * 255).astype('uint8'))); page = Image.fromarray(((a.max(-1) < 48) & (a.min(-1) > 20)).astype('uint8') * 255).filter(ImageFilter.MinFilter(9)).filter(ImageFilter.MaxFilter(13))
    m = ImageChops.subtract(m, page); gray = np.median(a[box & (a.min(-1) > 100) & (a.min(-1) < 145)], 0); n = np.asarray(Image.fromarray(np.random.default_rng(3).integers(0, 255, (H // 24, W // 24), 'uint8')).resize((W, H), Image.BICUBIC)).astype(float) / 255 - .5
    tex = Image.fromarray(np.clip(gray + n[..., None] * 14, 0, 255).astype('uint8')); im.paste(tex, (0, 0), m.filter(ImageFilter.GaussianBlur(1.2)))
    scrap = Image.new('L', (W, H), 0); ImageDraw.Draw(scrap).rectangle((768, 508, 858, 546), fill=255); im.paste(tex, (0, 0), scrap.filter(ImageFilter.GaussianBlur(3)))      # last bit of its frame
    d = ImageDraw.Draw(im)
    for l in ([(560, 470), (620, 498), (690, 520), (780, 528)], [(585, 430), (650, 452), (742, 462)]): d.line(l, fill=(52, 52, 54), width=3, joint='curve')   # two folds where the crown was
    return im

def figure(im):
    a = np.asarray(im).astype(int); on = (a.max(-1) < 16) | (a.max(-1) > 48); return Image.fromarray((on * 255).astype('uint8')).filter(ImageFilter.MedianFilter(5)).filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.MinFilter(5))

def curve(p, n=14):
    """Smooth line through the points."""
    p = [p[0], *p, p[-1]]; out = []
    for a, b, c, d in zip(p, p[1:], p[2:], p[3:]):
        for i in range(n): t = i / n; out.append(tuple(.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t ** 3) for k in (0, 1)))
    return out + [p[-2]]

class Layer:
    """Effects on their own sheet, so they can glow and pass in front of him or behind him."""
    def __init__(s): s.im = Image.new('RGBA', (W * K, H * K), (0, 0, 0, 0)); s.d = ImageDraw.Draw(s.im); s.glow = Image.new('L', (W * K, H * K), 0); s.g = ImageDraw.Draw(s.glow)
    def poly(s, p, fill, glow=0):
        q = [(x * K, y * K) for x, y in p]; s.d.polygon(q, fill=fill)
        if glow: s.g.polygon(q, fill=glow)
    def taper(s, p, w0, w1, fill, glow=0):
        n = len(p) - 1; L, R = [], []
        for i, (x, y) in enumerate(p):
            a, b = p[max(0, i - 1)], p[min(n, i + 1)]; dx, dy = b[0] - a[0], b[1] - a[1]; q = max(1e-6, (dx * dx + dy * dy) ** .5); w = (w0 + (w1 - w0) * i / n) / 2; L.append((x - dy / q * w, y + dx / q * w)); R.append((x + dy / q * w, y - dx / q * w))
        s.poly(L + R[::-1], fill, glow)
    def bolt(s, p, w, seed, rough=.26, twig=2):
        r = random.Random(seed); pts = [p[0]]
        for a, b in zip(p, p[1:]):
            L = ((a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2) ** .5; n = max(1, round(L / 46)); nx, ny = (a[1] - b[1]) / L, (b[0] - a[0]) / L
            for i in range(1, n + 1): t = i / n; o = 0 if i == n else r.uniform(-1, 1) * 46 * rough * 2; pts.append((a[0] + (b[0] - a[0]) * t + nx * o, a[1] + (b[1] - a[1]) * t + ny * o))
        for _ in range(twig):
            i = r.randrange(1, max(2, len(pts) - 1)); x, y = pts[i]; an = r.uniform(-1.1, 1.1); dx, dy = pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]; q = max(1, (dx * dx + dy * dy) ** .5); l = r.uniform(34, 70)
            s.taper([(x, y), (x + dx / q * l * .5 + an * 16, y + dy / q * l * .5 - an * 16), (x + dx / q * l + an * 6, y + dy / q * l - an * 30)], w * .6, 1, ICE, 150)
        s.taper(pts, w * 1.5, w * .5, ICE, 220); s.taper(pts, w * .7, w * .2, CORE)
    def ribbon(s, p, w0, w1, edge=5):
        """A torn strip of black cloth: ragged sides, split end, light along the edge."""
        c = curve(p, 9); n = len(c) - 1; r = random.Random(int(sum(c[3]) + w0)); L, R = [], []
        for i, (x, y) in enumerate(c):
            a, b = c[max(0, i - 1)], c[min(n, i + 1)]; dx, dy = b[0] - a[0], b[1] - a[1]; q = max(1e-6, (dx * dx + dy * dy) ** .5); w = (w0 + (w1 - w0) * (i / n) ** 1.4) / 2; j = lambda: w * r.uniform(.72, 1.25) + (w * r.uniform(.5, 1.1) if r.random() < .16 and 3 < i < n - 2 else 0)
            L.append((x - dy / q * j(), y + dx / q * j())); R.append((x + dy / q * j(), y - dx / q * j()))
        (x, y), (u, v) = c[-1], c[-4]; dx, dy = x - u, y - v; q = max(1, (dx * dx + dy * dy) ** .5); dx, dy = dx / q, dy / q; e = w0 * 1.1
        tip = [(x + dx * e * 1.5 - dy * w1, y + dy * e * 1.5 + dx * w1), (x + dx * e * .2, y + dy * e * .2), (x + dx * e * .9 + dy * w1 * 1.6, y + dy * e * .9 - dx * w1 * 1.6)]
        shape = L + tip + R[::-1]; big = [(px * K, py * K) for px, py in shape]
        s.d.line(big + big[:1], fill=ICE, width=edge * 2 * K, joint='curve'); s.g.line(big + big[:1], fill=235, width=edge * 2 * K, joint='curve'); s.d.polygon(big, fill=INK)
        for i in range(4, n - 5, 6): t = c[i:i + 5]; s.taper(t, 3, 1, DEEP)            # a fold of light in the cloth
    def over(s, im, clip=None, soft=(5, 22), power=(.9, .75)):
        small = lambda x: x.resize((W, H), Image.LANCZOS); a = np.asarray(im).astype(float); g = small(s.glow)
        for b, k in zip(soft, power): a += np.asarray(g.filter(ImageFilter.GaussianBlur(b))).astype(float)[..., None] / 255 * np.array([84, 150, 214]) * k * (1 if clip is None else np.asarray(clip).astype(float)[..., None] / 255)
        out = Image.fromarray(np.clip(a, 0, 255).astype('uint8')); m = small(s.im); al = m.getchannel('A'); al = al if clip is None else ImageChops.multiply(al, clip); out.paste(m.convert('RGB'), (0, 0), al); return out

def eyes(l):
    l.poly([(326, 566), (338, 541), (372, 512), (398, 506), (430, 462), (424, 500), (486, 452), (462, 498), (520, 484), (452, 528), (470, 536), (404, 556), (372, 572), (350, 576)], ICE, 255); l.poly([(332, 563), (344, 546), (376, 524), (404, 514), (398, 530), (436, 514), (404, 540), (368, 562), (348, 570)], CORE)
    l.poly([(276, 572), (262, 540), (236, 512), (214, 506), (226, 494), (196, 462), (240, 488), (246, 470), (268, 512), (284, 552)], ICE, 255); l.poly([(273, 565), (263, 540), (244, 518), (240, 502), (262, 522), (278, 554)], CORE)
def ribbons(back):
    back.ribbon([(640, 470), (760, 330), (820, 200), (770, 90), (660, 70)], 46, 5); back.ribbon([(690, 560), (830, 640), (872, 790), (800, 900), (720, 930)], 44, 5); back.ribbon([(600, 440), (640, 260), (700, 180), (690, 120)], 30, 4)
    back.ribbon([(420, 640), (250, 700), (120, 640), (60, 500), (110, 390)], 40, 4); back.ribbon([(520, 900), (640, 1010), (780, 1040), (850, 1000)], 30, 4)
def arcs(back, front):
    front.bolt([(300, 690), (210, 632), (120, 640), (36, 560)], 13, 3); front.bolt([(520, 660), (610, 640), (690, 740), (640, 850)], 14, 8); front.bolt([(480, 890), (400, 950), (330, 940), (220, 1040)], 13, 11); front.bolt([(250, 420), (150, 380), (110, 300), (170, 240)], 12, 21)
    front.bolt([(500, 540), (610, 520), (700, 440), (800, 470)], 12, 5); back.bolt([(620, 960), (740, 1000), (760, 1090)], 11, 9)
def bands(l):
    """Dark bands of stolen power wound around skin and wraps, each with a lit edge."""
    for p, w in (([(534, 690), (560, 684), (590, 668)], 11), ([(548, 716), (580, 712), (606, 694)], 11), ([(566, 744), (596, 740), (616, 726)], 10), ([(582, 772), (606, 770), (622, 758)], 9), ([(572, 806), (606, 806), (638, 794)], 9),
                 ([(334, 716), (400, 726), (492, 700)], 12), ([(356, 744), (430, 754), (500, 736)], 12), ([(470, 896), (506, 894), (534, 872)], 12), ([(494, 924), (532, 918), (556, 896)], 11), ([(524, 952), (548, 946), (570, 926)], 10), ([(626, 1010), (642, 1006), (654, 994)], 8), ([(636, 1044), (654, 1040), (664, 1028)], 8),
                 ([(352, 600), (372, 594), (388, 580)], 6), ([(344, 584), (364, 582), (380, 570)], 5)): c = curve(p, 8); l.taper(c, w + 7, w + 5, ICE, 190); l.taper(c, w, w - 2, INK)
def hairlight(l, tips=False):
    for p, w in (([(330, 520), (356, 440), (420, 340), (520, 226)], 12), ([(384, 516), (420, 440), (470, 370), (500, 300)], 10), ([(290, 520), (300, 440), (330, 340), (352, 280)], 10), ([(252, 500), (246, 420), (268, 330), (286, 262)], 9), ([(232, 520), (200, 480), (164, 470)], 7), ([(430, 500), (470, 460), (492, 420)], 9)): c = curve(p); c = c[len(c) // 2:] if tips else c; l.taper(c, 2, w, DEEP, 90); l.taper(c[len(c) // 2:], 1.5, w * .62, ICE, 160)
def sparks(l, n=26):
    r = random.Random(4)
    for _ in range(n): x, y, s, an = r.uniform(40, 860), r.uniform(60, 1090), r.uniform(4, 13), r.uniform(-.7, .7); l.poly([(x, y - s * 1.6), (x + s * .5 + an * s, y), (x + an * 3, y + s * 1.4), (x - s * .5, y + an * s)], ICE, 160)

def outline(im, fig):
    """A glowing line around the whole body, with soft light outside it."""
    rim = ImageChops.subtract(fig.filter(ImageFilter.MaxFilter(13)), fig.filter(ImageFilter.MaxFilter(5))); a = np.asarray(im).astype(float); g = np.asarray(fig.filter(ImageFilter.MaxFilter(9)).filter(ImageFilter.GaussianBlur(20))).astype(float) / 255 * np.asarray(ImageChops.invert(fig)).astype(float) / 255
    out = Image.fromarray(np.clip(a + g[..., None] * np.array([50, 100, 160]), 0, 255).astype('uint8')); out.paste(ICE, (0, 0), rim); return out

def build(code):
    im = plain(); fig = figure(im); sky = ImageChops.invert(fig); back, front = Layer(), Layer()
    if code in ('Y2', 'Y6', 'Y7'): eyes(front)
    if code in ('Y3', 'Y6'): ribbons(back)
    if code in ('Y4', 'Y7'): arcs(back, front); hairlight(front, True)
    if code in ('Y5',): bands(front)
    if code == 'Y6': hairlight(front)
    if code in ('Y6', 'Y7'):       # a glowing line around his whole body
        im = outline(im, ImageChops.multiply(fig.filter(ImageFilter.MinFilter(17)).filter(ImageFilter.MaxFilter(35)), fig))      # leave the thin lightning out of it
    if code == 'Y7': sparks(back)
    return front.over(back.over(im, sky))

NAMES = {'Y1': ('Crown gone', ''), 'Y2': ('Burning eyes', 'both of his eyes burn, wild flames of pale blue light burst out of his eyes past his face'), 'Y3': ('Black ribbons', 'long black ribbons of shadow with glowing pale blue edges burst out of his torn cloak and whip around him'),
         'Y4': ('Thick arcs', 'thick arcs of glowing pale blue lightning jump off his arms, legs and hair, and light up the tips of his black hair'), 'Y5': ('Power on his skin', 'black bands with thin glowing pale blue edges are wound around his arms, legs, waist and face'),
         'Y6': ('Ribbons, eyes and glow', 'long black ribbons with glowing pale blue edges burst out of his torn cloak, flames of pale blue light burst out of his eyes and a glowing line runs around his whole body'),
         'Y7': ('Storm, eyes and glow', 'thick arcs of glowing pale blue lightning jump off his body, flames of pale blue light burst out of his eyes and a glowing line runs around his whole body')}

def b64(im): f = io.BytesIO(); im.save(f, 'PNG'); return base64.b64encode(f.getvalue()).decode()
def ink(im, words, strength, seed=int(os.environ.get('SEED', 2)), text=None):
    text = text or ROUND9['W2'][2].replace('very long ragged strips one of them with a big faded picture of a simple broken crown,', 'very long ragged plain gray strips with nothing on them,')
    if words: text = text.replace('The main idea: ', 'The main idea: ' + words + '. ')
    body = dict(prompt=text, init_images=[b64(im)], mask=b64(Image.new('L', im.size, 255)), denoising_strength=strength, width=W, height=H, steps=8, cfg_scale=1.0, seed=seed, batch_size=1, sampler_name='euler')
    r = urllib.request.Request('http://127.0.0.1:7861/sdapi/v1/img2img', json.dumps(body).encode(), {'Content-Type': 'application/json'})
    return Image.open(io.BytesIO(base64.b64decode(json.load(urllib.request.urlopen(r, timeout=300))['images'][0].split(',')[-1]))).convert('RGB')

if __name__ == '__main__':
    out, how = sys.argv[1:3]; os.makedirs(out, exist_ok=True)
    for c in sys.argv[3:] or NAMES:
        im = build(c)
        if how == 'guide': im.save(os.path.join(out, c + '_guide.png')); continue
        t = time.time(); ink(im, NAMES[c][1], float(how)).save(os.path.join(out, f'{c}_{how}.png')); print(c, round(time.time() - t, 1), 's', flush=True)
