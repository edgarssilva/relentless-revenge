"""Weapon 06: Red 6 in darker reds. The drawing stays the same, only its red and its light change, and its smoke is really see-through."""
import os
import numpy as np
from PIL import Image
import weapons_demon_sheet_26 as demon

# name: what it is, the big red, the light side of the blade, the color of its light, how strong the light is
DARK = {
 'Red 6':  ('as you saw it', None, None, (255, 40, 40), .75),
 'Dark 1': ('a bit darker', (186, 20, 30), (232, 70, 70), (210, 26, 34), .55),
 'Dark 2': ('blood red', (146, 14, 26), (196, 40, 46), (170, 18, 30), .45),
 'Dark 3': ('only the edge is red', (62, 8, 16), (190, 30, 40), (160, 16, 28), .4),
}
BACK = [(363, 0), (355, 50), (350, 100), (349, 300), (362, 450), (384, 600)]      # the back of the blade. Right of it are only smoke and loose pieces
def ash(im, name):
    """Every red in the drawing by how light it is: pink becomes the light red, full red becomes the big red, shadows and black stay."""
    _, big, light, _, _ = DARK[name]
    if big is None: return im
    a = np.asarray(im.convert('RGB')).astype(float); r, low = a[..., 0], a[..., 1:].max(-1); red = np.clip((r - low - 25) / 45, 0, 1)[..., None]; v = np.clip(r / 250, 0, 1)[..., None]; pale = np.clip((low - 45) / 105, 0, 1)[..., None]
    return Image.fromarray((a * (1 - red) + (np.array(big) * (1 - pale) + np.array(light) * pale) * v * red).clip(0, 255).astype('uint8'))
def blade(d, name, side=0):
    """Red 6 cut out, in one of the reds. Its smoke lets the floor through and fades before the end of the paper."""
    im = Image.open(os.path.join(d, 'Drawn/Red 6.png')).convert('RGB'); a = np.asarray(im).astype(float); h, w, _ = a.shape; y, x = np.mgrid[:h, :w]; page = np.median(a[:, :20, 0]); back = np.interp(np.arange(h), [q for _, q in BACK], [q for q, _ in BACK])[:, None]
    smoke = (x > back) & (y < 540); see = np.clip((1 - a[..., 0] / page) * 1.25 - .08, 0, 1) * np.clip(y / 70, 0, 1) * np.clip((w - x) / 70, 0, 1); solid = np.where(smoke, see, 1); col = np.asarray(ash(im, name)).astype(float); col[smoke] = np.minimum(col[smoke], 26)
    c, = demon.cut(im, (side,), None, Image.fromarray(col.astype('uint8'))); k, = demon.cut(im, (side,), None, Image.fromarray((solid * 255).astype('uint8')).convert('RGB')); al = np.asarray(c.getchannel('A')).astype(float) * np.asarray(k.convert('L')) / 255; c.putalpha(Image.fromarray(al.astype('uint8'))); return c
def light(name): demon.RED = DARK[name][3]; return DARK[name][4]
