"""Outfit 01, first colors: the inked drawings with flat colors laid under the ink, big and as real pixels on the floors.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python color_12.py "../../Media/Outfit 01" captures_dir
Every color is a swatch of the game's own palette, src/rendering/palette.rs.
"""
import os, sys
import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter
from scipy import ndimage
import outfit_12 as o
from sheet_03 import font
from resolution_08 import SPOT, floor

LEG = [(560, 940), (612, 880), (640, 930), (690, 1070), (656, 1124), (606, 1092), (600, 1010)]; BLADES = [[(30, 852), (136, 672), (204, 712), (70, 850)], [(296, 1054), (436, 802), (530, 868), (430, 1010)], o.HILT]
HAIR = [(120, 250), (225, 255), (250, 300), (300, 380), (300, 440), (232, 440), (190, 500), (120, 460)]; INSIDE = [(596, 540), (700, 524), (760, 560), (860, 672), (800, 664), (700, 612), (650, 600)]
SETS = {   # clothes, hood, cloak, sash, blades, one line
    'B1': ('Ink and ice', '21182E', '7D8B98', '7D8B98', '9CB6F4', 'D1DFFF'), 'B2': ('Ice cloak', '21182E', '4A5365', '9CB6F4', 'D1DFFF', 'D1DFFF'), 'B3': ('Midnight blue', '21182E', '3F5CB3', '293F7E', 'D1DFFF', 'D1DFFF'), 'B4': ('Storm violet', '21182E', '8055AD', '523772', 'D1DFFF', 'D1DFFF'),
    'B5': ('Sea green', '21182E', '52AF9F', '195159', 'D1DFFF', 'D1DFFF'), 'B6': ('Blood red', '21182E', '4A5365', '9C2633', 'A2ACB0', 'D1DFFF'), 'B7': ('Bone white', '21182E', 'D1DFFF', 'A2ACB0', '3F5CB3', 'D1DFFF'), 'B8': ('Stolen banners', '21182E', '7D8B98', ('3F5CB3', '195159', 'A2ACB0', '523772', '9C2633'), 'D1DFFF', 'D1DFFF')}
SKIN, HAIRC, WRAPS = 'B7765E', '140019', 'A2ACB0'; WRAP = [[(480, 648), (550, 630), (552, 704), (536, 768), (484, 768)], [(168, 668), (190, 628), (232, 650), (210, 698), (178, 696)], [(610, 884), (634, 936), (648, 988), (606, 1010), (560, 950), (600, 954)]]
rgb = lambda h: np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], float)

def area(poly):
    m = Image.new('L', (o.W, o.H), 0); d = ImageDraw.Draw(m); [d.polygon(p, fill=255) for p in (poly if isinstance(poly[0], list) else [poly])]; return np.asarray(m) > 0
def sash_area():
    p = o.Pen(Image.new('RGB', (o.W, o.H))); p.stroke = lambda *a, **k: None; o.sash(p); return np.asarray(p.done()).min(-1) > 120

def big(m, least):
    """Only the patches of a mask with at least this many pixels."""
    ids, n = ndimage.label(m); keep = np.bincount(ids.ravel()) >= least; keep[0] = False; return keep[ids]

def split(im, wraps=True):
    """Which part every pixel of the figure belongs to, as a list of masks from back to front."""
    a = np.asarray(im).astype(int); light = a.min(-1) > 62; page = np.abs(a - np.median(a.reshape(-1, 3), 0)).max(-1) < 9; black = Image.fromarray(((a.max(-1) < 27) & ~page).astype('uint8') * 255).filter(ImageFilter.MedianFilter(5)); solid = np.asarray(black.filter(ImageFilter.MinFilter(9)).filter(ImageFilter.MaxFilter(11))) > 0
    solid &= np.asarray(black) > 0; hair, inside, blades, sash = area(HAIR), area(INSIDE), area(BLADES), sash_area() & light; wrap = area(WRAP) & light & ~blades & ~sash if wraps else np.zeros_like(light); cloak = area(o.CLOAK) & light; hood = area(o.HOOD) & light & ~cloak & ~area(o.JAW); skin = big(light & (area(o.JAW) | area(o.ARM) | (area(LEG) & (not wraps))) & ~blades & ~hood & ~sash & ~wrap, 260)
    return dict(clothes=solid & ~hair & ~inside, hair=solid & hair, inside=solid & inside, hood=hood, cloak=cloak & ~sash, skin=skin, blades=light & blades & ~sash, sash=sash, wraps=wrap), a

def paint(im, code, page=None):
    """Lay the colors in. Bright cloth keeps its folds and lines; solid black becomes a very dark color."""
    name, clothes, hood, cloak, sash, blades = SETS[code]; parts, a = split(im); on = figure(im); out = calm(a.astype(float), on); taken = np.any([m for m in parts.values()], 0); lum = a.mean(-1)
    def lay(m, c, flat=False):
        if not m.any(): return
        s = np.asarray(Image.fromarray((m * 255).astype('uint8')).filter(ImageFilter.GaussianBlur(.7)))[..., None] / 255; k = np.ones_like(lum) if flat else np.clip(lum / np.median(lum[m]), 0, 1.18); out[:] = out * (1 - s) + np.clip(rgb(c) * k[..., None], 0, 255) * s
    lay(on & ~taken & (a.min(-1) > 40), '35283F', True); lay(parts['clothes'], clothes, True); lay(parts['hair'], HAIRC, True); lay(parts['inside'], clothes if code != 'B7' else '293F7E', True); lay(parts['hood'], hood); lay(parts['skin'], SKIN); lay(parts['blades'], blades); lay(parts['sash'], sash); lay(parts['wraps'], WRAPS)
    if isinstance(cloak, tuple):
        top = [(404, 360), (470, 340), (660, 270), (900, 190)]
        for (low, _), c in zip(o.STRIPS, cloak): lay(parts['cloak'] & area(top + low[::-1]), c); top = low
    else: lay(parts['cloak'], cloak)
    done = Image.fromarray(np.clip(out, 0, 255).astype('uint8')); d = ImageDraw.Draw(done)
    if hood != cloak: d.line(o.SEAM, fill=(8, 6, 14), width=5, joint='curve')
    return done

def calm(a, on):
    """The same cool gray page behind every drawing."""
    out = a.copy(); off = ~on & (a.max(-1) > 24); l = a.mean(-1, keepdims=True); out[off] = ((l * .25 + 56) * (.94, .98, 1.12))[off]; return out
def sheet_view(im): return Image.fromarray(np.clip(calm(np.asarray(im).astype(float), figure(im)), 0, 255).astype('uint8')).crop((0, 170, 896, 1150))

def figure(im):
    """Everything that is him: not the page around him, not page seen through a gap, no loose dots."""
    a = np.asarray(im).astype(int).copy(); page = np.median(a.reshape(-1, 3), 0); a[:5] = a[-5:] = page; a[:, :5] = a[:, -5:] = page; near = np.asarray(Image.fromarray(((np.abs(a - page).max(-1) <= 9) * 255).astype('uint8')).filter(ImageFilter.MedianFilter(5))) > 0
    holes = big(ndimage.binary_opening(near, iterations=4), 900); gap = ndimage.binary_propagation(holes, mask=near); return big(ndimage.binary_erosion(~gap), 3000)

def shades(code=None):
    """The short list of colors a version may use: every cloth in its own color and one darker step."""
    if not code: return np.array([[v, v, v + 2] for v in (6, 30, 62, 84, 108, 150, 178, 212, 232)] + [[196, 222, 240], [150, 200, 232]], float)
    _, clothes, hood, cloak, sash, blades = SETS[code]; base = [hood, *(cloak if isinstance(cloak, tuple) else [cloak]), sash, blades, SKIN, WRAPS]
    return np.array([rgb(HAIRC), rgb(clothes), rgb('272B3B')] + [rgb(c) * k for c in base for k in (1, .7)])

def pixels(im, tall=112, code=None, on=None):
    """The drawing as real pixels: every pixel takes the color that fills most of it, from a small set of colors. 112 is his height at 1280 x 720."""
    on = figure(im) if on is None else on; pal = shades(code); colors = len(pal); a = np.asarray(im).astype(float); idx = np.zeros(on.shape, int); far = np.full(on.shape, 1e9)
    for i, c in enumerate(pal): d = ((a - c) ** 2 * (.3, .5, .2)).sum(-1); near = d < far; idx[near] = i; far[near] = d[near]
    ys, xs = np.where(on); y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1; c = (o.H * .88) / tall; h, w = int((y1 - y0) / c) + 1, int((x1 - x0) / c) + 1; out = np.zeros((h, w, 4), 'uint8')
    for y in range(h):
        for x in range(w):
            s = (slice(y0 + int(y * c), min(y1, y0 + int((y + 1) * c))), slice(x0 + int(x * c), min(x1, x0 + int((x + 1) * c)))); m = on[s]
            if m.size and m.mean() > .45: out[y, x] = (*pal[np.bincount(idx[s][m], minlength=colors).argmax()], 255)
    return Image.fromarray(out)

def rim(fig, color=(156, 182, 244)):
    """The outline the game already draws: a dark pixel all around and a pale one on the lit side."""
    a = np.zeros((fig.height + 4, fig.width + 4, 4), 'uint8'); a[2:-2, 2:-2] = np.asarray(fig); on = Image.fromarray(a[..., 3]); near = np.asarray(on.filter(ImageFilter.MaxFilter(3))) > 0; far = np.asarray(ImageChops.offset(on, 1, 1).filter(ImageFilter.MaxFilter(3))) > 0; o_ = a[..., 3] > 0
    a[far & ~near] = (*color, 255); a[near & ~o_] = (20, 0, 25, 255); return Image.fromarray(a)

def stand(view, fig, W, HH, zoom):
    """view is a 1280 x 720 floor. He stands on SPOT."""
    X, Y = round(SPOT[0] * 2 / 3), round(SPOT[1] * 2 / 3); t = view.copy(); sh = Image.new('L', t.size, 0); ImageDraw.Draw(sh).ellipse((X - 34, Y - 12, X + 34, Y + 12), fill=110); t.paste((8, 8, 14), (0, 0), sh); t.paste(fig, (X - round(fig.width * .46), Y + 6 - fig.height), fig)
    return t.crop((X - W // 2, Y - HH + 18, X - W // 2 + W, Y + 18)).resize((W * zoom, HH * zoom), Image.NEAREST)

FLOORS = [(0, 'Fallen Keep'), (5, 'Frozen Crypt'), (4, 'Bleeding Cathedral'), (6, 'Rotten Garden')]
def label(d, x, y, code, name, size=22): d.text((x + 8, y), code, font=font(size), fill=(166, 214, 250)); d.text((x + 8 + d.textlength(code + '  ', font=font(size)), y), name, font=font(size), fill=(232, 236, 242))
def board(ims, cols, w, h, names, bar=44, gap=8):
    rows = -(-len(ims) // cols); s = Image.new('RGB', (cols * (w + gap) - gap, rows * (h + bar + gap) - gap), (20, 20, 22)); d = ImageDraw.Draw(s)
    for i, (im, (c, n)) in enumerate(zip(ims, names)): x, y = i % cols * (w + gap), i // cols * (h + bar + gap); s.paste(im.resize((w, h), Image.LANCZOS if im.width > w else Image.NEAREST), (x, y + bar)); label(d, x, y + 9, c, n)
    return s

if __name__ == '__main__':
    d, shots = sys.argv[1:3]; get = lambda c: sheet_view(full(c)); full = lambda c: Image.open(os.path.join(d, c + '.png')).convert('RGB'); views = {i: floor(shots, i, 2) for i, _ in FLOORS}
    hoods = [('J1', 'Hood off'), ('J2', 'Hood on, same clothes'), ('J3', 'Hood on, sash and wraps')]; cloth = [('L1', 'Plain')] + [(c, o.NAMES[c][0]) for c in ('L2', 'L3', 'L4', 'L5', 'L6', 'L7', 'L8')]
    def small(im, i, code=None, zoom=3, w=150, h=130): return stand(views[i], rim(pixels(im, code=code)), w, h, zoom)
    top = board([get(c) for c, _ in hoods], 3, 700, 766, hoods); low = board([small(full(c), 0, w=175, h=130, zoom=4) for c, _ in hoods], 3, 700, 520, [('', '')] * 3, 0); s = Image.new('RGB', (top.width, top.height + low.height + 8), (20, 20, 22)); s.paste(top, (0, 0)); s.paste(low, (0, top.height + 8)); s.save(os.path.join(d, 'Hood side by side.png'))
    board([get(c) for c, _ in cloth], 4, 620, 678, cloth).save(os.path.join(d, 'Cloth.png')); board([small(full(c), 0, w=155, h=130, zoom=4) for c, _ in cloth], 4, 620, 520, cloth).save(os.path.join(d, 'Cloth in pixels.png'))
    sets = [(c, v[0]) for c, v in SETS.items()]; painted = {c: paint(full('J3'), c) for c in SETS}; board([painted[c].crop((0, 170, 896, 1150)) for c in SETS], 4, 620, 678, sets).save(os.path.join(d, 'Colors.png'))
    body = figure(full('J3')); tiny = {c: rim(pixels(painted[c], code=c, on=body)) for c in SETS}; W, HH, Z = 150, 126, 3; gap = 6; rows = [(i, n, False) for i, n in FLOORS] + [(0, 'Light and dark only', True)]; s = Image.new('RGB', (len(SETS) * (W * Z + gap) - gap, len(rows) * (HH * Z + gap) + 44), (20, 20, 22)); dr = ImageDraw.Draw(s)
    for r, (i, n, gray) in enumerate(rows):
        for k, (c, name) in enumerate(sets):
            t = stand(views[i], tiny[c], W, HH, Z); t = t.convert('L').convert('RGB') if gray else t; s.paste(t, (k * (W * Z + gap), 44 + r * (HH * Z + gap)))
            if r == 0: label(dr, k * (W * Z + gap), 9, c, name)
        dr.text((8, 44 + r * (HH * Z + gap) + HH * Z - 32), n, font=font(20), fill=(255, 255, 255), stroke_width=3, stroke_fill=(0, 0, 0))
    s.save(os.path.join(d, 'Colors on floors.png'))
