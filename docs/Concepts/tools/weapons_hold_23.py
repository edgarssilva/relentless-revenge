"""Weapon 01: every weapon in the same two hands. He is the finished drawing "front hit3" from Moves 03, with his old daggers taken out once.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python weapons_hold_23.py empty out_dir seed                 (needs serve.sh; paints his fists closed around nothing)
    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python weapons_hold_23.py hold "empty 1.png" pairs_dir out_dir ["Weapon 3" ...]
    ... python weapons_hold_23.py split "Weapon 5 s1.png" 411 "Weapon 5.png"       (needs serve.sh)
    ... python weapons_hold_23.py fork "Weapon 7.png" .5                           (needs serve.sh)
    ... python weapons_hold_23.py bolt handle.png knife.png "Weapon 12.png" .4     (needs serve.sh)
"""
import base64, io, json, os, sys, urllib.request
import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter
from scipy import ndimage

HERE = os.path.dirname(os.path.abspath(__file__)); HIT3 = os.path.join(HERE, '../../Media/Moves 03/Drawings/front hit3.png')
SKIN, INK = (208, 208, 212), (8, 8, 8)
# the old dagger, then the part of the fist its guard was hiding
OLD = {'L': [[(196, 552), (222, 550), (222, 580), (204, 592)], [(120, 586), (168, 584), (178, 640), (100, 760), (0, 775), (0, 735), (110, 640)]],
       'R': [[(874, 578), (900, 580), (908, 594), (906, 622), (878, 616)], [(918, 674), (955, 618), (992, 628), (1100, 740), (1100, 860), (1030, 860), (940, 700)]]}
FIST = {'L': ([(140, 582), (168, 588), (176, 620), (160, 630), (142, 622), (130, 606), (126, 594)], [[(140, 580), (126, 594), (130, 608), (142, 624), (160, 632), (176, 622)], [(134, 600), (152, 596)], [(142, 614), (160, 606)], [(198, 556), (201, 610)]]),
        'R': ([(952, 622), (972, 622), (980, 636), (968, 654), (950, 668), (930, 672), (926, 660)], [[(966, 616), (982, 636), (970, 654), (950, 670), (930, 674), (918, 666)], [(966, 640), (950, 634)], [(954, 656), (940, 644)], [(906, 590), (904, 620)]])}
BOX = {'L': (20, 460, 340, 780), 'R': (790, 460, 1110, 780)}
REDO = {'L': [(112, 572), (200, 548), (226, 550), (226, 592), (208, 606), (178, 640), (112, 650)], 'R': [(870, 572), (912, 580), (940, 612), (990, 606), (1006, 640), (960, 692), (912, 690), (912, 626), (870, 620)]}

def b64(im): b = io.BytesIO(); im.save(b, 'PNG'); return base64.b64encode(b.getvalue()).decode()
def ink(im, mask, words, seed, strength):
    """Krea 2 redraws only the marked area."""
    body = dict(prompt=words, width=im.width, height=im.height, steps=8, cfg_scale=1.0, seed=seed, batch_size=1, sampler_name='euler', init_images=[b64(im)], mask=b64(mask), denoising_strength=strength)
    r = urllib.request.Request('http://127.0.0.1:7861/sdapi/v1/img2img', json.dumps(body).encode(), {'Content-Type': 'application/json'})
    new = Image.open(io.BytesIO(base64.b64decode(json.load(urllib.request.urlopen(r, timeout=600))['images'][0].split(',')[-1]))).convert('RGB'); return Image.composite(new, im, mask.filter(ImageFilter.GaussianBlur(4)))

def rough():
    im = Image.open(HIT3).convert('RGB'); d = ImageDraw.Draw(im); page = im.getpixel((12, 12))
    for h in 'LR':
        [d.polygon(p, fill=page) for p in OLD[h]]; fill, lines = FIST[h]; d.polygon(fill, fill=SKIN); [d.line(l, fill=INK, width=4, joint='curve') for l in lines]
    return im
def empty(seed, strength=.55):
    im = rough()
    for h in 'LR':
        b = BOX[h]; c = im.crop(b).resize((640, 640), Image.LANCZOS); m = Image.new('L', c.size, 0); ImageDraw.Draw(m).polygon([((x - b[0]) * 2, (y - b[1]) * 2) for x, y in REDO[h]], fill=255)
        c = ink(c, m, 'Black ink and gray wash, loose rough brush strokes, dark Korean action comic. Close-up of one strong bare forearm of a man and his closed clenched fist, the fingers curled tight. The hand is empty, it holds nothing. Pale skin, thick black outlines, empty light gray page.', seed, strength); im.paste(c.resize((320, 320), Image.LANCZOS), b[:2])
    return im

PAD = (330, 40, 230, 110)                                                       # room for long blades: left, top, right, bottom
HAND = {'L': ((168, 592), (-.72, .69)), 'R': ((934, 634), (.66, .75))}         # middle of the fist, where the blade points
# page seen through a loop, in pixels of the drawing; then for each hand: where he grips it (part of the height, part of the width), its whole length on him, turned over or not
HOLD = {
 'Weapon 1': ((), ((.42, .85), 470, True), ((.42, .85), 470, False)),
 'Weapon 2': ((), ((.42, .84), 480, True), ((.42, .84), 480, False)),
 'Weapon 3': ((), ((.7, .78), 470, True), ((.75, .78), 480, False)),
 'Weapon 4': (((198, 674),), ((.2, .84), 480, True), ((.5, .82), 440, False)),
 'Weapon 5': ((), ((.85, .88), 520, False), ((.15, .88), 520, False)),
 'Weapon 6': ((), ((.45, .76), 400, True), ((.4, .76), 420, False)),
 'Weapon 7': ((), ((.5, .84), 500, True), ((.5, .84), 500, False)),
 'Weapon 8': ((), ((.62, .87), 600, False), ((.2, .87), 600, False)),
 'Weapon 9': ((), ((.42, .92), 540, True), ((.5, .92), 540, False)),
 'Weapon 10': ((), ((.84, .5), 520, True), ((.2, .5), 520, True)),
 'Weapon 11': ((), ((.42, .82), 480, True), ((.42, .82), 480, False)),
 'Weapon 12': ((), ((.42, .86), 540, True), ((.5, .82), 440, False)),
}

def redder(im):
    """The same red on every weapon, the one from the game's own palette (9C2633). Deep red sinks into dark floors."""
    a = np.asarray(im).astype(float); r = a[..., 0] - a[..., 1:].max(-1); on = np.clip((r - 14) / 22, 0, 1)[..., None]; k = np.clip(a[..., :1] / max(1, np.percentile(a[..., 0][r > 40], 60)) if (r > 40).any() else a[..., :1], 0, 1.25)
    return Image.fromarray(np.clip(a * (1 - on) + np.array([168., 34, 48]) * k * on, 0, 255).astype('uint8'))
def pieces(im, holes=(), one=False):
    """Both weapons without their page, left one first. Small gaps in the outline are closed first, so pale steel does not leak away."""
    a = np.asarray(im).astype(int); page = np.median(np.concatenate([a[:, :8].reshape(-1, 3), a[:, -8:].reshape(-1, 3)]), 0); ink = ndimage.binary_opening(np.abs(a - page).max(-1) > 20) | (a.max(-1) < 110)
    ids, _ = ndimage.label(ndimage.distance_transform_edt(~ink) > 5); edge = set(np.unique(np.concatenate([ids[0], ids[-1], ids[:, 0], ids[:, -1]]))) | {ids[y, x] for x, y in holes}
    off = ndimage.binary_dilation(np.isin(ids, list(edge - {0})), iterations=6, mask=~ink); n, k = ndimage.label(~off); size = np.bincount(n.ravel()); size[0] = 0; two = np.argsort(size)[-1 if one else -2:]; two = sorted(two, key=lambda i: ndimage.center_of_mass(n == i)[1]); out = []
    for i in two:
        m = Image.fromarray(((n == i) * 255).astype('uint8')); b = m.getbbox(); c = im.crop(b).convert('RGBA'); c.putalpha(m.filter(ImageFilter.GaussianBlur(.8)).crop(b)); c.info['at'] = b[:2]; out.append(c)
    return out
def inked(im, words, seed=1, strength=.4): return ink(im, Image.new('L', im.size, 255), words, seed, strength)
def halves(im, cx, wide=1.7, red=.16):
    """Weapon 5: one drawn sword, cut in two down its middle and pulled apart. The dark half gets a red inner side."""
    page = im.getpixel((12, 12)); w, = pieces(im, one=True); x0 = cx - w.info['at'][0]; w = w.resize((round(w.width * wide), round(w.height * .95)), Image.LANCZOS); x0 = round(x0 * wide); s = Image.new('RGB', im.size, page)
    for part, at, side in ((w.crop((0, 0, x0, w.height)), 250, 1), (w.crop((x0, 0, w.width, w.height)), 540, 0)):
        a = np.asarray(part).copy(); inner = a.shape[1] - 1 if side else 0; d = np.abs(np.arange(a.shape[1]) - inner)[None].repeat(a.shape[0], 0); guard = a.shape[0] * .76
        rows = np.arange(a.shape[0]); knots = np.arange(0, a.shape[0] + 60, 31); jag = np.interp(rows, knots, np.random.default_rng(5).integers(0, 17, len(knots)))[:, None]; rows = rows[:, None]; solid = a[..., 3] > 128
        a[(d < jag), 3] = 0; solid &= d >= jag
        if side: a[(d < jag + red * 170) & (rows < guard) & solid] = (156, 38, 51, 255)
        a[(d < jag + 5) & solid] = (8, 8, 8, 255); part = Image.fromarray(a); s.paste(part, (at - (part.width if side else 0), 20), part)
    return s
def bolt(handle, knife):
    """Weapon 12: a rough of the stolen blade, long crooked lightning out of a broken sword, next to the drawn knife. Krea 2 inks it."""
    s = Image.new('RGB', (832, 832), (225, 225, 225)); d = ImageDraw.Draw(s); w = pieces(knife)[1]; w = w.resize((round(w.width * .84), round(w.height * .84)), Image.LANCZOS); s.paste(w, (600, 822 - w.height), w)
    main = [(190, 560), (176, 470), (206, 440), (170, 330), (212, 300), (190, 190), (232, 160), (236, 24), (262, 176), (226, 210), (252, 318), (214, 350), (250, 456), (232, 480), (250, 560)]
    twigs = [[(178, 470), (120, 392), (112, 330), (138, 384), (196, 440)], [(214, 300), (166, 236), (160, 176), (182, 226), (200, 240)], [(246, 456), (296, 400), (304, 338), (282, 390), (232, 410)], [(252, 318), (292, 262), (296, 214), (278, 250), (240, 268)]]
    for q in twigs + [main]: d.polygon(q, fill=(156, 38, 51)); d.line(q + [q[0]], fill=(8, 8, 8), width=9, joint='curve')
    d.polygon([(200, 556), (192, 480), (222, 440), (190, 336), (230, 306), (208, 200), (238, 170), (236, 206), (214, 216), (238, 320), (204, 346), (236, 452), (212, 484), (222, 556)], fill=(206, 62, 70))
    h = handle.crop((150, 390, 390, 832)); h = pieces(h, one=True)[0]; h = h.resize((round(h.width * .72), round(h.height * .66)), Image.LANCZOS); s.paste(h, (222 - round(h.width * .56), 540), h); return s
def curve(p, n=24):
    """A smooth line through the given points."""
    p = [p[0]] + list(p) + [p[-1]]; out = []
    for a, b, c, d in zip(p, p[1:], p[2:], p[3:]):
        for t in np.linspace(0, 1, n, endpoint=False): out.append(tuple(.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t ** 3) for k in (0, 1)))
    return out + [p[-1]]
def forks():
    """Weapon 7: a rough of two wide open forks, the shape of your Split-Fang from 16 December. Krea 2 inks it."""
    s = Image.new('RGB', (832, 832), (225, 225, 225)); d = ImageDraw.Draw(s)
    for cx, fill, edge, line in ((230, (10, 10, 10), (156, 38, 51), 8), (600, (214, 214, 218), (10, 10, 10), 8)):
        for side, tall in ((-1, 1), (1, .82)):
            q = lambda x, y: (cx + side * x, 590 - y * (tall if y > 150 else 1))
            outer, inner = curve([q(0, 0), q(44, 40), q(80, 190), q(84, 360), q(30, 545)]), curve([q(30, 545), q(44, 370), q(36, 230), q(18, 150), q(0, 128)])
            d.polygon(outer + inner, fill=fill); d.line(outer, fill=(8, 8, 8), width=line, joint='curve'); d.line(inner, fill=edge, width=20, joint='curve')
        d.polygon([(cx - 56, 578), (cx + 56, 578), (cx + 42, 608), (cx - 42, 608)], fill=(10, 10, 10)); d.polygon([(cx - 20, 606), (cx + 20, 606), (cx + 22, 770), (cx - 22, 770)], fill=(10, 10, 10)); d.polygon([(cx - 30, 768), (cx + 30, 768), (cx + 22, 800), (cx - 22, 800)], fill=(10, 10, 10) if fill[0] < 99 else (200, 200, 204), outline=(8, 8, 8))
    return s
def chain(s, a, b, drop, link=26, back=None):
    """Weapon 11: iron links hanging from one grip to the other, drawn as short thick rings."""
    t = np.linspace(0, 1, 400); x = a[0] + (b[0] - a[0]) * t; y = a[1] + (b[1] - a[1]) * t + drop * 4 * t * (1 - t); run = np.concatenate([[0], np.cumsum(np.hypot(np.diff(x), np.diff(y)))]); n = int(run[-1] / (link * .74)); at = np.interp(np.linspace(0, run[-1], n), run, np.arange(400)); up = 3
    for i, q in enumerate(at):
        j = int(min(q, 398)); ang = np.degrees(np.arctan2(y[j + 1] - y[j], x[j + 1] - x[j])); flat = i % 2; g = Image.new('RGBA', (link * 2 * up,) * 2); d = ImageDraw.Draw(g); c = link * up; h = link * up * (.1 if flat else .3); l = link * up * .56
        d.rounded_rectangle((c - l, c - h, c + l, c + h), radius=h, outline=(8, 8, 8, 255), width=round(link * up * .17), fill=(8, 8, 8, 255) if flat else None)
        if flat: d.line((c - l * .6, c - h * .2, c + l * .6, c - h * .2), fill=(150, 150, 156, 255), width=up * 2)
        g = g.rotate(-ang, Image.BICUBIC).resize((link * 2,) * 2, Image.LANCZOS); s.paste(g, (round(x[j]) - link, round(y[j]) - link), g)
    return s
def chained(im):
    """Weapon 11 on its own page: both daggers a little smaller, the chain hanging between the rings."""
    a, b = pieces(im); s = Image.new('RGB', im.size, im.getpixel((12, 12))); k = .74; ends = []
    for w, x in ((a, 180), (b, 652)): w = w.resize((round(w.width * k), round(w.height * k)), Image.LANCZOS); s.paste(w, (x - w.width // 2, 20), w); ends.append((x - w.width // 2 + round(w.width * .45), 20 + w.height - 16))
    return chain(s, *ends, 150)
def turned(w, grip, long, flip, to, size):
    """One weapon on an empty sheet, its grip on the fist and its point the right way."""
    fx, fy = grip; k = long / w.height
    if flip: w = w.transpose(Image.FLIP_LEFT_RIGHT); fx = 1 - fx
    (x, y), (dx, dy) = to; gx, gy = fx * w.width, fy * w.height; ux, uy = -dy, dx   # the drawing points up; u is its right side after turning
    c = (ux / k, uy / k, gx - (x * ux + y * uy) / k, -dx / k, -dy / k, gy + (x * dx + y * dy) / k); big = w.resize((w.width * 2, w.height * 2), Image.LANCZOS) if k > 1 else w; f = big.width / w.width
    return big.transform(size, Image.AFFINE, tuple(v * f for v in c), Image.BICUBIC)
def cut_him(base):
    from builds_sheet_15 import cut
    him = cut(base); n, _ = ndimage.label(np.asarray(him) > 40); return Image.composite(him, Image.new('L', him.size, 0), Image.fromarray(((n == np.bincount(n[n > 0]).argmax()) * 255).astype('uint8')))   # no loose crumbs
def hold(base, pair, spec):
    """He holds both. The weapons lie behind him, so his fingers and arms cover the grips."""
    l, t, r, b = PAD; page = tuple(int(v) for v in np.median(np.asarray(base)[:30].reshape(-1, 3), 0)); s = Image.new('RGB', (base.width + l + r, base.height + t + b), page); seen = Image.new('L', s.size, 0); holes, *hands = spec
    for w, h, (grip, long, flip) in zip(pieces(pair, holes), 'LR', hands):
        (x, y), to = HAND[h]; n = (to[0] ** 2 + to[1] ** 2) ** .5; v = turned(w, grip, long, flip, ((x + l, y + t), (to[0] / n, to[1] / n)), s.size); s.paste(v, (0, 0), v); seen = ImageChops.lighter(seen, v.getchannel('A'))
    him = cut_him(base)
    s.paste(base, (l, t), him)
    if spec is HOLD.get('Weapon 11'):                                          # from pommel to pommel, in front of his legs
        c = chain(Image.new('RGBA', s.size, (0, 0, 0, 0)), (216 + l, 546 + t), (896 + l, 590 + t), 300, 30); s.paste(c, (0, 0), c); seen = ImageChops.lighter(seen, c.getchannel('A')); fists = Image.new('L', s.size, 0); d = ImageDraw.Draw(fists); [d.polygon([(x + l, y + t) for x, y in FIST[h][0]], fill=255) for h in 'LR']; f = Image.new('RGB', s.size, page); f.paste(base, (l, t)); s.paste(f, (0, 0), fists)
    full = Image.new('L', s.size, 0); full.paste(him, (l, t)); s.putalpha(ImageChops.lighter(full, seen)); return s

SPLIT = 'The two broken halves of one wide royal longsword that was split lengthwise, lying side by side. Each half has a straight outer edge, a rough jagged broken inner side, half a cross guard and half a handle. The left half is solid black with a blood red broken inner side. The right half is pale steel with a black broken inner side. '
if __name__ == '__main__':
    if sys.argv[1] == 'split':                                                 # one drawn sword, x of its middle line, file to write
        from weapons_23 import LOOK
        inked(halves(Image.open(sys.argv[2]).convert('RGB'), int(sys.argv[3])), SPLIT + LOOK, 1, .35).save(sys.argv[4])
    if sys.argv[1] == 'fork':
        from weapons_23 import LOOK, VIEW, W
        inked(forks(), W['Weapon 7'][1] + ' The two prongs are wide apart and curve towards each other at the tips, one prong is longer than the other. ' + LOOK + VIEW, 1, float(sys.argv[3])).save(sys.argv[2])
    if sys.argv[1] == 'bolt':
        from weapons_23 import LOOK, VIEW, W
        inked(bolt(*(Image.open(f).convert('RGB') for f in sys.argv[2:4])), W['Weapon 12'][1] + ' ' + LOOK + VIEW, 1, float(sys.argv[5])).save(sys.argv[4])
    if sys.argv[1] == 'hold':
        base, d, out = Image.open(sys.argv[2]).convert('RGB'), *sys.argv[3:5]; os.makedirs(out, exist_ok=True)
        for n in sys.argv[5:] or HOLD: hold(base, redder(Image.open(os.path.join(d, n + '.png')).convert('RGB')), HOLD[n]).save(os.path.join(out, n + '.png'))
    if sys.argv[1] == 'empty':
        out, seed = sys.argv[2], int(sys.argv[3]); os.makedirs(out, exist_ok=True); rough().save(os.path.join(out, 'rough.png')); empty(seed).save(os.path.join(out, f'empty {seed}.png'))
