"""The same ink drawing at each resolution the game can use, on real floors captured at that resolution.

    uv run -q --with pillow --with numpy python resolution_08.py "../../Media/Hair 02" captures_dir "../../Media/Resolution 01"

Two ways to turn the drawing into game pixels:
  flat  colors_07.pixels, close to today's look: three flat tones per material, no lines inside him
  ink   what a custom shader would aim for: solid black shapes, thin lines kept, gray wash in many steps
"""
import sys, os
from concurrent.futures import ProcessPoolExecutor
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from sheet_03 import font
from recolor_06 import edged, rgb, shift
import colors_07
from colors_07 import UP, pixels, shape

SIZES = [('640 x 360', 1), ('960 x 540', 1.5), ('1280 x 720', 2), ('1920 x 1080', 3)]   # name, how many times finer than today
FLOORS = ['Fallen Keep', 'Drowned Choir', 'Kiln', 'Inverted Crown', 'Bleeding Cathedral', 'Frozen Crypt', 'Rotten Garden']
SPOT = (800, 745)     # where his feet go, in 1920 x 1080 pixels
WASH = [(46, '21182E'), (72, '272B3B'), (100, '383E50'), (134, '4A5365'), (152, '626E80'), (184, '7D8B98'), (212, 'A2ACB0'), (999, 'D1DFFF')]
BLUE = [(120, '4A5365'), (168, '626E80'), (238, '9CB6F4'), (999, 'D1DFFF')]
FACE = [(70, '21182E'), (105, '985853'), (140, 'B7765E'), (999, 'D69E79')]

HOLES = {'U1': [(392, 790), (352, 800)], 'U2': [(400, 800), (372, 770)]}   # page seen through the sash
TIPS = [[(335, 170), (392, 104), (394, 52), (436, 30), (512, 26), (456, 60), (446, 92), (470, 126), (436, 196), (396, 216)], [(205, 200), (272, 132), (300, 90), (354, 80), (326, 114), (324, 156), (280, 176)],
        [(400, 276), (436, 220), (452, 176), (500, 156), (484, 202), (480, 238), (430, 288)], [(176, 330), (148, 268), (178, 190), (200, 232), (206, 300)]]
STRANDS = [([(212, 300), (216, 240), (258, 186), (322, 146), (334, 108)], 88), ([(250, 316), (256, 256), (312, 202), (384, 150), (420, 60)], 120), ([(312, 318), (334, 262), (392, 214), (440, 132)], 88), ([(368, 326), (400, 282), (444, 238), (474, 184)], 100)]

def page_of(im): return im.getpixel((6, 6))

def clean(path, code):
    """What a pixel artist would tidy first. The drawings run off the right side of the page: that straight cut gets a torn edge.
    The flame hair gets fatter tips and a few lit strands, because thin wisps vanish at game size."""
    im = Image.open(path).convert('RGB'); w, h = im.size; page = page_of(im); d = ImageDraw.Draw(im)
    if code == 'U2':
        for t in TIPS: d.polygon(t, fill=(0, 0, 0))
        for pts, v in STRANDS: d.line(pts, fill=(v, v, v), width=11, joint='curve')
    pts, y = [(w, 380)], 392
    for i in range(14): pts += [(w - (34, 12, 52, 20, 44)[i % 5], y), (w - (4, 16, 2)[i % 3], y + (19, 31, 24)[i % 3])]; y += (33, 52, 41)[i % 3]
    d.polygon(pts + [(w, y)], fill=page); d.line(pts[1:], fill=(12, 12, 14), width=4)
    m = shape(np.asarray(im).astype(float)); f = Image.fromarray((m * 255).astype('uint8')).copy(); ImageDraw.floodfill(f, (470, 760), 128)   # drop crumbs that came loose
    loose = Image.fromarray(((np.asarray(f) == 255) * 255).astype('uint8')).filter(ImageFilter.MaxFilter(9)); im.paste(page, (0, 0), loose); return im

def body(a, code):
    """The figure's shape, with the gaps inside the sash and between the hair strands left open."""
    m = shape(a); page = np.abs(a - a[6, 6]).max(-1) < 13; f = Image.fromarray((page * 255).astype('uint8')).copy()
    for p in HOLES[code]:
        if f.getpixel(p) == 255: ImageDraw.floodfill(f, p, 128)
    x0, y0, x1, y1 = UP[code][5]; gap = page.copy(); gap[:y0] = gap[y1:] = False; gap[:, :x0] = gap[:, x1:] = False
    fx0, fy0, fx1, fy1 = UP[code][2][:4]; gap[fy0:fy1, fx0:fx1] = False; return m & (np.asarray(f) != 128) & ~gap

def ramp(v, steps): return np.array([rgb(c) for _, c in steps])[np.digitize(v, [t for t, _ in steps[:-1]])]

def ink(path, code, face, blades, scale, hair):
    a = np.asarray(Image.open(path).convert('RGB')).astype(float); m = body(a, code); h, w = m.shape; v = a.max(-1).copy(); blue = a[..., 2] - a[..., 0] > 32   # ice, not the bluish gray banner
    for poly in blades:
        b = Image.new('L', (w, h), 0); ImageDraw.Draw(b).polygon(poly, fill=255); b = np.asarray(b) > 0; v[b] = np.where(shift(b, 0, 16), 188, 232)[b]
    x0, y0, x1, y1 = hair; lock = np.zeros((h, w), bool); lock[y0:y1, x0:x1] = True; lock &= v < 58; v[lock & ~shift(m, -20, -17)] = 84   # one lit edge on the hair
    skin = np.zeros((h, w), bool); skin[face[1]:face[3], face[0]:face[2]] = True
    ys, xs = np.where(m); top, left = ys.min(), xs.min(); H, W = round((ys.max() + 1 - top) * scale), round((xs.max() + 1 - left) * scale); out = np.zeros((H, W, 4), 'uint8'); c = 1 / scale
    for y in range(H):
        for x in range(W):
            s = (slice(top + int(y * c), top + max(int((y + 1) * c), int(y * c) + 1)), slice(left + int(x * c), left + max(int((x + 1) * c), int(x * c) + 1))); b = m[s]
            if b.size == 0 or b.mean() < .45: continue
            t = v[s][b]; dark = t < 58
            if dark.mean() > .36: out[y, x] = (*rgb('140019'), 255); continue      # a line or a black shape wins the pixel
            t = np.median(t[~dark]); out[y, x] = (*ramp(t, FACE if skin[s][b].mean() > .5 else BLUE if blue[s][b].mean() > .4 else WASH), 255)
    return Image.fromarray(out)

def job(a):
    kind, code, tmp, times = a; n, hood, face, blades, _, hair = UP[code]; p = os.path.join(tmp, code + '.png'); s = 56 / 1085 * times; colors_07.shape = lambda a: body(a, code)
    return edged(pixels(p, hood, face, blades, s, hair) if kind == 'flat' else ink(p, code, face, blades, s, hair))

def floor(d, i, r):
    """One capture at its own pixel size."""
    im = Image.open(os.path.join(d, f'{i}-{r}-empty.png')).convert('RGB')
    return im.resize((640, 360), Image.NEAREST) if r == 0 else im.resize((960, 540), Image.NEAREST) if r == 1 else im.crop((320, 180, 1600, 900)) if r == 2 else im

def stand(view, fig, times, spot=SPOT):
    """Put him on the floor with a soft shadow; spot is in 1920 x 1080 pixels."""
    k = times / 3; x, y = round(spot[0] * k), round(spot[1] * k); t = view.copy(); sh = Image.new('L', t.size, 0); r = 19 * times; ImageDraw.Draw(sh).ellipse((x - r, y - r * .36, x + r, y + r * .36), fill=110)
    t.paste((8, 8, 14), (0, 0), sh); t.paste(fig, (x - round(fig.width * .52), y - fig.height + round(3 * times)), fig); return t

def crop(t, times, spot=SPOT, W=330, H=300, up=3, big=1):
    """A window of W x H 1920-pixels around him, always shown at the same size."""
    k = times / 3; x, y = spot[0] * k, spot[1] * k; b = (round(x - W * k / 2), round(y - H * k * .8)); return t.crop((*b, b[0] + round(W * k), b[1] + round(H * k))).resize((round(W * big), round(H * big)), Image.NEAREST)

if __name__ == '__main__':
    d, shots, out = sys.argv[1:4]; tmp = os.environ.get('TMP8', '/tmp'); os.makedirs(out, exist_ok=True)
    for c in ('U1', 'U2'): clean(os.path.join(d, c + '.png'), c).save(os.path.join(tmp, c + '.png'))
    keys = [(k, c, tmp, t) for k in ('flat', 'ink') for c in ('U1', 'U2') for _, t in SIZES]
    with ProcessPoolExecutor(8) as ex: fig = {(k, c, t): f for (k, c, _, t), f in zip(keys, ex.map(job, keys))}
    f, g = font(26), font(20)
    # 1. same hero, four resolutions, both conversions
    for c in ('U1', 'U2'):
        B = 1.6; W, H = 330, 300; cw, ch = round(W * B) + 8, round(H * B) + 8; page = Image.new('RGB', (150 + 4 * cw, 50 + 2 * ch), (28, 28, 32)); dr = ImageDraw.Draw(page)
        for r, k in enumerate(('flat', 'ink')):
            dr.text((14, 50 + r * ch + 180), 'flat tones' if k == 'flat' else 'ink look', font=f, fill=(225, 225, 230))
            for i, (name, t) in enumerate(SIZES):
                dr.text((156 + i * cw, 10), name + ('  (now)' if t == 1 else ''), font=f, fill=(235, 235, 235)); page.paste(crop(stand(floor(shots, 0, i), fig[k, c, t], t), t, big=B), (150 + i * cw, 50 + r * ch))
        page.save(os.path.join(out, f'{c} resolutions.png'))
    # 2. every floor at 1280 x 720, ink look
    B = 1.5; W, H = 330, 300; cw, ch = round(W * B) + 8, round(H * B) + 8; page = Image.new('RGB', (4 * cw, 4 * (ch + 34)), (28, 28, 32)); dr = ImageDraw.Draw(page)
    for i, name in enumerate(FLOORS):
        for j, c in enumerate(('U1', 'U2')):
            col, row = (i % 2) * 2 + j, i // 2; page.paste(crop(stand(floor(shots, i, 2), fig['ink', c, 2], 2), 2, big=B), (col * cw, row * (ch + 34) + 34))
            if j == 0: dr.text((col * cw + 8, row * (ch + 34) + 5), name, font=g, fill=(225, 225, 230))
    page.save(os.path.join(out, 'Every floor.png'))
    # 3. whole screens, exactly as a 2560 x 1440 monitor shows them, and the middle of both next to each other
    pair = Image.new('RGB', (2 * 1000 + 10, 760), (28, 28, 32)); dr = ImageDraw.Draw(pair)
    for n, (i, t, kind, z, name) in enumerate(((0, 1, 'flat', 4, 'now'), (2, 2, 'ink', 2, '1280 x 720 ink'))):
        both = stand(stand(floor(shots, 0, i), fig[kind, 'U1', t], t, (780, 760)), fig[kind, 'U2', t], t, (1130, 720)); both = both.resize((2560, 1440), Image.NEAREST); both.save(os.path.join(out, f'Full screen {name}.png'))
        pair.paste(both.crop((800, 400, 1800, 1110)), (n * 1010, 50)); dr.text((n * 1010 + 10, 10), ("Today's resolution: 640 x 360", 'Proposed: 1280 x 720 with the ink look')[n], font=f, fill=(235, 235, 235))
    pair.save(os.path.join(out, 'Now and proposed.png'))
    print({k: v.size for k, v in fig.items()})
