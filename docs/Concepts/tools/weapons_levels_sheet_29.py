"""Weapon 05: the same two blades calm, full and in Revenge. In his hands, at real size, and on a real screenshot of the game.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python weapons_levels_sheet_29.py "../../Media/Weapon 05" captures_dir [hands] [floor] [moves] [game]
Reads Drawn/ of Weapon 04 (full) and Weapon 05 (calm, from weapons_calm_29.py), and Standing.png of Weapon 03.
"""
import os, sys
import numpy as np
from PIL import Image
from scipy import ndimage
import weapons_big_24 as big
import weapons_big_sheet_24 as sheet
import weapons_demon_sheet_26 as demon
import weapons_twins_sheet_27 as twins
import weapons_up_sheet_25 as up
from weapons_calm_29 import BACK, K

LEVELS = {'Calm': 'most of the time', 'Full': 'when his Rage is high', 'Revenge': 'both burn purple'}
def bluer(im):
    """The bolts are light blue with a white heart, not all white. The spikes and the handle stay white."""
    a = np.asarray(im.convert('RGB')).astype(float).copy(); h, w, _ = a.shape; y = np.arange(h); edge = np.interp(y, [q * K for _, q in BACK['Blue 5']], [x * K for x, _ in BACK['Blue 5']])[:, None]; white = (a.min(-1) > 236) & (np.arange(w)[None] > edge - 22) & (y[:, None] < 562 * K)
    rim = (np.clip((9 - ndimage.distance_transform_edt(white)) / 4, 0, 1) * white)[..., None]; a = a * (1 - rim) + np.array([120, 200, 255]) * rim; return Image.fromarray(a.astype('uint8'))
def purple(w):
    """Red and light blue both become purple. Black and white stay."""
    a = np.asarray(w).astype(float).copy(); c = a[..., :3]; v, lo = c.max(-1, keepdims=True) / 255, c.min(-1, keepdims=True) / 255; red = c[..., :1] > c[..., 2:3]; sat = np.clip((v - lo) * 2.2, 0, 1); hue = np.where(red, np.array([172., 72, 255]), np.array([186., 120, 255])); a[..., :3] = c * (1 - sat) + (hue * v * (1 - lo * .7) + 255 * v * lo * .7) * sat; return Image.fromarray(a.clip(0, 255).astype('uint8'), 'RGBA')
def pair(level, d):
    out = []
    for n in ('Red 4', 'Blue 5'):
        old = os.path.join(d, '../Weapon 04/Drawn', n + '.png'); f = os.path.join(d, 'Drawn', n + ' calm.png') if level == 'Calm' else old; im = Image.open(f); w, = demon.cut(im, (0 if n[0] == 'R' else 1,), twins.TURN.get(n), bluer(im) if n[0] == 'B' else None)
        if level == 'Revenge': w = purple(w)
        s, g = twins.FIT[n]; h = round(w.height * twins.MORE / s); c = Image.new('RGBA', (w.width, h)); c.paste(w, (0, round(big.GRIP * h - g * w.height))); out.append(c)
    return out
def glow(back, him, level, **k):
    """In Revenge the light is purple too."""
    if level != 'Revenge': return demon.shine(back, him, **k)
    a = np.asarray(him).astype(float); c = a[..., :3]; hot = np.clip((c.max(-1) - c.min(-1) - 60) / 60, 0, 1) * a[..., 3] / 255; b = np.asarray(back.convert('RGB')).astype(float); s = k.get('k', 1) * demon.GLOW
    g = np.clip(ndimage.gaussian_filter(hot, s) * .8 + ndimage.gaussian_filter(hot, s / 3) * .8, 0, 1)[..., None] * k.get('strength', .75); v = Image.fromarray((b * (1 - g) + np.array([170, 90, 255]) * g + .5).clip(0, 255).astype('uint8')); v.paste(him.convert('RGB'), (0, 0), him.getchannel('A')); return v
def on(level, work):
    keep = demon.shine; demon.shine = lambda back, him, k=1, strength=.75: (setattr(demon, 'shine', keep), glow(back, him, level, k=k, strength=strength))[1]; out = work(); demon.shine = keep; return out

def pixels(w, long, angle):
    """One blade on the game's own pixel grid, held along the given angle (0 points up, + turns right). Returns it with the place of the hand."""
    w = w.crop(w.getbbox()); k = long / w.height; t = w.rotate(-angle, Image.BICUBIC, expand=True); a = np.asarray(t).astype(float); al = a[..., 3:] / 255; pre = np.concatenate([a[..., :3] * al, al * 255], -1).clip(0, 255); size = (max(1, round(t.width * k)), max(1, round(t.height * k)))
    s = np.stack([np.asarray(Image.fromarray(pre[..., i].astype('uint8')).resize(size, Image.BOX)).astype(float) for i in range(4)], -1); al = s[..., 3:] / 255; c = np.where(al > .01, s[..., :3] / np.maximum(al, .01), 0); c = (c / 255 * 5).round() / 5 * 255; hard = (al > .42) * 255
    r = np.radians(angle); reach = (.85 - .5) * w.height * k; hand = (size[0] / 2 - np.sin(r) * reach, size[1] / 2 + np.cos(r) * reach); return Image.fromarray(np.concatenate([c, hard], -1).clip(0, 255).astype('uint8'), 'RGBA'), hand
def game(d, level, shot, hands, box):
    """The blades pasted on a real screenshot of the game, on its 640 x 360 grid."""
    im = Image.open(os.path.join(d, '..', shot)).convert('RGB').resize((640, 360), Image.NEAREST)
    for x0, y0, x1, y1, up_ in ((266, 172, 292, 188, 16), (348, 161, 371, 176, 15)): im.paste(im.crop((x0, y0 - up_, x1, y1 - up_)), (x0, y0))      # floor over the old daggers
    for w, (x, y, angle) in zip(pair(level, d), hands): s, (hx, hy) = pixels(w, 54, angle); at = (round(x - hx), round(y - hy)); al = np.pad(np.asarray(s.getchannel('A')) > 0, 1); line = Image.fromarray((ndimage.binary_dilation(al) * 255).astype('uint8')); im.paste((22, 18, 32), (at[0] - 1, at[1] - 1), line); im.paste(s, at, s)
    return im.crop(box)

if __name__ == '__main__':
    d, shots = sys.argv[1:3]; jobs = sys.argv[3:] or ['hands', 'floor', 'moves', 'game']; up.poses(os.path.join(d, '../Weapon 03')); big.GRIP = .82; out = lambda n: os.path.join(d, n + '.png'); L = up.SIZE * twins.MORE; two = {v: pair(v, d) for v in LEVELS}
    if 'hands' in jobs: sheet.grid([(v, LEVELS[v], on(v, lambda: demon.page(big.posed('Standing', two[v], L))).crop((60, 130, 860, 760))) for v in LEVELS], 3, out('Three levels'))
    if 'floor' in jobs: sheet.grid([(v, LEVELS[v], on(v, lambda: demon.place(big.posed('Standing', two[v], L), 'Standing', shots, fl, 520, 350))) for fl in (0, 6) for v in LEVELS], 3, out('Three levels at real size'))
    if 'moves' in jobs: sheet.grid([(p, '', demon.place(big.posed(p, two['Calm'], L), p, shots, fl, 560, 400, 70)) for p, fl in zip(big.POSES, (0, 0, 6, 6))], 2, out('Calm in his moves'))
    if 'game' in jobs:
        now = Image.open(os.path.join(d, '../Two blades/In game.png')).convert('RGB').resize((640, 360), Image.NEAREST); box = (225, 130, 415, 235); hands = [(297, 176, -103), (344, 171, 77)]
        sheet.grid([(n, t, v.resize((760, 420), Image.NEAREST)) for n, t, v in (('Now', 'the old small daggers', now.crop(box)), ('New', 'the calm blades, pasted in', game(d, 'Calm', 'Two blades/In game.png', hands, box)))], 2, out('On the game'))
