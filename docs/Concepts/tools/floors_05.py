"""Put cut-out sketches on the seven real floors at the hero's size in those screenshots.

    uv run -q --with pillow --with numpy python floors_05.py sketch_dir out.png C1 C2 ...
"""
import sys, os
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from sheet_03 import font, P

DOCS = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../..')
SPOTS = {'Fallen Keep': (213, 142), 'Drowned Choir': (262, 238), 'Kiln': (190, 236), 'Inverted Crown': (208, 218), 'Bleeding Cathedral': (205, 226), 'Frozen Crypt': (165, 185), 'Rotten Garden': (140, 214)}
TALL, W, H, ZOOM = 56, 74, 68, 3   # hero height in the screenshots, cell size, enlargement

def cut(path):
    """Cut the figure from its page in color, keeping pale cloth that is enclosed by ink."""
    im = Image.open(path).convert('RGB'); a = np.asarray(im.filter(ImageFilter.MedianFilter(5))).astype(float); h, w, _ = a.shape
    yy, xx = np.mgrid[0:h, 0:w]; u, v = xx / w - .5, yy / h - .5; A = np.stack([np.ones_like(u), u, v, u * u, v * v, u * v], -1)
    edge = np.concatenate([a[:15].reshape(-1, 3), a[-15:].reshape(-1, 3)]); ok = np.abs(a - np.median(edge, 0)).max(-1) < 9
    for _ in range(3):
        fit = A @ np.linalg.lstsq(A[ok][::41], a[ok][::41], rcond=None)[0]; d = np.abs(a - fit).max(-1); ok = d < 5
    m = Image.fromarray(((d > 6.5) * 255).astype('uint8')).filter(ImageFilter.MinFilter(3)).filter(ImageFilter.MaxFilter(9)).filter(ImageFilter.MinFilter(11))
    k = np.asarray(m) > 0; ys = np.where(k.sum(1) > 6)[0]; xs = np.where(k.sum(0) > 6)[0]; box = (int(xs[0]), int(ys[0]), int(xs[-1]) + 1, int(ys[-1]) + 1)
    return im.crop(box), m.crop(box)

def small(path, tall=TALL):
    fig, mask = cut(path); size = (max(1, round(fig.width * tall / fig.height)), tall)
    return fig.resize(size, Image.BOX), mask.resize(size, Image.BOX).point(lambda v: 255 if v > 115 else 0)

def main(d, out, codes):
    figs = {c: small(os.path.join(d, c + '.png')) for c in codes}; f, g = font(20), font(17); left = 118
    page = Image.new('RGB', (left + len(codes) * (W * ZOOM + 6), 40 + len(SPOTS) * (H * ZOOM + 6)), (28, 28, 32)); dr = ImageDraw.Draw(page)
    for i, c in enumerate(codes): dr.text((left + i * (W * ZOOM + 6) + 4, 9), f'{c} {P[c][1]}'[:22], font=g, fill=(235, 235, 235))
    for r, (place, (x, y)) in enumerate(SPOTS.items()):
        view = Image.open(os.path.join(DOCS, 'Game/Media/Places', place + ' view.png')).convert('RGB'); top = 40 + r * (H * ZOOM + 6)
        for k, word in enumerate(place.split()): dr.text((8, top + 70 + k * 24), word, font=f, fill=(200, 200, 208))
        for i, c in enumerate(codes):
            t = view.crop((x - W // 2, y - H // 2, x - W // 2 + W, y - H // 2 + H)); fig, mask = figs[c]
            sh = Image.new('L', t.size, 0); ImageDraw.Draw(sh).ellipse((W // 2 - 13, H - 11, W // 2 + 13, H - 3), fill=110); t.paste((8, 8, 14), (0, 0), sh)
            t.paste(fig, ((W - fig.width) // 2, H - 6 - fig.height), mask); page.paste(t.resize((W * ZOOM, H * ZOOM), Image.NEAREST), (left + i * (W * ZOOM + 6), top))
    page.save(out); print(out, page.size)

if __name__ == '__main__': main(sys.argv[1], sys.argv[2], sys.argv[3:])
