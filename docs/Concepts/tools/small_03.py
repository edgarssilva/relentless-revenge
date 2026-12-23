"""Check the sketches at the hero's height in the game, and as plain black shapes.

    uv run -q --with pillow --with numpy python small_03.py "../../Media/Player 03"
Reads every sketch there (P25.png and so on) and writes Game size.png next to them.
"""
import sys, os
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from sheet_03 import font, P

TALL, ZOOM = 68, 3   # pixels tall in the game, then enlarged so each pixel is visible

def cut(path):
    """Figure and its mask. Pale blades are close to the page tone, so model the page's slow shading first."""
    im = Image.open(path).convert('L'); a = np.asarray(im).astype(float)
    b = np.asarray(im.filter(ImageFilter.MedianFilter(7)).filter(ImageFilter.GaussianBlur(1.5))).astype(float)
    h, w = a.shape; yy, xx = np.mgrid[0:h, 0:w]; u, v = xx / w - .5, yy / h - .5
    A = np.stack([np.ones_like(u), u, v, u * u, v * v, u * v], -1)
    ok = abs(b - np.median(np.concatenate([b[:20].ravel(), b[-20:].ravel()]))) < 10
    for _ in range(3):
        fit = A @ np.linalg.lstsq(A[ok][::37], b[ok][::37], rcond=None)[0]; ok = abs(b - fit) < 4
    m = Image.fromarray(((abs(b - fit) > 4.5) * 255).astype('uint8'))
    m = m.filter(ImageFilter.MinFilter(5)).filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.MaxFilter(9)).filter(ImageFilter.MinFilter(15))  # last step also trims the light paper edge
    k = np.asarray(m) > 0; ys = np.where(k.sum(1) > 6)[0]; xs = np.where(k.sum(0) > 6)[0]
    box = (int(xs[0]), int(ys[0]), int(xs[-1]) + 1, int(ys[-1]) + 1)
    return im.crop(box), m.crop(box)

def main(d):
    cw, ch, gap = 100 * ZOOM, 76 * ZOOM, 8; codes = [c for c in P if os.path.exists(os.path.join(d, c + '.png'))]; cols = min(8, len(codes) if len(codes) < 8 else -(-len(codes) // 2)); rows = -(-len(codes) // cols); f = font(20)
    page = Image.new('RGB', (cols * (cw + gap) + gap, rows * (ch * 2 + 34 + gap) + gap), (28, 28, 32)); dr = ImageDraw.Draw(page)
    for i, c in enumerate(codes):
        fig, mask = cut(os.path.join(d, c + '.png')); s = TALL / fig.height; size = (max(1, round(fig.width * s)), TALL)
        fig, mask = fig.resize(size, Image.BOX), mask.resize(size, Image.BOX).point(lambda v: 255 if v > 110 else 0)
        x = gap + (i % cols) * (cw + gap); y = gap + (i // cols) * (ch * 2 + 34 + gap)
        for k, (bg, src) in enumerate((((86, 88, 96), fig), ((226, 226, 226), Image.new('L', size, 16)))):
            t = Image.new('RGB', (100, 76), bg); t.paste(src.convert('RGB'), ((100 - size[0]) // 2, 4), mask)
            page.paste(t.resize((cw, ch), Image.NEAREST), (x, y + k * ch))
        dr.text((x + 6, y + 2 * ch + 4), f'{c}  {P[c][1]}', font=f, fill=(235, 235, 235))
    page.save(os.path.join(d, 'Game size.png')); print(page.size)

if __name__ == '__main__': main(sys.argv[1])
