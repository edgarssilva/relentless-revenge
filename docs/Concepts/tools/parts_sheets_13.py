"""Parts 01: one sheet per body part, big on top and as real pixels on the Fallen Keep floor below.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python parts_sheets_13.py "../../Media/Parts 01" captures_dir
The pixels are at his size on a 1280 x 720 screen, where he is 112 pixels tall.
"""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from scipy import ndimage
from color_12 import label, rim
from parts_13 import P
from resolution_08 import SPOT, floor
from sheet_03 import font

PAGE = (140, 144, 152); SCALE = {'Head': .057, 'Hood': .057, 'Arm': .0735, 'Shoes': .041, 'Waist': .047}   # drawing to game pixels, measured on the full figure J1
def cut(im, holes=True):
    """Split a drawing from its page. Gives the drawing on one common page gray, and the mask of what is drawn."""
    a = np.asarray(im).astype(int); b = np.concatenate([a[:8].reshape(-1, 3), a[-8:].reshape(-1, 3), a[:, :8].reshape(-1, 3), a[:, -8:].reshape(-1, 3)]); l = b.mean(-1); page = np.median(b[(l > 85) & (l < 200)], 0)
    near = np.asarray(Image.fromarray(((np.abs(a - page).max(-1) < 15) * 255).astype('uint8')).filter(ImageFilter.MedianFilter(5))) > 0; ids, n = ndimage.label(near); size = np.bincount(ids.ravel()); keep = set(np.unique(np.concatenate([ids[0], ids[-1], ids[:, 0], ids[:, -1]])))
    if holes: keep |= set(np.where(size > 1500)[0])
    keep.discard(0); off = np.isin(ids, list(keep)); soft = np.asarray(Image.fromarray((off * 255).astype('uint8')).filter(ImageFilter.GaussianBlur(1.2)))[..., None] / 255
    return Image.fromarray(np.clip(a * (1 - soft) + np.array(PAGE) * soft, 0, 255).astype('uint8')), ~ndimage.binary_dilation(off, iterations=2)

def pixel(im, on, k):
    pal = np.array([[v, v, v + 2] for v in (6, 30, 62, 100, 150, 178, 212, 232)] + [[150, 200, 232]], float); a = np.asarray(im).astype(float); idx = ((a[:, :, None] - pal[None, None]) ** 2 * (.3, .5, .2)).sum(-1).argmin(-1); n = round(im.width * k); e = [round(i / k) for i in range(n + 1)]; out = np.zeros((n, n, 4), 'uint8')
    for y in range(n):
        for x in range(n):
            s = (slice(e[y], e[y + 1]), slice(e[x], e[x + 1])); m = on[s]
            if m.size and m.mean() > .45: out[y, x] = (*pal[np.bincount(idx[s][m], minlength=len(pal)).argmax()], 255)
    return Image.fromarray(out)

def sheet(d, view, parts, out, size=420, bar=44, gap=8, zoom=7):
    names = [n for n in P if n.startswith(parts[-1] if parts[0] != 'Head' else 'Head')]; rows = len(parts); tall = {'Head': 47, 'Arm': 60, 'Shoes': 34, 'Waist': 39}[parts[0]] * zoom; W = len(names) * (size + gap) - gap; s = Image.new('RGB', (W, bar + rows * (size + gap) + rows * (tall + gap) - gap), (20, 20, 22)); dr = ImageDraw.Draw(s); X, Y = round(SPOT[0] * 2 / 3), round(SPOT[1] * 2 / 3)
    for i, n in enumerate(names):
        x = i * (size + gap); label(dr, x, 9, n, P[n][0], 20 if len(P[n][0]) < 19 else 18)
        for r, k in enumerate(parts):
            im, on = cut(Image.open(os.path.join(d, n.replace('Head', k) + '.png')).convert('RGB'), k not in ('Head', 'Hood')); s.paste(im.resize((size, size), Image.LANCZOS), (x, bar + r * (size + gap))); fig = rim(pixel(im, on, SCALE[k])); w, h = size // zoom, tall // zoom
            t = view.crop((X - w // 2, Y - h // 2, X - w // 2 + w, Y - h // 2 + h)); t.paste(fig, ((w - fig.width) // 2, (h - fig.height) // 2), fig); s.paste(t.resize((w * zoom, h * zoom), Image.NEAREST), (x, bar + rows * (size + gap) + r * (tall + gap)))
    s.save(out); print(out, s.size)

if __name__ == '__main__':
    d, shots = sys.argv[1:3]; view = floor(shots, 0, 2).convert('RGB')
    for parts, name in ((('Head', 'Hood'), 'Heads'), (('Arm',), 'Arms'), (('Shoes',), 'Shoes'), (('Waist',), 'Waist')):
        if len(sys.argv) < 4 or name in sys.argv[3:]: sheet(d, view, parts, os.path.join(d, name + '.png'))
