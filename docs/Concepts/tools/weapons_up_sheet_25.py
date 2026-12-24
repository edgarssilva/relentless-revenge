"""Weapon 03: the picked pair in his hands at Size 2, points up.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python weapons_up_sheet_25.py "../../Media/Weapon 03" captures_dir "Center 5,Center 3" [sheets]
Reads Drawn/Center 0.png to Center 4.png (weapons_fine_25.py) and Standing.png (weapons_poses_25.py, "low", seed 1) inside that folder.
"""
import os, sys
import numpy as np
from PIL import Image, ImageOps
from scipy import ndimage
import weapons_big_24 as big
import weapons_big_sheet_24 as sheet
from weapons_fine_25 import C
from weapons_hold_23 import pieces

SIZE = 620; big.GRIP = .8
P = lambda x0, y0, pts: [(x0 + x / 3.1, y0 + y / 3.1) for x, y in pts]            # outlines were read off crops shown 3.1 times bigger
def poses(d):
    dash = big.POSES['End of the dash']['gone']; big.POSES.clear(); big.POSES.update({
     'Standing': dict(file=os.path.abspath(os.path.join(d, 'Standing.png')), feet=(607, 873), size=.8, gone=[], hands=[((249, 464), (-.45, -.89), False, None), ((872, 603), (.42, -.91), False, None)]),
     'About to strike': dict(file='front wind3.png', feet=(560, 960), size=.83, gone=[[(448, 150), (575, 0), (600, 0), (590, 60), (548, 128), (508, 157), (480, 156)], [(866, 88), (885, 88), (962, 190), (962, 330), (966, 345), (960, 367), (950, 367), (925, 351), (902, 333), (880, 319), (862, 308), (855, 300), (862, 281), (885, 285), (885, 190)]],
        hands=[((385, 262), (.62, -.78), False, None), ((908, 380), (0, -1), False, P(790, 240, [(0, 0), (60, 30), (210, 185), (290, 285), (330, 268), (430, 332), (472, 385), (448, 420), (472, 460), (442, 500), (467, 550), (395, 585), (390, 530), (300, 500), (290, 540), (265, 530), (210, 440), (215, 380), (160, 335), (0, 295)]))]),
     'Third hit': dict(file=big.EMPTY, feet=(470, 935), size=.9, gone=[], hands=[((168, 592), (-.66, -.75), False, None), ((934, 634), (.66, -.75), False, [(838, 418), (872, 450), (908, 520), (936, 575), (968, 604), (984, 640), (972, 664), (940, 678), (920, 680), (906, 652), (894, 632), (902, 606), (893, 590), (850, 535), (812, 505)])]),
     'End of the dash': dict(file='front through.png', feet=(440, 960), size=.83, gone=dash, hands=[((266, 164), (.12, -.99), False, None), ((888, 285), (.84, -.54), False, None)])})
def light(a):
    """How much of each spot is the red light. The white heart of a bolt counts too: anything bright that is mostly wrapped in red."""
    red = np.clip((a[..., 0] - a[..., 1:3].max(-1) - 34) / 40, 0, 1); near = ndimage.binary_dilation(red > .5, iterations=3); ids, n = ndimage.label((a[..., :3].min(-1) > 90) & (red < .5)); size = np.bincount(ids.ravel(), minlength=n + 1)
    edge = (ids > 0) & ~ndimage.binary_erosion(ids > 0, iterations=1); wrapped = np.bincount(ids[edge & near], minlength=n + 1) / np.maximum(np.bincount(ids[edge], minlength=n + 1), 1); heart = (wrapped > .8) & (size > 300) & (size < 20000); heart[0] = False
    return np.maximum(red, ndimage.gaussian_filter(ndimage.binary_dilation(heart[ids], iterations=2).astype(float), .7))
def only_red(im):
    """Everything loses its color except the red, and the red never turns orange."""
    a = np.asarray(im.convert('RGB')).astype(float).copy(); red = light(a); a[..., 1] = np.where(red > 0, np.minimum(a[..., 1], a[..., 2] + 6), a[..., 1]); on = red[..., None]; g = (a @ [.3, .59, .11])[..., None].repeat(3, -1); return Image.fromarray((g * (1 - on) + a * on).astype('uint8'))
def tone(w, k):
    """The steel gets darker or brighter, the light in it stays."""
    a = np.asarray(w).astype(float).copy(); on = light(a)[..., None]; a[..., :3] = np.clip(a[..., :3] * (on + (1 - on) * k), 0, 255); return Image.fromarray(a.astype('uint8'), 'RGBA')
def iced(pale, dark, inside=False):
    """The light drawn in the dark blade, mirrored onto the pale one in ice blue. inside: only where the pale blade has its dark channel."""
    m = np.asarray(ImageOps.mirror(dark).resize(pale.size, Image.LANCZOS)).astype(float); on = light(m); a = np.asarray(pale).astype(float).copy()
    if inside: ids, _ = ndimage.label(ndimage.binary_opening((a[..., :3].max(-1) < 95) & (a[..., 3] > 200), iterations=3)); on *= ndimage.gaussian_filter((ids == np.bincount(ids[ids > 0]).argmax()).astype(float), 1)
    v = m[..., :1] / 255; white = m[..., 1:3].min(-1, keepdims=True) / 255; ice = np.clip(255 * v ** .6 * (np.array([.50, .84, 1.0]) * (1 - white) + white), 0, 255); on = on[..., None]; a[..., :3] = a[..., :3] * (1 - on) + ice * on; return Image.fromarray(a.astype('uint8'), 'RGBA')
def pair(d, n):
    """Both finished blades of one center: the dark one darker, the pale one whiter and with its ice blue light."""
    f = lambda n: only_red(Image.open(os.path.join(d, 'Drawn', n + '.png'))); im = wider(f('Center 1')) if n == 'Center 5' else f(n); dark, pale = pieces(im); at = [dark.info['at'], pale.info['at']]
    if n == 'Center 4': pale = ImageOps.mirror(dark)                # its own white bolt goes
    pale = tone(pale, 1.25 if n == 'Center 4' else 1.18); dark = tone(dark, .62)
    if n != 'Center 0': pale = iced(pale, pieces(f('Center 1'))[0] if n == 'Center 2' else dark, n == 'Center 2')
    page = Image.new('RGB', im.size, im.getpixel((4, 4))); [page.paste(w, p, w) for w, p in zip((dark, pale), at)]; page.save(os.path.join(d, 'Alone', n + '.png')); return [dark, pale]
def wider(im, more=.45, guard=(690, 770), tip=(30, 330)):
    """The drawn blades stretched sideways around their own middle: nothing at the tip and the guard, most of it in between."""
    a = np.asarray(im.convert('RGB')).astype(float); h, w, _ = a.shape; on = ndimage.binary_closing(np.abs(a - np.median(a.reshape(-1, 3), 0)).max(-1) > 40, iterations=3); y = np.arange(h); ease = lambda t: np.clip(t, 0, 1) ** 2 * (3 - 2 * np.clip(t, 0, 1))
    k = 1 + more * ease((y - tip[0]) / (tip[1] - tip[0])) * (1 - ease((y - guard[0]) / (guard[1] - guard[0]))); out = a.copy()
    for x0, x1 in ((0, w // 2), (w // 2, w)):
        mid = np.array([np.where(r)[0][[0, -1]].mean() if r.any() else np.nan for r in on[:, x0:x1]]); good = ~np.isnan(mid); mid = ndimage.gaussian_filter1d(np.interp(y, y[good], mid[good]), 12); xs = np.arange(x1 - x0); src = mid[:, None] + (xs[None] - mid[:, None]) / k[:, None]
        for c in range(3): out[:, x0:x1, c] = ndimage.map_coordinates(a[:, x0:x1, c], [y[:, None].repeat(len(xs), 1), src], order=3, mode='nearest')
    return Image.fromarray(np.clip(out, 0, 255).astype('uint8'))

if __name__ == '__main__':
    d, shots, bests = sys.argv[1:4]; poses(d); jobs = sys.argv[4:] or ['alone', 'big', 'floor', 'centers']; out = lambda n: os.path.join(d, n + '.png'); pairs = {n: pair(d, n) for n in (C if {'alone', 'centers'} & set(jobs) else bests.split(','))}
    if 'alone' in jobs: sheet.grid([(n, C[n][0], Image.open(out('Alone/' + n)).resize((640, 760), Image.LANCZOS)) for n in C], 3, out('Centers'))
    for best in bests.split(','):
        p = pairs[best]; l, t = big.PAD[:2]
        if 'big' in jobs:
            cells = []
            for n in big.POSES: im = big.posed(n, p, SIZE); v = Image.new('RGB', im.size, (225, 225, 225)); v.paste(im, (0, 0), im); cells.append((n, '', v.crop((l - 380, t - 470, l + 1480, t + 1050)).resize((930, 760), Image.LANCZOS)))
            sheet.grid(cells, 2, out('In his hands, ' + best))
        if 'floor' in jobs: sheet.grid([(n, '', sheet.place(big.posed(n, p, SIZE), n, shots, fl, 560, 400, 70, 0)) for n, fl in zip(big.POSES, (0, 0, 6, 6))], 2, out('Real size, ' + best))
    if 'centers' in jobs: sheet.grid([(n, C[n][0], sheet.place(big.posed('Standing', pairs[n], SIZE), 'Standing', shots, fl, 430, 360, 60, 0)) for fl in (0, 6) for n in list(C)[1:]], len(C) - 1, out('Centers at real size'))
