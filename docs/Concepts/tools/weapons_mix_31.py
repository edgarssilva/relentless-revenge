"""Weapon 07: Blue 7 and Blue 11 in one blade: the wave of Blue 11 but straighter, with the bolt of Blue 7 in the middle.

    ~/.local/share/sketch-model/serve.sh                       (in another terminal)
    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python weapons_mix_31.py out_dir ["Blue 17" ...]
The two real drawings are put together first, then Krea 2 draws over them so they become one weapon.
"""
import base64, io, json, os, sys, urllib.request
import numpy as np
from PIL import Image
from scipy import ndimage
from weapons_blues_30 import CLAW, COLOR, LOOK, START

DRAWN = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../Media/Weapon 06/Drawn')
BOLT = 'one thick bright white zigzag lightning bolt glows inside the middle of the blade and runs all the way from the guard to the point'
FLAME = 'a jagged white guard of flame-shaped spikes that lick up over the bottom of the blade'
WAVE = 'a very wide nearly straight blade with softly waving edges like a kris dagger, only two shallow curves, ending in a sharp point, '
HAND = 'a white dragon hand with long claws that clutches the bottom of the blade'
M = {   # name, how much straighter than Blue 11 (0 is as wavy, 1 is straight), what holds it, how much of the paper it fills, seed
 'Blue 16': ('Almost straight', .9, FLAME, .94, 3),
 'Blue 17': ('Soft wave', .9, FLAME, .94, 2),
 'Blue 18': ('More wave', .35, FLAME, 1, 2),
 'Blue 19': ('In the claw', .9, HAND, .94, 2),
}
DEEP = 'the whole blade is bright saturated light ice blue with darker blue shadows'
def prompt(n): return START.format(blade=WAVE + BOLT, guard=M[n][2], grip=CLAW) + COLOR.replace(DEEP, 'the whole blade is rich medium ice blue with deep blue shadows') + LOOK.replace('each blade', 'the blade').replace('The blades look', 'The blade looks')

# ---- the real mix ----
MID = [(0, 392), (40, 350), (100, 295), (200, 262), (280, 268), (380, 312), (480, 332), (580, 318), (680, 322), (760, 330), (900, 350), (1216, 350)]      # (row, middle of the blade) of Blue 11
def mixed(less=.75):
    """Blue 11 with its middle pulled toward a straight line, and the bolt of Blue 7 on that line. less: 0 is as wavy as Blue 11, 1 is straight."""
    im = Image.open(os.path.join(DRAWN, 'Blue 11.png')).convert('RGB'); a = np.asarray(im).astype(float); h, w, _ = a.shape; y, x = np.mgrid[:h, :w].astype(float); mid = np.interp(np.arange(h), *zip(*MID)); mid = ndimage.gaussian_filter1d(mid, 14, mode='nearest')
    line = np.interp(np.arange(h), [0, 760, h], [352, 330, 330]); move = (line - mid) * less * np.interp(np.arange(h), [0, 640, 800], [1, 1, 0]); a = np.stack([ndimage.map_coordinates(a[..., c], [y, x - move[:, None]], order=1, mode='nearest') for c in range(3)], -1)
    b = np.asarray(Image.open(os.path.join(DRAWN, 'Blue 7.png')).convert('RGB')).astype(float); on = (b.min(-1) > 232); on[:150] = on[690:] = False; box = (x > np.interp(y[:, 0], [150, 330, 480, 690], [338, 296, 312, 292])[:, None]) & (x < np.interp(y[:, 0], [150, 330, 480, 690], [362, 352, 372, 350])[:, None]); on &= box
    n, _ = ndimage.label(on); s = np.bincount(n.ravel()); s[0] = 0; on = (n == s.argmax()).astype(float); top, low = 70, 760      # the bolt, longer and a bit thicker, along the new middle
    src = (y - top) / (low - top) * 540 + 150; now = mid + move; sx = (x - now[:, None]) / 1.35 + np.interp(src[:, 0], [150, 690], [350, 322])[:, None]; bolt = ndimage.map_coordinates(on, [src, sx], order=1) * (y > top) * (y < low)
    blade = (a[..., 2] - a[..., 0] > 18); blade = ndimage.binary_closing(blade, iterations=2); bolt = np.clip(bolt * 1.4, 0, 1) * blade; glow = np.clip(ndimage.gaussian_filter(bolt, 9) * 1.1, 0, 1) * blade
    a = a * (1 - glow[..., None] * .45) + np.array([40, 130, 225]) * glow[..., None] * .45; a = a * (1 - bolt[..., None]) + 255 * bolt[..., None]; return Image.fromarray(a.clip(0, 255).astype('uint8'))
def claw(im):
    """The mixed blade in the claw of Blue 7 instead of the flames of Blue 11."""
    b = np.asarray(Image.open(os.path.join(DRAWN, 'Blue 7.png')).convert('RGB')).astype(float); y = np.arange(len(b))[:, None]; page = np.median(b[:, :20].reshape(-1, 3), 0); tint = b[..., 2] - b[..., 0]
    hand = (np.abs(b - page).max(-1) > 14) & (tint < 48) & (y > 572); hand = ndimage.binary_opening(hand, iterations=2); n, _ = ndimage.label(hand); k = np.bincount(n.ravel()); k[0] = 0; hand = ndimage.binary_fill_holes(ndimage.binary_closing(n == k.argmax(), iterations=3))
    a = np.asarray(im).astype(float).copy(); x = np.arange(a.shape[1])[None]; a[(y > 585) & ((x > 424) | (x < 232))] = page; a[(y > 790) & (x > 0)] = page      # no flames, no old grip
    return Image.fromarray(np.where(hand[..., None], b, a).clip(0, 255).astype('uint8'))
def room(im, k):
    if k == 1: return im
    s = Image.new('RGB', im.size, im.getpixel((8, 8))); t = im.resize((round(im.width * k), round(im.height * k)), Image.LANCZOS); s.paste(t, ((im.width - t.width) // 2, im.height - t.height - 12)); return s
def redraw(im, words, strength, seed):
    png = lambda i: (lambda b: (i.save(b, 'PNG'), base64.b64encode(b.getvalue()).decode())[1])(io.BytesIO()); body = dict(prompt=words, init_images=[png(im)], mask=png(Image.new('L', im.size, 255)), denoising_strength=strength, width=im.width, height=im.height, steps=8, cfg_scale=1.0, seed=seed, batch_size=1, sampler_name='euler')
    r = urllib.request.Request('http://127.0.0.1:7861/sdapi/v1/img2img', json.dumps(body).encode(), {'Content-Type': 'application/json'}); return Image.open(io.BytesIO(base64.b64decode(json.load(urllib.request.urlopen(r, timeout=300))['images'][0].split(',')[-1]))).convert('RGB')

if __name__ == '__main__':
    out = sys.argv[1]; os.makedirs(out, exist_ok=True)
    for n in sys.argv[2:] or M: _, less, base, size, seed = M[n]; im = mixed(less); redraw(room(claw(im) if base == HAND else im, size), prompt(n), .5, seed).save(os.path.join(out, n + '.png')); print(n, flush=True)
