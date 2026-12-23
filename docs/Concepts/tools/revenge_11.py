"""Revenge 03: the calmer W1 as the hero, without the crown, with the effects of Y6 and the wide ribbons of Z2.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy python revenge_11.py out_dir guide [N1 ...]        rough effects only
    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy python revenge_11.py out_dir 0.3 [N1 ...]          inked, needs serve.sh
"""
import os, random, sys, time
import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter
from revenge_10 import CORE, DEEP, ICE, INK, K, W, H, Layer, curve, ink, outline
from sketch_round_09 import P as ROUND9

HERE = os.path.dirname(os.path.abspath(__file__)); W1 = os.path.join(HERE, '../../Media/Hood 01/W1.png'); N1 = os.path.join(HERE, '../../Media/Revenge 03/N1.png'); PAGE, LINE = (30, 31, 35), (6, 6, 9)      # once N1 is inked and saved, the others are built on it, so the face stays the same
Z, OX, OY = .86, 34, 150                                            # W1 a little smaller, so there is room for the effects around him
at = lambda x, y: (x * Z + OX, y * Z + OY)

def plain():
    """W1 without the crown, both blades pale, the whole cloak on the page."""
    im = Image.open(W1).convert('RGB'); a = np.asarray(im).astype(int); d = ImageDraw.Draw(im)
    box = np.zeros((H, W), bool); box[196:378, 540:812] = True; crown = box & (a.min(-1) > 146); m = Image.fromarray((crown * 255).astype('uint8')).filter(ImageFilter.MinFilter(3)).filter(ImageFilter.MaxFilter(15)); m = ImageChops.multiply(m, Image.fromarray((box * 255).astype('uint8')))
    dark = Image.fromarray(((a.max(-1) < 60) * 255).astype('uint8')).filter(ImageFilter.MaxFilter(3)); gray = tuple(int(v) for v in np.median(a[box & (a.min(-1) > 95) & (a.min(-1) < 140)], 0)); im.paste(gray, (0, 0), ImageChops.subtract(m, dark).filter(ImageFilter.GaussianBlur(1)))
    for l in ([(500, 286), (590, 300), (690, 330), (800, 338)], [(520, 340), (610, 366), (700, 408)], [(560, 262), (640, 262), (730, 280)]): d.line(curve(l), fill=(48, 48, 52), width=3)
    d.polygon([(138, 640), (174, 652), (150, 706), (104, 754), (18, 804), (52, 742), (96, 690)], fill=(196, 222, 240)); d.line([(138, 640), (174, 652), (150, 706), (104, 754), (18, 804), (52, 742), (96, 690), (138, 640)], fill=LINE, width=5, joint='curve')
    d.polygon([(126, 630), (134, 616), (188, 650), (180, 664)], fill=(166, 196, 220)); d.line([(126, 630), (134, 616), (188, 650), (180, 664), (126, 630)], fill=LINE, width=4)
    s = im.resize((round(W * Z), round(H * Z)), Image.LANCZOS); v = np.asarray(s).astype(int); ink_ = Image.fromarray(((np.abs(v - np.median(v.reshape(-1, 3), 0)).max(-1) > 12) * 255).astype('uint8')).filter(ImageFilter.MedianFilter(3)).filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.GaussianBlur(1))
    page = Image.new('RGB', (W, H), PAGE); page.paste(s, (OX, OY), ink_); d = ImageDraw.Draw(page)
    # the cloak ran off the page: tear it into long uneven strips instead
    d.polygon([at(700, 180), (W, 200), (W, 720), at(900, 600), at(800, 452), at(790, 330)], fill=PAGE); r = random.Random(6)
    edge = [(584, 319), (680, 288), (780, 268), (880, 214), (808, 296), (730, 322), (800, 326), (866, 318), (812, 354), (744, 366), (826, 382), (892, 410), (818, 420), (752, 416), (790, 444), (846, 484), (776, 480), (726, 466), (786, 512), (868, 574), (778, 552), (712, 528)]
    rough = [edge[0]]
    for (x0, y0), (x1, y1) in zip(edge, edge[1:]): rough += [(x0 + (x1 - x0) * t + r.uniform(-4, 4), y0 + (y1 - y0) * t + r.uniform(-4, 4)) for t in (.3, .62)] + [(x1, y1)]
    d.polygon([at(676, 446), at(770, 440), (790, 596), (846, 668), (770, 634), (738, 600), at(740, 520)], fill=INK); d.polygon(rough + [at(640, 440), at(610, 330)], fill=gray); d.line(rough, fill=LINE, width=5, joint='curve'); d.line([at(500, 456), at(640, 440), (712, 528)], fill=LINE, width=5, joint='curve')
    for l, w in (([(560, 372), (650, 352), (736, 338)], 3), ([(560, 420), (660, 410), (760, 402)], 3), ([(580, 470), (660, 466), (738, 470)], 3), ([(600, 334), (628, 326), (660, 320)], 8), ([(640, 500), (672, 498), (706, 508)], 9), ([(690, 380), (712, 376), (736, 374)], 7)): Layer.taper(type('L', (), {'poly': lambda _, q, f, g: d.polygon(q, fill=f)})(), curve(l), w, 1, LINE)
    return page

def figure(im):
    a = np.asarray(im).astype(int); on = (a.max(-1) < 20) | (a.max(-1) > 50); f = Image.fromarray((on * 255).astype('uint8')).filter(ImageFilter.MedianFilter(5)); return f.filter(ImageFilter.MaxFilter(7)).filter(ImageFilter.MinFilter(7))

def ribbon(l, p, w0, w1, seed=0, lit=1):
    """A wide strip of black cloth: thin where it leaves him, wide and split at the end, one side catches the light."""
    r = random.Random(seed); c = curve(p, 12); n = len(c) - 1; L, R = [], []; bump = [r.uniform(.86, 1.12) for _ in range(n // 7 + 3)]
    for i, (x, y) in enumerate(c):
        a, b = c[max(0, i - 1)], c[min(n, i + 1)]; dx, dy = b[0] - a[0], b[1] - a[1]; q = max(1e-6, (dx * dx + dy * dy) ** .5); t = i / n; k = i / 7; w = (w0 + (w1 - w0) * t ** 1.15) / 2 * (bump[int(k)] * (1 - k % 1) + bump[int(k) + 1] * (k % 1)); L.append((x - dy / q * w, y + dx / q * w)); R.append((x + dy / q * w, y - dx / q * w))
    (x, y), (u, v) = c[-1], c[-5]; dx, dy = x - u, y - v; q = max(1, (dx * dx + dy * dy) ** .5); dx, dy = dx / q, dy / q; h = w1 / 2
    tip = [(x + dx * w1 * 1.1 - dy * h * 1.15, y + dy * w1 * 1.1 + dx * h * 1.15), (x + dx * w1 * .12 - dy * h * .1, y + dy * w1 * .12 + dx * h * .1), (x + dx * w1 * .75 + dy * h * 1.1, y + dy * w1 * .75 - dx * h * 1.1)]
    big = [(px * K, py * K) for px, py in L + tip + R[::-1]]; l.d.line(big + big[:1], fill=ICE, width=5 * K, joint='curve'); l.g.line(big + big[:1], fill=200, width=7 * K, joint='curve'); l.d.polygon(big, fill=INK)
    side = (L if lit > 0 else R)[n // 4:] + [tip[0] if lit > 0 else tip[2]]; l.taper(side, 2, 7, CORE, 120)

RIBBONS = [([(560, 520), (700, 640), (796, 760), (752, 930)], 14, 62, 1, 1), ([(330, 560), (180, 500), (70, 380), (90, 220)], 14, 54, 2, -1), ([(560, 380), (620, 230), (740, 140), (800, 60)], 14, 58, 3, 1), ([(420, 700), (330, 880), (210, 960), (80, 950)], 14, 60, 4, 1),
           ([(470, 360), (470, 200), (540, 90), (640, 40)], 12, 46, 5, -1), ([(560, 560), (620, 760), (560, 960), (400, 1080)], 14, 58, 6, -1), ([(360, 600), (200, 640), (70, 570), (34, 470)], 12, 44, 7, 1)]
def ribbons(l, n):
    for r in RIBBONS[:n][::-1]: ribbon(l, *r)

def trails(l):
    """One long line of light from the near eye, blown back over the cloak."""
    p = curve([at(306, 350), at(400, 338), at(560, 290), at(720, 190), at(980, 60)], 20); l.taper(p, 17, 1, ICE, 200); l.taper(p[:60], 8, 1, CORE); l.poly([at(*q) for q in ((256, 356), (250, 340), (226, 322), (196, 306), (232, 312), (262, 340))], ICE, 130)
def flames(l):
    """The eyes keep their sharp shape. The flame starts at the outer corner and is blown back over the temple."""
    l.poly([at(*p) for p in ((294, 354), (310, 339), (338, 332), (370, 318), (398, 290), (396, 314), (452, 262), (430, 304), (488, 272), (444, 320), (470, 324), (404, 342), (352, 354), (322, 360))], ICE, 130); l.poly([at(*p) for p in ((294, 353), (311, 341), (340, 337), (374, 326), (408, 306), (390, 328), (346, 349), (318, 358))], CORE)
    l.poly([at(*p) for p in ((258, 360), (248, 338), (232, 318), (208, 308), (214, 298), (170, 262), (222, 288), (224, 270), (250, 312), (264, 346))], ICE, 130); l.poly([at(*p) for p in ((254, 358), (228, 352), (226, 340), (238, 338), (224, 308), (246, 328), (260, 348))], CORE)
def arcs(back, front):
    for p, w, s in (([(258, 92), (240, 20), (300, -60), (290, -140)], 11, 3), ([(350, 86), (400, 10), (380, -60), (470, -130)], 13, 8), ([(425, 150), (500, 90), (560, 60)], 9, 5)): back.bolt([at(*q) for q in p], w, s)
    for p, w, s in (([(326, 1036), (250, 1068), (170, 1030)], 9, 11), ([(170, 690), (90, 640), (60, 560)], 10, 4), ([(650, 620), (730, 660), (760, 760)], 10, 9)): front.bolt([at(*q) for q in p], w, s)

NAMES = {'N1': ('Calm', 0, '', ''), 'N2': ('Eye trails', 0, 't', 'one long thin line of glowing pale blue light streams back from each of his glowing eyes'), 'N3': ('Ribbons', 4, 'to', 'long wide black ribbons with thin glowing pale blue edges and split ends burst out of his cloak and curve around him'),
         'N4': ('Ribbons, burning eyes', 4, 'fo', 'long wide black ribbons with thin glowing pale blue edges and split ends burst out of his cloak and curve around him, flames of pale blue light burst out of his eyes'),
         'N5': ('Lightning, burning eyes', 0, 'foa', 'thick arcs of glowing pale blue lightning jump off his hair, arms and blades, flames of pale blue light burst out of his eyes'),
         'S1': ('First boss', 1, 'to', 'one long wide black ribbon with a thin glowing pale blue edge and a split end bursts out of his cloak'), 'S2': ('Third boss', 3, 'fo', 'three long wide black ribbons with thin glowing pale blue edges and split ends burst out of his cloak, flames of pale blue light burst out of his eyes'),
         'S3': ('Seventh boss', 7, 'foa', 'seven long wide black ribbons with thin glowing pale blue edges and split ends burst out of his cloak and curve all around him, flames of pale blue light burst out of his eyes, lightning jumps off his hair')}
PROMPT = ROUND9['W1'][2].replace('very long ragged strips one of them with a big faded picture of a simple broken crown,', 'plain gray cloth with nothing on it, very long ragged strips'); assert 'crown' not in PROMPT

def build(code):
    _, n, fx, _ = NAMES[code]; im = Image.open(N1).convert('RGB') if code != 'N1' and os.path.exists(N1) else plain(); fig = figure(im); sky = ImageChops.invert(fig); back, front = Layer(), Layer()
    if 'o' in fx: im = outline(im, fig)
    ribbons(back, n)
    if 'a' in fx: arcs(back, front)
    if 't' in fx: trails(front)
    if 'f' in fx: flames(front)
    return front.over(back.over(im, ImageChops.invert(fig.filter(ImageFilter.MaxFilter(5))) if 'o' in fx else sky))

if __name__ == '__main__':
    out, how = sys.argv[1:3]; os.makedirs(out, exist_ok=True)
    for c in sys.argv[3:] or NAMES:
        im = build(c)
        if how == 'guide': im.save(os.path.join(out, c + '_guide.png')); continue
        t = time.time(); w = NAMES[c][3]; text = PROMPT.replace('The main idea: ', 'The main idea: ' + w + '. ') if w else PROMPT; ink(im, '', float(how), text=text).save(os.path.join(out, f'{c}_{how}.png')); print(c, round(time.time() - t, 1), 's', flush=True)
