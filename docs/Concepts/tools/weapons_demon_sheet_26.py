"""Weapon 04: the full color blades alone, in his hands at Size 2 with the points up, and at real size.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python weapons_demon_sheet_26.py "../../Media/Weapon 04" captures_dir "Demon 2,Demon 3" [alone] [floor] [big]
Reads Drawn/Demon 1.png and on (weapons_demon_26.py) inside that folder, and Standing.png of Weapon 03.
"""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageOps
from scipy import ndimage
import weapons_big_24 as big
import weapons_big_sheet_24 as sheet
import weapons_up_sheet_25 as up
from weapons_demon_26 import D

RED = (255, 40, 40)                                           # the light of the red blade
GLOW = 26                                                     # how far the light reaches around a blade, in drawing pixels
def cut(im, sides=(0, 1), turn=None, paint=None, tint=150, loops=True, thin=2, bright=26):
    """The weapons along their black outline, without the page and without the painted glow. Left one first, with the point leaning outward. sides: which hand each one is for. turn: mirror it or not, instead of looking at the point. paint: the same drawing with other colors. tint: how strong a color must be to count as weapon, lower when the outline is not black. loops: look for page inside loops. thin: thinner lines than this are dropped. bright: how much whiter than the page a bolt must be."""
    a = np.asarray(im.convert('RGB')).astype(float); page = np.median(np.concatenate([a[:, :6].reshape(-1, 3), a[:, -6:].reshape(-1, 3)]), 0); ink = (a @ [.3, .59, .11] < 125) | ((a.max(-1) - a.min(-1)) > tint) | (a.min(-1) > page.min() + bright)
    far = ndimage.distance_transform_edt(~ink) > 3.5; ids, _ = ndimage.label(far); edge = set(np.unique(np.concatenate([ids[0], ids[-1], ids[:, 0], ids[:, -1]]))) - {0}
    for i, box in enumerate(ndimage.find_objects(ids) if loops else [], 1):          # page seen through a loop of smoke or lightning
        c = np.median(a[box][ids[box] == i], 0); edge |= {i} if abs(c - page).max() < 16 and c.max() - c.min() < 20 else set()
    off = ndimage.binary_dilation(np.isin(ids, list(edge)), iterations=4, mask=~ink)
    n, k = ndimage.label(ndimage.binary_opening(~off, iterations=thin) if thin else ~off); size = np.bincount(n.ravel()); size[0] = 0
    if len(sides) == 1: n = np.isin(n, np.where(size > size.max() * .008)[0]).astype(int); size = np.array([0, 1])      # one weapon keeps its loose pieces
    two = sorted(np.argsort(size)[-len(sides):], key=lambda i: ndimage.center_of_mass(n == i)[1]); out = []
    for side, i in zip(sides, two):
        m = Image.fromarray(((n == i) * 255).astype('uint8')); b = m.getbbox(); w = (paint or im).convert('RGB').crop(b).convert('RGBA'); w.putalpha(m.filter(ImageFilter.GaussianBlur(.8)).crop(b)); al = np.asarray(w.getchannel('A')) > 128
        lean = np.where(al[:20].any(0))[0].mean() - np.where(al[al.shape[0] // 2])[0].mean(); out.append(ImageOps.mirror(w) if turn or (turn is None and (lean > 0) != bool(side)) else w)
    return out
def shine(back, him, k=1, strength=.75):
    """Paints the light of the blades on what is behind him, then him on top."""
    a = np.asarray(him).astype(float); c = a[..., :3]; al = a[..., 3] / 255; hot = np.clip((c.max(-1) - c.min(-1) - 60) / 60, 0, 1) * al; b = np.asarray(back.convert('RGB')).astype(float); blue = np.clip((c[..., 2] - c[..., 0] - 25) / 40, 0, 1) * al; blue = np.maximum(blue, al * (c.min(-1) > 235) * np.clip(ndimage.gaussian_filter(blue, 22 * k) * 8 - .4, 0, 1))
    for col, on in ((RED, hot * (c[..., 0] > c[..., 2])), ((110, 205, 255), blue)):
        g = np.clip(ndimage.gaussian_filter(on, GLOW * k) * .8 + ndimage.gaussian_filter(on, GLOW * k / 3) * .8, 0, 1)[..., None] * strength; b = b * (1 - g) + np.array(col) * g
    v = Image.fromarray((b + .5).clip(0, 255).astype('uint8')); v.paste(him.convert('RGB'), (0, 0), him.getchannel('A')); return v
def page(im):
    l, t = big.PAD[:2]; box = (l - 380, t - 470, l + 1480, t + 1050); him = im.crop(box).resize((930, 760), Image.LANCZOS); return shine(Image.new('RGB', him.size, (225, 225, 225)), him, .5, .6)
def place(im, name, shots, fl, w, h, low=60):
    """Him on a floor of the game at the size he has on a 2560 x 1440 screen."""
    P = big.POSES[name]; k = .365 * P['size'] / 1.5; fx, fy = P['feet'][0] + big.PAD[0], P['feet'][1] + big.PAD[1]; X, Y = sheet.X, sheet.Y; v = sheet.floor(shots, fl, 2).convert('RGB').resize((2560, 1440), Image.NEAREST); sh = Image.new('L', v.size, 0); ImageDraw.Draw(sh).ellipse((X - 80, Y - 22, X + 80, Y + 22), fill=120); v.paste((8, 8, 14), (0, 0), sh.filter(ImageFilter.GaussianBlur(3)))
    f = im.resize((round(im.width * k), round(im.height * k)), Image.LANCZOS); box = (X - w // 2, Y - h + low, X - w // 2 + w, Y + low); him = Image.new('RGBA', (w, h)); him.paste(f, (X - round(fx * k) - box[0], Y - round(fy * k) - box[1])); return shine(v.crop(box), him, k * 1.6)

if __name__ == '__main__':
    d, shots, bests = sys.argv[1:4]; jobs = sys.argv[4:] or ['alone', 'floor', 'big']; up.poses(os.path.join(d, '../Weapon 03')); big.GRIP = .82; out = lambda n: os.path.join(d, n + '.png'); names = [n for n in D if os.path.exists(out('Drawn/' + n))]
    if 'alone' in jobs: sheet.grid([(n, D[n][0], Image.open(out('Drawn/' + n)).convert('RGB').resize((640, 760), Image.LANCZOS)) for n in names], 3, out('Demon blades'))
    pairs = {n: cut(Image.open(out('Drawn/' + n))) for n in (names if 'floor' in jobs else bests.split(','))}
    if 'floor' in jobs: sheet.grid([(n, D[n][0], place(big.posed('Standing', pairs[n], up.SIZE), 'Standing', shots, fl, 400, 330)) for fl in (0, 6) for n in names], len(names), out('Demon blades at real size'))
    if 'big' in jobs:
        for n in bests.split(','):
            im = {p: big.posed(p, pairs[n], up.SIZE) for p in big.POSES}; sheet.grid([(p, '', page(im[p])) for p in im], 2, out('In his hands, ' + n)); sheet.grid([(p, '', place(im[p], p, shots, fl, 560, 400, 70)) for p, fl in zip(im, (0, 0, 6, 6))], 2, out('Real size, ' + n))
