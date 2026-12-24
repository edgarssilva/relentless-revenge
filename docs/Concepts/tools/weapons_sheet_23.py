"""Weapon 01: the sheets. Every pair alone, in his hands, as black shapes, and at real size on two floors.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python weapons_sheet_23.py "../../Media/Weapon 01" captures_dir
Reads Alone/ and In his hands/ inside that folder (weapons_23.py and weapons_hold_23.py make them).
"""
import os, sys
import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter
from color_12 import label
from resolution_08 import SPOT, floor
from weapons_23 import W
from weapons_hold_23 import PAD, chained, redder

DARK, GAP, BAR = (20, 20, 22), 8, 44
REAL = .365 * .9 / 1.5     # screen pixels on 2560 x 1440 per drawing pixel, the size this drawing has in the test copy
FEET = (470 + PAD[0], 935 + PAD[1])

def grid(cells, cols, w, h, out):
    rows = -(-len(cells) // cols); s = Image.new('RGB', (cols * (w + GAP) - GAP, rows * (h + BAR + GAP) - GAP), DARK); d = ImageDraw.Draw(s)
    for i, (n, im) in enumerate(cells): x, y = i % cols * (w + GAP), i // cols * (h + BAR + GAP); label(d, x, y + 9, n, W[n][0]); s.paste(im, (x, y + BAR))
    s.save(out); print(out, s.size)
def fit(im, w, h): return im.resize((w, h), Image.LANCZOS)
def real(im, m, shots, fl, w, h):
    X, Y = round(SPOT[0] * 4 / 3), round(SPOT[1] * 4 / 3); v = floor(shots, fl, 2).convert('RGB').resize((2560, 1440), Image.NEAREST); sh = Image.new('L', v.size, 0); ImageDraw.Draw(sh).ellipse((X - 80, Y - 22, X + 80, Y + 22), fill=120); v.paste((8, 8, 14), (0, 0), sh.filter(ImageFilter.GaussianBlur(3)))
    f, fm = (q.resize((round(im.width * REAL), round(im.height * REAL)), Image.LANCZOS) for q in (im, m)); v.paste(f, (X - round(FEET[0] * REAL), Y - round(FEET[1] * REAL)), fm); return v.crop((X - w // 2, Y - h + 50, X - w // 2 + w, Y + 50))

def seen(im, m, bare, shots):
    """How much of each weapon the eye gets at game size: its screen pixels that differ clearly from the floor under them, on all seven floors. Returns dark hand, pale hand."""
    small = (round(im.width * REAL), round(im.height * REAL)); f = np.asarray(im.convert('L').resize(small, Image.LANCZOS)).astype(float); only = np.asarray(ImageChops.subtract(m, bare).resize(small, Image.LANCZOS)) > 128; ox, oy = round(SPOT[0] * 4 / 3) - round(FEET[0] * REAL), round(SPOT[1] * 4 / 3) - round(FEET[1] * REAL); out = []
    rgb = np.asarray(im.convert('RGB').resize(small, Image.LANCZOS)).astype(float)
    for fl in range(7):
        v = np.asarray(floor(shots, fl, 2).convert('RGB').resize((2560, 1440), Image.NEAREST).crop((ox, oy, ox + small[0], oy + small[1]))).astype(float); far = np.sqrt((((rgb - v) * (.55, .8, .35)) ** 2).sum(-1)); hit = only & (far > 60); mid = round(FEET[0] * REAL); out.append((hit[:, :mid].sum(), hit[:, mid:].sum()))
    return np.array(out)

if __name__ == '__main__':
    d, shots = sys.argv[1:3]; names = [n for n in W if os.path.exists(os.path.join(d, 'In his hands', n + '.png'))]
    alone = {n: Image.open(os.path.join(d, 'Alone', n + '.png')).convert('RGB') for n in names}; alone = {n: redder(chained(v) if n == 'Weapon 11' else v) for n, v in alone.items()}; held = {n: Image.open(os.path.join(d, 'In his hands', n + '.png')) for n in names}; masks = {n: held[n].getchannel('A') for n in names}; page = {n: Image.composite(held[n].convert('RGB'), Image.new('RGB', held[n].size, (225, 225, 225)), masks[n]) for n in names}
    grid([(n, fit(alone[n], 560, 560)) for n in names], 4, 560, 560, os.path.join(d, 'Weapons.png'))
    x0, y0, x1, y1 = 100, 150, 1640, 1110; box = (x0, y0, x1, y1); w, h = 740, round(740 * (y1 - y0) / (x1 - x0))
    grid([(n, fit(page[n].crop(box), w, h)) for n in names], 3, w, h, os.path.join(d, 'In his hands.png'))
    shape = lambda n: Image.composite(Image.new('RGB', held[n].size, (0, 0, 0)), Image.new('RGB', held[n].size, (214, 213, 208)), masks[n])
    grid([(n, fit(shape(n).crop(box), 440, round(440 * h / w))) for n in names], 6, 440, round(440 * h / w), os.path.join(d, 'Shapes.png'))
    for fl, name in ((0, 'Stone floor'), (6, 'Garden floor')): grid([(n, real(held[n].convert('RGB'), masks[n], shots, fl, 430, 236)) for n in names], 3, 430, 236, os.path.join(d, f'Real size, {name.lower()}.png'))
    bare = Image.open(os.path.join(d, 'Empty hands.png')).convert('RGB'); from weapons_hold_23 import cut_him; b = Image.new('L', held[names[0]].size, 0); b.paste(cut_him(bare), PAD[:2])
    for n in names: v = seen(held[n].convert('RGB'), masks[n], b, shots); print(n, W[n][0], 'dark hand', v[:, 0].min(), round(v[:, 0].mean()), ' pale hand', v[:, 1].min(), round(v[:, 1].mean()))
