"""Sheets for Revenge 02: the options side by side, and every option on a real floor at the size he has in the game.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy python sheets_10.py "../../Media/Revenge 02" captures_dir
"""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from sheet_03 import font
from resolution_08 import SPOT, floor

NAMES = {'Y1': 'Crown gone', 'Y2': 'Burning eyes', 'Y3': 'Black ribbons', 'Y4': 'Thick arcs', 'Y5': 'Power on his skin', 'Y6': 'Ribbons, eyes, outline', 'Y7': 'Arcs, eyes, outline', 'Z1': 'The last strike', 'Z2': 'Ribbon spin'}
DARK, TEXT, ICE = (20, 20, 22), (232, 236, 242), (166, 214, 250)

def row(d, out, codes, h, bar=64, gap=8):
    ims = [Image.open(os.path.join(d, c + '.png')).convert('RGB') for c in codes]; w = round(h * 896 / 1152); s = Image.new('RGB', (len(ims) * (w + gap) - gap, h + bar), DARK); dr = ImageDraw.Draw(s); f = font(26)
    for i, (c, im) in enumerate(zip(codes, ims)): x = i * (w + gap); s.paste(im.resize((w, h), Image.LANCZOS), (x, bar)); dr.text((x + 10, 17), c, font=f, fill=ICE); dr.text((x + 64, 17), NAMES[c], font=f, fill=TEXT)
    s.save(os.path.join(d, out))

def cut(im):
    """Lift him off the dark page: ink and paint cover the floor, glow only adds light to it."""
    im = im.convert('RGB'); page = np.median(np.asarray(im).reshape(-1, 3), 0); d = ImageDraw.Draw(im); y, pts = 372, [(900, 360)]
    for i in range(18): pts += [(896 - (30, 10, 46, 18, 38)[i % 5], y), (896 - (4, 14, 2)[i % 3], y + 9)]; y += (15, 24, 19)[i % 3]                      # the page ends here, the cloth should not
    d.polygon(pts + [(900, y)], fill=tuple(int(v) for v in page)); a = np.asarray(im).astype(float)
    cover = np.maximum(np.clip((page.min() - 6 - a.max(-1)) / 10, 0, 1), np.clip((a.min(-1) - 62) / 40, 0, 1)); return a, cover, np.clip(a - page - 5, 0, 255)

def on_floor(view, im, tall=224):
    """view is a 2560 x 1440 screen. A standing hero is 56 of 360 lines there today, so 224 here; W2 crouches, his body is 1085 of the page's 1152 lines when he stands."""
    k = tall / 1085; a, c, g = cut(im); w, h = round(896 * k), round(1152 * k); small = lambda x: np.asarray(Image.fromarray(np.clip(x, 0, 255).astype('uint8')).resize((w, h), Image.LANCZOS)).astype(float)
    m = small(c * 255)[..., None] / 255; ink = small(a * c[..., None]); glow = small(g * (1 - c[..., None])); v = np.asarray(view).astype(float).copy(); x, y = round(SPOT[0] * 4 / 3 - w * .55), round(SPOT[1] * 4 / 3 - h * .95)
    sh = Image.new('L', view.size, 0); X, Y = SPOT[0] * 4 / 3, SPOT[1] * 4 / 3; ImageDraw.Draw(sh).ellipse((X - 78, Y - 28, X + 78, Y + 28), fill=120); v *= 1 - np.asarray(sh.filter(ImageFilter.GaussianBlur(8))).astype(float)[..., None] / 255
    lamp = Image.new('L', view.size, 0); ImageDraw.Draw(lamp).ellipse((X - 200, Y - 110, X + 200, Y + 90), fill=90); v *= 1 + np.asarray(lamp.filter(ImageFilter.GaussianBlur(50))).astype(float)[..., None] / 255 * np.array([.5, .9, 1.3])
    s = v[y:y + h, x:x + w]; v[y:y + h, x:x + w] = s * (1 - m) + ink + glow; return Image.fromarray(np.clip(v, 0, 255).astype('uint8'))

if __name__ == '__main__':
    d, shots = sys.argv[1:3]
    row(d, 'One idea each.png', ['Y1', 'Y2', 'Y3', 'Y4', 'Y5'], 700); row(d, 'Together.png', ['Y6', 'Y7'], 1100); row(d, 'Moves.png', ['Z1', 'Z2'], 1000)
    codes = ['Y1', 'Y2', 'Y3', 'Y4', 'Y5', 'Y6', 'Y7']; W, H, gap = 400, 400, 6; f = font(22); s = Image.new('RGB', (len(codes) * (W + gap) - gap, 3 * (H + gap) + 44), DARK); dr = ImageDraw.Draw(s)
    for r, (i, light, name) in enumerate(((0, 1, 'Fallen Keep'), (5, 1, 'Frozen Crypt'), (0, .36, 'Fallen Keep, the room goes dark'))):
        view = floor(shots, i, 2).resize((2560, 1440), Image.NEAREST).point(lambda v: int(v * light))
        for n, c in enumerate(codes):
            X, Y = round(SPOT[0] * 4 / 3), round(SPOT[1] * 4 / 3) - 100; s.paste(on_floor(view, Image.open(os.path.join(d, c + '.png'))).crop((X - W // 2, Y - H // 2, X + W // 2, Y + H // 2)), (n * (W + gap), 44 + r * (H + gap)))
            if r == 0: dr.text((n * (W + gap) + 8, 9), c, font=f, fill=ICE); dr.text((n * (W + gap) + 52, 9), NAMES[c], font=f, fill=TEXT)
        dr.text((10, 44 + r * (H + gap) + H - 34), name, font=f, fill=(255, 255, 255), stroke_width=3, stroke_fill=(0, 0, 0))
    s.save(os.path.join(d, 'Game size.png'))
