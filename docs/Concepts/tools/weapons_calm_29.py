"""Weapon 05: Red 4 and Blue 5 at rest. Same drawings, only the smoke and the bolts are pulled in close to the blade and inked again.

    ~/.local/share/sketch-model/serve.sh                       (in another terminal)
    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python weapons_calm_29.py "../../Media/Weapon 04/Drawn" out_dir seed[,seed] ["Red 4" ...]
"""
import os, sys
import numpy as np
from PIL import Image
from scipy import ndimage
from weapons_demon_26 import LOOK
from weapons_hold_23 import ink

K = 640 / 421                                                 # the outlines were read off a smaller picture
BACK = {   # the back edge of the blade, top to bottom. Everything right of it is power
 'Red 4': [(234, 0), (226, 80), (211, 200), (212, 300), (224, 366), (262, 372), (268, 430), (262, 478), (290, 505)],
 'Blue 5': [(203, 0), (214, 100), (226, 200), (234, 330), (244, 405), (254, 500), (262, 562)],
}
WORDS = {
 'Red 4': 'One black and red fantasy demon dagger. The back edge of its red blade is solid black and gives off only a few small short thin wisps of black smoke, very little smoke, calm. Plain light gray background. ',
 'Blue 5': 'One white and light blue fantasy dagger. The back edge of its light ice blue blade is a thin white hot line with only three tiny short jagged sparks, very little lightning, calm. Plain light gray background. ',
}
def calm(im, n, seed, size=.36, strength=.5):
    a = np.asarray(im).astype(float); h, w, _ = a.shape; ys, xs = np.array([y * K for _, y in BACK[n]]), np.array([x * K for x, _ in BACK[n]]); y = np.arange(h); edge = np.interp(y, ys, xs); live = (y <= ys[-1])[:, None]
    x = np.arange(w)[None].repeat(h, 0); src = np.where(live & (x > edge[:, None]), edge[:, None] + (x - edge[:, None]) / size, x); page = np.median(a[:, :20].reshape(-1, 3), 0)
    small = np.stack([ndimage.map_coordinates(a[..., c], [y[:, None].repeat(w, 1), src], order=1, cval=page[c]) for c in range(3)], -1); small = Image.fromarray(small.astype('uint8'))
    m = Image.fromarray(((live & (x > edge[:, None] - 6) & (x < edge[:, None] + (w - edge[:, None]) * size + 14)) * 255).astype('uint8')); return small, ink(small, m, WORDS[n] + LOOK, seed, strength)

if __name__ == '__main__':
    src, out, seeds = sys.argv[1], sys.argv[2], sys.argv[3].split(',')
    for n in sys.argv[4:] or BACK:
        im = Image.open(os.path.join(src, n + '.png')).convert('RGB')
        for s in seeds: small, new = calm(im, n, int(s)); small.save(os.path.join(out, n + ' small.png')); new.save(os.path.join(out, f'{n} s{s}.png')); print(n, s, flush=True)
