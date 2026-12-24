"""The two blades: black and white slashes with color only as an accent, in the game's own pixels on real floors.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy python two_slashes_28.py captures_dir "../../Media/Two blades"
"""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
import two_rage_28 as g

BLACK, SOOT, ASH = g.rgb(0x0b0710), g.rgb(0x241c2b), g.rgb(0x504057)
W, H = 190, 130
def arc(cx, cy, r, a0, a1, thick, flat=.62, flip=1):
    """Along the swing 0..1, across it 0 (inner) to 1 (outer edge), and how thick it is there. Seen from the game's camera."""
    y, x = np.mgrid[0:H, 0:W] + .5; dx, dy = (x - cx) * flip, (y - cy) / flat; rad = np.hypot(dx, dy); along = ((np.degrees(np.arctan2(dy, dx)) - a0) % 360) / (a1 - a0); on = along <= 1
    t = np.clip(along, 0, 1); th = thick * np.sin(np.pi * np.clip(t, 0, 1) ** .62) ** .8 + .01; return on, t, (rad - (r - th)) / th, th
def paint(im, on, tone): im[on] = tone
def smoke(im, cx, cy, r, a0, a1, flip, rng, n=46, tones=(BLACK, SOOT)):
    """Short flat strokes that trail behind the swing, like brushed ink, thinner the older they are."""
    for _ in range(n):
        t = rng.random() ** 1.3 * .85; a = np.radians(a0 + (a1 - a0) * t); rad = r - 2 - rng.random() * 15 * (1 - t * .5); x = cx + flip * np.cos(a) * rad; y = cy + np.sin(a) * rad * .62 - rng.random() * 9 * (1 - t); L = int(3 + rng.random() * 11 * (.4 + t)); tone = tones[int(rng.random() * len(tones))]
        for k in range(L):
            j = int(y + np.sin(k * .5 + x) * .8); i = int(x + k - L / 2)
            if 0 <= i < W and 0 <= j < H - 1: im[j, i] = tone; im[j + (k % 3 > 0 and L > 7), i] = tone
def zap(im, pts, rng, core=g.WHITE, rim=g.ICE, wide=True):
    pts = [np.array(p, float) for p in pts]
    for _ in range(3): pts = sum(([a, (a + b) / 2 + (rng.random(2) - .5) * np.linalg.norm(b - a) * .45] for a, b in zip(pts, pts[1:])), []) + [pts[-1]]
    dots = [a + (b - a) * k for a, b in zip(pts, pts[1:]) for k in np.linspace(0, 1, 9)]; ok = [(int(x), int(y)) for x, y in dots if 1 <= x < W - 2 and 1 <= y < H - 2]
    if wide:
        for i, j in ok: im[j, i + 1] = im[j + 1, i] = rim
    for i, j in ok: im[j, i] = core
def on_arc(cx, cy, r, a0, a1, flip, t, off=0): a = np.radians(a0 + (a1 - a0) * t); return cx + flip * np.cos(a) * (r + off), cy + np.sin(a) * (r + off) * .62
def red(im, at, rng, r=46, a=(-60, 130), flip=1, thick=17):
    smoke(im, *at, r, *a, flip, rng); on, t, v, th = arc(*at, r, *a, thick, flip=flip); rag = g.cloud(t * 26, v * 2.2 + 3); body = on & (v > (1 - t) * .55 * rag * 1.6) & (v <= 1); paint(im, body, BLACK); paint(im, body & (v < .45) & (rag > .55), SOOT); paint(im, on & (v <= 1) & ((1 - v) * th < 1.7) & (t > .12), g.RED); paint(im, on & (v <= 1) & ((1 - v) * th < 1.0) & (t > .55) & (t < .93), g.HOT)
def blue(im, at, rng, r=46, a=(-60, 130), flip=1, thick=15):
    on, t, v, th = arc(*at, r, *a, thick, flip=flip); body = on & (v > .02) & (v <= 1) & ~((v < .5 * (1 - t)) & (np.floor(t * 40) % 3 == 0)); paint(im, body, g.WHITE); paint(im, body & (v < .34), g.SKY); paint(im, body & (v < .16), g.ICE); paint(im, on & (v > 1) & ((v - 1) * th < 1.4) & (t > .1) & (t < .97), g.ICE)
    for s in (.3, .52, .74, .93): p = on_arc(*at, r, *a, flip, s, -3); q = on_arc(*at, r, *a, flip, min(s + .07 + rng.random() * .08, 1.05), 11 + rng.random() * 12); zap(im, [p, q], rng)
def storm(im, at, rng, r=52, a=(-70, 140), flip=1, thick=24):
    smoke(im, *at, r, *a, flip, rng, 90, (BLACK, BLACK, SOOT, g.DEEP)); on, t, v, th = arc(*at, r, *a, thick, flip=flip); rag = g.cloud(t * 24, v * 2.4 + 7); body = on & (v > (1 - t) * .8 * rag) & (v <= 1); paint(im, body, BLACK); paint(im, body & (rag > .62) & (v < .6), g.DEEP); paint(im, on & (v <= 1) & ((1 - v) * th < 2.2) & (t > .1), g.VIOLET); paint(im, on & (v <= 1) & ((1 - v) * th < 1.1) & (t > .3), g.LILAC)
    zap(im, [on_arc(*at, r, *a, flip, s, -9 + 5 * (i % 2)) for i, s in enumerate((.12, .3, .5, .7, .88, .99))], rng, rim=g.LILAC)
    for s in (.35, .6, .85): zap(im, [on_arc(*at, r, *a, flip, s, -4), on_arc(*at, r, *a, flip, s + .1, 16 + rng.random() * 9)], rng, rim=g.LILAC)

def draw(name, floor):
    im = floor.copy(); rng = np.random.default_rng(4); at = (W / 2, H / 2 - 4)
    if name == 'Red': red(im, at, rng)
    if name == 'Blue': blue(im, at, rng, flip=-1)
    if name == 'Both, third cut': red(im, (at[0] - 12, at[1]), rng, a=(-15, 125), r=48); blue(im, (at[0] + 12, at[1]), rng, a=(-15, 125), r=48, flip=-1); zap(im, [(at[0] - 5, at[1] + 20), (at[0] + 1, at[1] + 30), (at[0] - 3, at[1] + 42)], rng, rim=g.VIOLET)
    if name == 'Revenge': storm(im, at, rng)
    return im

if __name__ == '__main__':
    shots, out = sys.argv[1:3]; floors = [('Stone', 0), ('Water', 1), ('Kiln', 2), ('Crown', 3), ('Cathedral', 4), ('Crypt', 5), ('Garden', 6)]; names = ['Red', 'Blue', 'Both, third cut', 'Revenge']; font = ImageFont.truetype('/usr/share/fonts/noto/NotoSans-Bold.ttf', 17); K = 3 if len(sys.argv) < 4 else int(sys.argv[3])
    pick = lambda fs, k: [(n, np.asarray(Image.open(os.path.join(shots, f'{i}-0-empty.png')).convert('RGB').resize((640, 360), Image.NEAREST)).astype(float)[180 - H // 2:180 + H // 2, 320 - W // 2:320 + W // 2]) for n, i in fs]
    for title, fs, k in (('Slashes', [floors[0], floors[6]], 2), ('Slashes on every floor', floors, 1)):
        fl = pick(fs, k); sheet = Image.new('RGB', (len(names) * (W * k + 4) + 84, len(fl) * (H * k + 4) + 28), (20, 20, 22)); d = ImageDraw.Draw(sheet)
        for c, n in enumerate(names):
            d.text((84 + c * (W * k + 4) + 4, 2), n, (158, 208, 255), font)
            for r, (_, f) in enumerate(fl): sheet.paste(Image.fromarray(draw(n, f).astype('uint8')).resize((W * k, H * k), Image.NEAREST), (84 + c * (W * k + 4), 28 + r * (H * k + 4)))
        for r, (n, _) in enumerate(fl): d.text((2, 28 + r * (H * k + 4) + 4), n, (225, 225, 225), ImageFont.truetype('/usr/share/fonts/noto/NotoSans-Regular.ttf', 14))
        sheet.save(os.path.join(out, title + '.png'))
