"""Color study: take the color key drawing, give every part exact colors from the game palette, and show it big, at game size and on the floors.

    uv run -q --with pillow --with numpy python recolor_06.py "../../Archive/Media/Player 06"
Reads Color key.png there. Every color below is a swatch from src/rendering/palette.rs, in shadow, body, light order.
"""
import sys, os
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from sheet_03 import font
from floors_05 import SPOTS, DOCS

KEY = {'outer': (235, 0, 0), 'lining': (255, 215, 0), 'coat': (0, 95, 215), 'metal': (0, 205, 30), 'blade': (140, 0, 230), 'white': (250, 250, 250)}
PARTS = ['outer', 'lining', 'coat', 'metal', 'blade', 'hair', 'face', 'lining2']
INK = '140019'
BLACK, BLACK2 = '140019 21182E 35283F', '21182E 272B3B 383E50'
STEEL, PALE, SNOW = '4A5365 7D8B98 A2ACB0', '7D8B98 A2ACB0 D1DFFF', 'A2ACB0 D1DFFF D1DFFF'
SKIN = '985853 D69E79 D69E79'
def look(outer, lining, lining2=None, coat=BLACK2, metal=STEEL, blade=PALE, hair=SNOW, face=SKIN): return dict(outer=outer, lining=lining, lining2=lining2 or lining, coat=coat, metal=metal, blade=blade, hair=hair, face=face)
ICE = '626E80 9CB6F4 D1DFFF'
LOOKS = {
    'H1': ('Black and ice', look(BLACK, ICE)),
    'H2': ('Black and royal blue', look(BLACK, '293F7E 3F5CB3 5D7EE0')),
    'H3': ('Black and sea green', look(BLACK, '195159 52AF9F 93DFBF')),
    'H4': ('Black and violet', look(BLACK, '523772 8055AD B989E6')),
    'H5': ('Black and red', look(BLACK, '541522 9C2633 EA3B42')),
    'H6': ('Pale cloak, black coat', look(PALE, '21182E 35283F 504057')),
    'H7': ('Red side, ice side', look(BLACK, '541522 9C2633 EA3B42', ICE)),
    'H8': ('Soft gray, as a warning', look('272B3B 383E50 4A5365', '4A5365 626E80 7D8B98', coat='383E50 4A5365 626E80', hair='626E80 7D8B98 A2ACB0')),
}
rgb = lambda h: np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], float)

def shift(m, dx, dy):
    """True where the pixel dx, dy away is inside m."""
    out = np.zeros_like(m); h, w = m.shape
    out[max(0, -dy):h - max(0, dy), max(0, -dx):w - max(0, dx)] = m[max(0, dy):h - max(0, -dy), max(0, dx):w - max(0, -dx)]
    return out

def blob(mask, seed):
    im = Image.fromarray((mask * 255).astype('uint8')).copy(); ImageDraw.floodfill(im, seed, 128); return np.asarray(im) == 128

def whites(white):
    """Hair, face and hands are all white in the key. Hair is the biggest patch near the top, the face is the next one below it, the rest are hands."""
    left, found = white.copy(), []
    while len(found) < 12:
        ys, xs = np.where(left)
        if not len(ys): break
        b = blob(left, (int(xs[0]), int(ys[0]))); left &= ~b
        if b.sum() > 250: found.append((int(b.sum()), int(np.where(b)[0].mean()), b))
    none = np.zeros_like(white); top = sorted((f for f in found if f[1] < white.shape[0] * .33), key=lambda f: -f[0])
    hair = top[0] if top else (0, 0, none); face = max((f for f in top[1:] if f[1] > hair[1]), key=lambda f: f[0], default=(0, 0, none)); hands = none.copy()
    for n, y, b in found:
        if b is not hair[2] and b is not face[2]: hands |= b if y > white.shape[0] * .33 else none
    for n, y, b in top[1:]:
        if b is not face[2]: hair[2][b] = True   # loose locks
    return hair[2], face[2], hands

def read(path):
    """Part number and tone (0 shadow, 1 body, 2 light) for each pixel, how much of it is ink, and the figure's shape."""
    im = Image.open(path).convert('RGB'); a = np.asarray(im).astype(float); h, w, _ = a.shape
    page = np.zeros((h, w), bool); near = np.abs(a - a[:10].reshape(-1, 3).mean(0)).max(-1) < 13
    for seed in ((2, 2), (w - 3, 2), (2, h - 3), (w - 3, h - 3)):
        if near[seed[1], seed[0]]: page |= blob(near, seed)
    page |= near & (a.max(-1) - a.min(-1) < 10) & (a.max(-1) < 243)
    body = Image.fromarray(((~page) * 255).astype('uint8')).filter(ImageFilter.MinFilter(5)).filter(ImageFilter.MaxFilter(5)); body = np.asarray(body) > 0
    keys = np.array(list(KEY.values()), float); hue = a / np.maximum(a.max(-1, keepdims=True), 1); khue = keys / keys.max(-1, keepdims=True)
    part = np.abs(hue[:, :, None] - khue).sum(-1).argmin(-1); value = np.clip(a.max(-1) / keys.max(-1)[part], 0, 1); ink = np.clip((.8 - value) / .55, 0, 1)
    white = (a.min(-1) > 236) & body; hair, face, hands = whites(white)
    part[part == 5] = 9; part[hair] = 5; part[face | hands] = 6; part[(ink > .5) | ~body] = 9
    for _ in range(14):      # grow every part under the ink lines around it
        for dx, dy in ((2, 0), (-2, 0), (0, 2), (0, -2)):
            n = np.full_like(part, 9); sy, sx = slice(max(0, dy), h + min(0, dy)), slice(max(0, dx), w + min(0, dx)); ty, tx = slice(max(0, -dy), h + min(0, -dy)), slice(max(0, -dx), w + min(0, -dx)); n[ty, tx] = part[sy, sx]
            part = np.where((part == 9) & body, n, part)
    ink = np.where(part == 9, 1, ink); tone = np.ones((h, w), int)
    for i in range(7):       # light from the upper left
        m = part == i; dark, lit = (44, 26) if i < 3 else (22, 12)
        tone[m & ~shift(m, dark, dark // 2)] = 0; tone[m & shift(m, dark, dark // 2) & ~shift(m, -lit, -lit)] = 2
    outer = part == 0
    tone[(part == 2) & (shift(outer, 0, -46) | shift(outer, -30, -30))] = 0
    ys = np.where((part == 1).any(1))[0]; ys = ys if len(ys) > 1 else np.array([0, h]); yy = np.arange(h)[:, None] * np.ones((1, w)); lining = part == 1; share = (yy - ys[0]) / (ys[-1] - ys[0])
    slope = share - .22 * np.arange(w)[None, :] / w; tone[lining] = np.where(slope < .16, 0, np.where(slope < .72, 1, 2))[lining]
    tone = np.asarray(Image.fromarray(tone.astype('uint8')).filter(ImageFilter.MedianFilter(9))).astype(int)
    part[(part == 1) & (np.arange(w)[None, :] > w * .52)] = 7
    k = np.where(body.sum(1) > 4)[0]; q = np.where(body.sum(0) > 4)[0]; box = (slice(k[0], k[-1] + 1), slice(q[0], q[-1] + 1))
    return part[box], tone[box], ink[box], body[box]

def table(colors): return np.array([[rgb(c) for c in colors[p].split()] for p in PARTS])

def big(fig, colors, page=(222, 222, 226)):
    part, tone, ink, body = fig; flat = table(colors)[np.where(part > 7, 2, part), tone]; k = ink[..., None]
    soft = np.asarray(Image.fromarray((body * 255).astype('uint8')).filter(ImageFilter.GaussianBlur(1)))[..., None] / 255
    out = (flat * (1 - k) + rgb(INK) * k); return Image.fromarray((out * soft + np.array(page) * (1 - soft)).astype('uint8'))

def tiny(fig, colors, tall):
    """The figure as real pixels: each pixel takes the part and tone that fills most of it, so only palette colors appear."""
    part, tone, ink, body = fig; h, w = part.shape; c = h / tall; wide = int(np.ceil(w / c)); T = table(colors); out = np.zeros((tall, wide, 4), 'uint8')
    for y in range(tall):
        for x in range(wide):
            s = (slice(int(y * c), int((y + 1) * c)), slice(int(x * c), min(w, int((x + 1) * c)))); b = body[s]
            if b.size == 0 or b.mean() < .5: continue
            line = (ink[s] > .5) & b
            if line.sum() > .58 * b.sum(): out[y, x] = (*rgb(INK), 255); continue
            n = np.bincount((np.where(part[s] > 7, 2, part[s]) * 3 + tone[s])[b & ~line], minlength=24).argmax(); out[y, x] = (*T[n // 3, n % 3], 255)
    return Image.fromarray(out)

RIM = '9CB6F4'   # swatch 36, PLAYER_RIM in outlines.wesl
def edged(fig, rim=RIM):
    """The game's own outline: one dark pixel all around, then a pale blue pixel on the lit side."""
    a = np.zeros((fig.height + 4, fig.width + 4, 4), 'uint8'); a[2:-2, 2:-2] = np.asarray(fig); on = a[..., 3] > 0; out = a.copy()
    near = np.zeros_like(on); lit = np.zeros_like(on)
    for dx in range(-2, 3):
        for dy in range(-2, 3):
            if 0 < dx * dx + dy * dy <= 2: near |= shift(on, dx, dy)
            elif 4 <= dx * dx + dy * dy <= 5 and (dx * .6 + dy * .8) / np.hypot(dx, dy) >= .38: lit |= shift(on, dx, dy)
    out[lit & ~near & ~on] = (*rgb(rim), 255); out[near & ~on] = (*rgb(INK), 255); return Image.fromarray(out)

def lab(c):
    c = np.asarray(c, float) / 255; c = np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4)
    m = np.cbrt(c @ np.array([[.4122214708, .2119034982, .0883024619], [.5363325363, .6806995451, .2817188376], [.0514459929, .1073969566, .6299787005]]))
    return m @ np.array([[.2104542553, 1.9779984951, .0259040371], [.7936177850, -2.4285922050, .7827717662], [-.0040720468, .4505937099, -.8086757660]])

def place(view, spot, fig, W=80, H=68):
    x, y = spot; t = view.crop((x - W // 2, y - H // 2, x - W // 2 + W, y - H // 2 + H)); bare = np.asarray(t).copy()
    sh = Image.new('L', t.size, 0); ImageDraw.Draw(sh).ellipse((W // 2 - 14, H - 12, W // 2 + 14, H - 3), fill=110); t.paste((8, 8, 14), (0, 0), sh)
    at = ((W - fig.width) // 2, H - 6 - fig.height); t.paste(fig, at, fig); a = np.asarray(fig); on = a[..., 3] > 0
    floor = np.median(lab(bare[at[1]:at[1] + fig.height, at[0]:at[0] + fig.width].reshape(-1, 3)), 0)
    return t, float(100 * np.linalg.norm(lab(a[on][:, :3]) - floor, axis=1).mean())

POWERS = {   # the inside of the cloak takes the color of the kingdom he just stole from
    'Start': (ICE, 'Fallen Keep'), 'After the Choir': ('195159 52AF9F 93DFBF', 'Kiln'), 'After the Kiln': ('99421E E47C29 FFB343', 'Inverted Crown'),
    'After the Crown': ('523772 8055AD B989E6', 'Bleeding Cathedral'), 'After the Cathedral': ('541522 9C2633 EA3B42', 'Frozen Crypt'),
    'After the Crypt': ('293F7E 5D7EE0 9CB6F4', 'Rotten Garden'), 'Revenge': ('9CB6F4 D1DFFF D1DFFF', 'Rotten Garden')}

def powers(fig, d):
    Z = 3; w, h = 80 * Z, 68 * Z; page = Image.new('RGB', (10 + 7 * (w + 6), h + 72), (28, 28, 32)); dr = ImageDraw.Draw(page)
    for i, (name, (colors, floor)) in enumerate(POWERS.items()):
        view = Image.open(os.path.join(DOCS, 'Game/Media/Places', floor + ' view.png')).convert('RGB'); hero = edged(tiny(fig, look(BLACK, colors), 56), 'D1DFFF' if name == 'Revenge' else RIM)
        t, n = place(view, SPOTS[floor], hero); x = 8 + i * (w + 6); page.paste(t.resize((w, h), Image.NEAREST), (x, 8))
        dr.text((x + 4, h + 14), name, font=font(17), fill=(240, 240, 240)); dr.text((x + 4, h + 38), 'on ' + floor, font=font(14), fill=(170, 170, 178))
    page.save(os.path.join(d, 'Stolen powers.png')); print('Powers', page.size)

def lightness(d):
    """How light the floors are, and where each of his colors sits next to them. 0 is black, 100 is white."""
    W, L, R = 1200, 300, 40; X = lambda v: L + (W - L - R) * v / 100; row = 34; bg = (28, 28, 32); page = Image.new('RGB', (W, 730), bg); dr = ImageDraw.Draw(page); f, g = font(17), font(15)
    floors = {}
    for name, (x, y) in SPOTS.items():
        a = np.asarray(Image.open(os.path.join(DOCS, 'Game/Media/Places', name + ' view.png')).convert('RGB'))[max(0, y - 34):y + 34, x - 40:x + 40]; floors[name] = np.percentile(lab(a.reshape(-1, 3))[:, 0] * 100, [10, 50, 90])
    lo, hi = min(v[0] for v in floors.values()), max(v[2] for v in floors.values()); dr.text((20, 16), 'Where the floors sit, from black to white', font=font(22), fill=(240, 240, 240))
    top, end = 62, 690; dr.rectangle((X(lo), top, X(hi), end), fill=(42, 42, 48)); dr.text((X(lo) + 8, top + 6), 'the floors live in here', font=g, fill=(170, 170, 178))
    for v in range(0, 101, 20): dr.line((X(v), end, X(v), end + 6), fill=(110, 110, 118)); dr.text((X(v), end + 10), {0: '0 black', 100: '100 white'}.get(v, str(v)), font=g, fill=(170, 170, 178), anchor='ra' if v == 100 else 'ma')
    y = top + 34
    for name, (a, m, b) in floors.items():
        dr.text((20, y + 4), name, font=f, fill=(200, 200, 208)); dr.rounded_rectangle((X(a), y + 6, X(b), y + 20), 4, fill=(120, 124, 136)); dr.ellipse((X(m) - 6, y + 7, X(m) + 6, y + 19), fill=(235, 235, 240), outline=bg, width=2); y += row
    y += 14; dr.line((20, y, W - R, y), fill=(60, 60, 68)); y += 14
    for name, colors in (('Black cloak', BLACK), ('Black coat', BLACK2), ('Ice inside', ICE), ('White hair', SNOW), ('Boots and guards', STEEL), ('Soft gray (H8)', '272B3B 383E50 4A5365'), ('Red inside (H5)', '541522 9C2633 EA3B42')):
        dr.text((20, y + 6), name, font=f, fill=(200, 200, 208))
        for h in dict.fromkeys(colors.split()): v = lab(rgb(h)[None])[0, 0] * 100; dr.rounded_rectangle((X(v) - 12, y + 2, X(v) + 12, y + 26), 4, fill='#' + h, outline=(200, 200, 208), width=2)
        y += row + 6
    page.save(os.path.join(d, 'Light and dark.png')); print({k: [round(n) for n in v] for k, v in floors.items()}, round(lo), round(hi))

def ramps(d):
    """The same four steps made the beginner way and the way the game's own palette does it."""
    page = Image.new('RGB', (1000, 262), (28, 28, 32)); dr = ImageDraw.Draw(page)
    for i, (title, note, cs) in enumerate((('Only darker and lighter', 'flat and dull', '193838 285959 4FB0B0 64DEDE'), ('The color also drifts', 'shadows go blue, lights go mint. From our palette', '102637 195159 52AF9F 93DFBF'))):
        x = 16 + i * 496; dr.text((x, 12), title, font=font(20), fill=(240, 240, 240)); dr.text((x, 40), note, font=font(15), fill=(170, 170, 178))
        for k, h in enumerate(cs.split()): dr.rectangle((x + k * 116, 72, x + k * 116 + 115, 246), fill='#' + h)
    page.save(os.path.join(d, 'Ramps.png'))

def main(d):
    fig = read(os.path.join(d, 'Color key.png')); f, g, s = font(24), font(17), font(15); bg = (28, 28, 32); codes = list(LOOKS)
    pics = {c: big(fig, LOOKS[c][1]) for c in codes}; W, H, gap = 420, 560, 10; cols = 4; rows = 2
    page = Image.new('RGB', (cols * (W + gap) + gap, rows * (H + 118 + gap) + gap), bg); dr = ImageDraw.Draw(page)
    for i, c in enumerate(codes):
        x, y = gap + (i % cols) * (W + gap), gap + (i // cols) * (H + 118 + gap); page.paste((222, 222, 226), (x, y, x + W, y + H)); im = pics[c].copy(); im.thumbnail((W - 20, H - 20), Image.LANCZOS); page.paste(im, (x + 10, y + H - 10 - im.height))
        p = edged(tiny(fig, LOOKS[c][1], 68)); p = p.resize((p.width * 2, p.height * 2), Image.NEAREST); page.paste((92, 94, 104), (x + W - p.width - 12, y, x + W, y + p.height + 12)); page.paste(p, (x + W - p.width - 6, y + 6), p)
        dr.text((x + 4, y + H + 5), f'{c}  {LOOKS[c][0]}', font=f, fill=(240, 240, 240)); q = x + 4
        for part in ('outer', 'coat', 'lining', 'metal', 'hair'):
            for k, h in enumerate(LOOKS[c][1][part].split()): dr.rectangle((q + k * 25, y + H + 42, q + k * 25 + 24, y + H + 74), fill='#' + h, outline=(70, 70, 78))
            dr.text((q, y + H + 80), {'outer': 'cloak', 'lining': 'inside', 'metal': 'boots'}.get(part, part), font=s, fill=(170, 170, 178)); q += 83
    page.save(os.path.join(d, 'Colors.png')); print('Colors', page.size)
    Z = 3; cw, ch = 80 * Z + 6, 68 * Z + 6; page = Image.new('RGB', (118 + len(codes) * cw, 40 + 7 * ch + 36), bg); dr = ImageDraw.Draw(page); score = {c: [] for c in codes}
    minis = {c: edged(tiny(fig, LOOKS[c][1], 56)) for c in codes}
    for i, c in enumerate(codes): dr.text((118 + i * cw + 4, 9), f'{c} {LOOKS[c][0]}'[:26], font=s, fill=(235, 235, 235))
    for r, (name, spot) in enumerate(SPOTS.items()):
        view = Image.open(os.path.join(DOCS, 'Game/Media/Places', name + ' view.png')).convert('RGB')
        for k, word in enumerate(name.split()): dr.text((8, 40 + r * ch + 70 + k * 24), word, font=f if len(word) < 8 else g, fill=(200, 200, 208))
        for i, c in enumerate(codes):
            t, n = place(view, spot, minis[c]); score[c].append(n); page.paste(t.resize((80 * Z, 68 * Z), Image.NEAREST), (118 + i * cw, 40 + r * ch))
    for i, c in enumerate(codes): dr.text((118 + i * cw + 4, 40 + 7 * ch + 4), f'contrast {min(score[c]):.0f} to {max(score[c]):.0f}', font=g, fill=(235, 235, 235))
    page.save(os.path.join(d, 'Colors on floors.png')); print('Floors', page.size)
    powers(fig, d); lightness(d); ramps(d)
    for c in codes: print(c, LOOKS[c][0], ' '.join(f'{n:.0f}' for n in score[c]), 'mean', round(np.mean(score[c])), 'colors', len({h for p in PARTS for h in LOOKS[c][1][p].split()} | {INK}))

if __name__ == '__main__': main(sys.argv[1])
