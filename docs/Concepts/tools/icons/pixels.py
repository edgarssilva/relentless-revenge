"""Big drawing in, game pixels out. cut() removes the page, small() makes an n x n picture in the game's own colors."""
import numpy as np
from PIL import Image, ImageDraw
from pathlib import Path
import re
YAML = Path('/home/edgarssilva/repos/relentless-revenge/assets/colors.yaml').read_text()
HEX = lambda h: np.array([int(h[i:i+2], 16) for i in (0, 2, 4)], float)
def tones(*names):
    pal = YAML[YAML.index('\npalette:'):YAML.index('\nmaterials:')]; out = ['140019', '0b0710']
    for n in names: out += re.findall(r'#([0-9a-fA-F]{6})', re.search(rf'\n  {n}: (.*)', pal).group(1))
    return out
SETS = {'red': tones('ink', 'crimson') + ['f4ecf0'], 'blue': tones('slate', 'cobalt') + ['ffffff'], 'both': tones('ink', 'violet') + ['e6d5f5', 'ffffff'],
        'item': tones('ink', 'slate', 'rust', 'violet', 'cobalt') + ['8f5c30', 'd9a150', 'f2dfab', 'c0a64e', '7a4a2a', 'ffffff']}
def lab(c):
    c = np.asarray(c, float) / 255; c = np.where(c > .04045, ((c + .055) / 1.055) ** 2.4, c / 12.92)
    l = np.cbrt(c @ np.array([[.4122, .5363, .0515], [.2119, .6807, .1074], [.0883, .2817, .63]]).T)
    return l @ np.array([[.2105, .7936, -.0041], [1.978, -2.4286, .4506], [.0259, .7828, -.8087]]).T
def cut(path, near=26):
    im = Image.open(path).convert('RGB'); w, h = im.size; key = (1, 255, 2); f = im.copy()
    for p in [(x, y) for x in range(2, w, 40) for y in (2, h - 3)] + [(x, y) for y in range(2, h, 40) for x in (2, w - 3)]:
        if f.getpixel(p) != key: ImageDraw.floodfill(f, p, key, thresh=near)
    a = np.asarray(im).astype(int); page = (np.asarray(f) == key).all(-1)
    gray = (a.max(-1) - a.min(-1) < 34) & (a.mean(-1) > 88) & (a.mean(-1) < 226)    # its shadow on the ground: gray that touches the page
    for _ in range(400):
        g = page.copy(); g[1:] |= page[:-1]; g[:-1] |= page[1:]; g[:, 1:] |= page[:, :-1]; g[:, :-1] |= page[:, 1:]; g = page | (g & gray)
        if (g == page).all(): break
        page = g
    m = ~page; ys, xs = np.where(m)
    box = (xs.min(), ys.min(), xs.max() + 1, ys.max() + 1); s = max(box[2] - box[0], box[3] - box[1])
    a = np.dstack([np.asarray(im), m * 255]).astype('uint8'); o = Image.new('RGBA', (s, s))
    o.paste(Image.fromarray(a).crop(box), ((s - box[2] + box[0]) // 2, (s - box[3] + box[1]) // 2)); return o
def small(big, n, kind, edge=True, punch=1.15):
    """Every pixel takes the color that is most common in its square, so nothing turns to mud."""
    k = 8; a = np.asarray(big.resize((n * k, n * k), Image.BOX)).astype(float); pal = np.array([HEX(h) for h in SETS[kind]]); P = lab(pal)
    rgb = np.clip((a[..., :3] - 128) * punch + 128, 0, 255); d = ((lab(rgb)[:, :, None] - P) ** 2 * np.array([1, 1.6, 1.6])).sum(-1); idx = d.argmin(-1); L = P[:, 0]
    out = np.zeros((n + 2, n + 2, 4), 'uint8')
    for y in range(n):
        for x in range(n):
            q = a[y*k:(y+1)*k, x*k:(x+1)*k, 3] > 128
            if q.mean() < .45: continue
            v = np.bincount(idx[y*k:(y+1)*k, x*k:(x+1)*k][q], minlength=len(pal)).astype(float)
            v *= 1 + .5 * (L > .75) # small lights survive
            out[y + 1, x + 1] = (*pal[v.argmax()].astype(int), 255)
    if edge:
        on = out[..., 3] > 0; ring = np.zeros_like(on)
        ring[1:] |= on[:-1]; ring[:-1] |= on[1:]; ring[:, 1:] |= on[:, :-1]; ring[:, :-1] |= on[:, 1:]
        out[ring & ~on] = (0x14, 0, 0x19, 255)
    return Image.fromarray(out)
