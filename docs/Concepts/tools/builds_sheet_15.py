"""Build 01: the bodies side by side, and at his real size on a 2560 x 1440 screen. He keeps his ink look, only the floor is pixel art.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python builds_sheet_15.py "../../Media/Build 01" captures_dir
"""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from scipy import ndimage
from builds_15 import B
from color_12 import label
from resolution_08 import SPOT, floor

LOW = {'Build 1': .95, 'Build 2': 1, 'Build 3': .86, 'Build 4': .82}   # crouching makes him shorter than the 224 pixels he has standing
HOLES = {'Build 1': [(768, 405)]}   # page seen through a gap in the figure, everything else enclosed by ink stays
def cut(im, holes=()):
    """The figure without its page, as a soft mask. Small gaps in the outline are closed first, so pale arms do not leak away."""
    a = np.asarray(im).astype(int); page = np.median(np.concatenate([a[:30].reshape(-1, 3), a[-30:].reshape(-1, 3)]), 0)
    ink = ndimage.binary_opening(np.abs(a - page).max(-1) > 22) | (a.max(-1) < 110)
    ids, _ = ndimage.label(ndimage.distance_transform_edt(~ink) > 7)
    page_ids = (set(np.unique(np.concatenate([ids[0], ids[-1], ids[:, 0], ids[:, -1]]))) | {ids[y, x] for x, y in holes}) - {0}
    off = ndimage.binary_dilation(np.isin(ids, list(page_ids)), iterations=8, mask=~ink)
    n, _ = ndimage.label(~off); s = np.bincount(n.ravel()); s[0] = 0; on = n == s.argmax(); h, w = on.shape
    rip = np.interp(np.arange(h), np.arange(0, h + 40, 13), np.random.default_rng(4).integers(0, 2, len(range(0, h + 40, 13))) * 34 + 3)[:, None]   # cloth that runs off the page ends ripped, not cut straight
    x = np.arange(w)[None]; on &= (x > rip * on[:, :6].any(1)[:, None]) & (x < w - rip * on[:, -6:].any(1)[:, None])
    return Image.fromarray((on * 255).astype('uint8')).filter(ImageFilter.GaussianBlur(1))

def real(im, name, shots, fl):
    """Him on one of the game's floors at the size he has on a 2560 x 1440 screen, no scaling after this."""
    n = name[:7]; m = cut(im, HOLES.get(name, ())); box = m.point(lambda v: 255 * (v > 128)).getbbox(); f, fm = im.crop(box), m.crop(box); k = 224 * LOW[n] / f.height; f, fm = (v.resize((round(f.width * k), round(f.height * k)), Image.LANCZOS) for v in (f, fm))
    X, Y = round(SPOT[0] * 4 / 3), round(SPOT[1] * 4 / 3); v = floor(shots, fl, 2).convert('RGB').resize((2560, 1440), Image.NEAREST); sh = Image.new('L', v.size, 0); ImageDraw.Draw(sh).ellipse((X - 74, Y - 24, X + 74, Y + 24), fill=120); v.paste((8, 8, 14), (0, 0), sh.filter(ImageFilter.GaussianBlur(3)))
    v.paste(f, (X - f.width // 2, Y + 12 - f.height), fm); return v.crop((X - 300, Y - 290, X + 300, Y + 60))

def sheet(names, floors, d, shots, out):
    W, H, h2, bar, gap = 600, 771, 350, 44, 8; s = Image.new('RGB', (len(names) * (W + gap) - gap, bar + H + len(floors) * (gap + h2)), (20, 20, 22)); dr = ImageDraw.Draw(s)
    for i, (n, text) in enumerate(names):
        x = i * (W + gap); label(dr, x, 9, n[:7], text); im = Image.open(os.path.join(d, n + '.png')).convert('RGB'); s.paste(im.resize((W, H), Image.LANCZOS), (x, bar))
        for r, fl in enumerate(floors): s.paste(real(im, n, shots, fl), (x, bar + H + gap + r * (h2 + gap)))
    s.save(os.path.join(d, out)); print(out, s.size)

if __name__ == '__main__':
    d, shots = sys.argv[1:3]; sheet([(n, B[n][0]) for n in B], (0, 6), d, shots, 'Builds.png'); sheet([(n + v, 'Hood ' + ('down' if v else 'up')) for n in ('Build 2', 'Build 4') for v in ('', ' hood down')], (0,), d, shots, 'Hood.png')
