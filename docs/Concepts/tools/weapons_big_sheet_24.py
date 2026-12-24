"""Weapon 02: the sheets. How big, which shape, in every move, and with him darker so the blades are the brightest thing.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python weapons_big_sheet_24.py "../../Media/Weapon 02" captures_dir best_shape
Reads Alone/Thorn 1.png to Thorn 6.png inside that folder (weapons_big_24.py makes them) and Weapon 1 from the round before.
"""
import os, sys
import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter
from color_12 import label
from resolution_08 import SPOT, floor
from weapons_big_24 import MIX, PAD, POSES, T, pieces, posed, redder

DARK, GAP, BAR = (20, 20, 22), 8, 44
SIZES = {'Size 1': (470, 'Last round'), 'Size 2': (620, 'As long as his leg'), 'Size 3': (780, 'As tall as he crouches'), 'Size 4': (940, 'Almost his full height')}
X, Y = round(SPOT[0] * 4 / 3), round(SPOT[1] * 4 / 3)

def pair(f): return pieces(redder(Image.open(f).convert('RGB')))
def grid(cells, cols, out):
    w, h = cells[0][2].size; rows = -(-len(cells) // cols); s = Image.new('RGB', (cols * (w + GAP) - GAP, rows * (h + BAR + GAP) - GAP), DARK); d = ImageDraw.Draw(s)
    for i, (a, b, im) in enumerate(cells): x, y = i % cols * (w + GAP), i // cols * (h + BAR + GAP); label(d, x, y + 9, a, b); s.paste(im, (x, y + BAR))
    s.save(out); print(os.path.basename(out), s.size, flush=True)
def place(im, name, shots, fl, w, h, low=60, left=0):
    """Him on a floor of the game at the size he has on a 2560 x 1440 screen."""
    k = .365 * POSES[name]['size'] / 1.5; fx, fy = POSES[name]['feet'][0] + PAD[0], POSES[name]['feet'][1] + PAD[1]; v = floor(shots, fl, 2).convert('RGB').resize((2560, 1440), Image.NEAREST); sh = Image.new('L', v.size, 0); ImageDraw.Draw(sh).ellipse((X - 80, Y - 22, X + 80, Y + 22), fill=120); v.paste((8, 8, 14), (0, 0), sh.filter(ImageFilter.GaussianBlur(3)))
    f = im.resize((round(im.width * k), round(im.height * k)), Image.LANCZOS); v.paste(f.convert('RGB'), (X - round(fx * k), Y - round(fy * k)), f.getchannel('A')); return v.crop((X - w // 2 - left, Y - h + low, X - w // 2 - left + w, Y + low))
def darker(im, bare, k=.62):
    """Everything that is him goes darker, the blades stay."""
    a = np.asarray(im).astype(float).copy(); him = np.asarray(ImageChops.subtract(bare.getchannel('A'), Image.fromarray((np.abs(np.asarray(im.convert('RGB')).astype(int) - np.asarray(bare.convert('RGB')).astype(int)).max(-1) > 40).astype('uint8') * 255))) > 128; a[him, :3] *= k; return Image.fromarray(a.astype('uint8'))

if __name__ == '__main__':
    d, shots, best = sys.argv[1:4]; out = lambda n: os.path.join(d, n + '.png'); shapes = {n: pair(os.path.join(d, 'Alone', n + '.png')) for n in T}; old = pair(os.path.join(d, '../Weapon 01/Alone/Weapon 1.png')); b = shapes[best]; jobs = sys.argv[4:] or ['size', 'moves', 'alone', 'hands', 'floor', 'focus']
    weapon = lambda s: old if s == 'Size 1' else b
    if 'size' in jobs: grid([(s, t, place(posed('Strike', weapon(s), n), 'Strike', shots, 0, 640, 340, 100)) for s, (n, t) in SIZES.items()], 2, out('How big'))
    if 'moves' in jobs: grid([(s, p, place(posed(p, weapon(s), SIZES[s][0]), p, shots, 0, 430, 480, 92, -100 if p == 'End of the dash' else 50)) for s in ('Size 2', 'Size 3', 'Size 4') for p in list(POSES)[1:]], 3, out('In other moves'))
    if 'alone' in jobs: grid([(n, T[n]['name'], redder(Image.open(os.path.join(d, 'Alone', n + '.png')).convert('RGB')).resize((560, 665), Image.LANCZOS)) for n in T], 3, out('Shapes'))
    if 'hands' in jobs:
        cells = []
        for n in T: im = posed('Strike', shapes[n], SIZES['Size 3'][0]); p = Image.new('RGB', im.size, (225, 225, 225)); p.paste(im, (0, 0), im); cells.append((n, T[n]['name'], p.crop((PAD[0] - 450, PAD[1] + 120, PAD[0] + 1650, PAD[1] + 1340)).resize((740, 430), Image.LANCZOS)))
        grid(cells, 2, out('Shapes in his hands'))
    if 'floor' in jobs: grid([(n, T[n]['name'], place(posed('Strike', shapes[n], SIZES['Size 3'][0]), 'Strike', shots, fl, 480, 310, 90)) for fl in (6,) for n in T], 3, out('Shapes at real size'))
    if 'focus' in jobs:
        im, bare = posed('Strike', b, SIZES['Size 3'][0]), posed('Strike', b, None); grid([('Him', t, place(v, 'Strike', shots, fl, 560, 320, 90)) for fl in (0, 6) for t, v in (('as he is', im), ('darker', darker(im, bare)))], 2, out('Focus'))
    if 'mix' in jobs:                                                         # my advice as one picture: Size 3, thorns on the back, him half way darker
        m = pair(out('Alone/My advice')); cells = [('My advice', p, place(darker(posed(p, m, SIZES['Size 3'][0]), posed(p, m, None), .8), p, shots, fl, 560, 440, 80, -90 if p == 'End of the dash' else 60)) for p, fl in (('Standing', 0), ('First hit', 0), ('Strike', 6), ('End of the dash', 6))]; grid(cells, 2, out('My advice'))
    if 'count' in jobs:                                                       # how much of the picture is blade, and how far the tip gets from his feet in world units
        for s, (n, _) in SIZES.items():
            im, bare = posed('Strike', weapon(s), n), posed('Strike', b, None); a, c = (np.asarray(v.getchannel('A')) > 128 for v in (im, bare)); k = .365 * .9 / 1.5; print(s, 'blade share', round(100 * (a & ~c).sum() / a.sum()), '%  screen pixels', round((a & ~c).sum() * k * k), ' reach', round((POSES['Strike']['feet'][0] + PAD[0] - np.where(a.any(0))[0].min()) * k / (2560 / 192), 1))
