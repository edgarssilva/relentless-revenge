"""Revenge 02, new poses from words only: the last strike.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy python strike_10.py out_dir 2,3 [Z1 ...]        needs serve.sh
    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy python strike_10.py lit Z1 in.png out.png          the glowing line around a finished one
"""
import os, sys, time
import numpy as np
from PIL import Image, ImageFilter
from sketch_round_09 import P as ROUND9, ask
from revenge_10 import ink, outline

BASE = ROUND9['W2'][2].replace('very long ragged strips one of them with a big faded picture of a simple broken crown, stream out behind him to one side', 'plain gray cloth with nothing on it, very long ragged strips stream out straight behind him')
IDEA = BASE[BASE.index('his hair turns'):BASE.index(' One full-body')]; POSE = 'Low wide fighting stance, leaning forward, one knee bent. Three-quarter view from slightly above'
def pose(idea, stance): t = BASE.replace(IDEA, idea).replace(POSE, stance); assert t != BASE; return t
Z = {'Z1': ('The last strike', pose("the last strike. He flies forward across the page like an arrow and stabs one big dagger straight ahead. Long flat trails of glowing pale blue light stream backward from his eyes and from the blade, straight lines like speed. His short black spiky hair is blown flat backward.", "Side view, body stretched out in one long low diagonal line, one arm thrust forward with the dagger, the other arm pulled back, back leg stretched far behind him")),
     'Z2': ('Ribbons strike', pose("many long black ribbons with thin glowing pale blue edges burst out of his torn cloak and curve around him like whips. His eyes burn, flames of pale blue light burst out of them past his face. His short black spiky hair stands up.", "He drops down from a jump with both daggers raised above his shoulders, knees bent, seen from slightly above"))}

def lit(im):
    """The black of the ink is darker than the page, so the figure is everything that is not page."""
    im = im.convert('RGB'); a = np.asarray(im.filter(ImageFilter.MedianFilter(5))).astype(int); page = np.median(a.reshape(-1, 3), 0); fig = Image.fromarray(((np.abs(a - page).max(-1) > 13) * 255).astype('uint8'))
    fig = fig.filter(ImageFilter.MaxFilter(7)).filter(ImageFilter.MinFilter(13)).filter(ImageFilter.MaxFilter(7)); a = np.asarray(im).astype(float); up = np.where((np.abs(a - page).max(-1) > 13)[..., None] & (a > page), page + (a - page) * 1.9, a)       # and lift the gray cloth
    return outline(Image.fromarray(np.clip(up, 0, 245).astype('uint8')), fig)

if __name__ == '__main__':
    if sys.argv[1] == 'lit': n, a, b = sys.argv[2:5]; ink(lit(Image.open(a)), '', .26, text=Z[n][1] + ' A thin glowing pale blue line runs around his whole body.').save(b); sys.exit()
    out = sys.argv[1]; os.makedirs(out, exist_ok=True)
    for s in map(int, sys.argv[2].split(',')):
        for n in sys.argv[3:] or Z: t = time.time(); open(os.path.join(out, f'{n}_{s}.png'), 'wb').write(ask(Z[n][1], s)); print(n, s, round(time.time() - t, 1), 's', flush=True)
