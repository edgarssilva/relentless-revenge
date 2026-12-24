"""Fetch the reference images listed in references.json and lay them out as numbered sheets.

The images belong to their owners, so docs/.gitignore keeps them out of git. Run this to get them back on another machine:
PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow python references.py
"""
import io, json, os, urllib.request
from concurrent.futures import ThreadPoolExecutor
from PIL import Image, ImageDraw, ImageFont, ImageOps

HERE = os.path.dirname(os.path.abspath(__file__)); DOCS = os.path.join(HERE, '..', '..'); OUT = os.path.join(DOCS, 'Media', 'References')
GROUPS = json.load(open(os.path.join(HERE, 'references.json')))
PAPER, INK, SOFT = (244, 243, 239), (28, 28, 30), (105, 104, 100)

def path(r): return os.path.join(OUT, f"{r['code']} {r['who']}.jpg")

def fetch(r):
    if os.path.exists(path(r)): return
    q = urllib.request.Request(r['image'], headers={'User-Agent': 'Mozilla/5.0 (compatible; reference-fetch/1.0)'})
    im = Image.open(io.BytesIO(urllib.request.urlopen(q, timeout=30).read(30_000_000))).convert('RGBA')
    im = Image.alpha_composite(Image.new('RGBA', im.size, PAPER + (255,)), im).convert('RGB')
    if 'crop' in r: w, h = im.size; a, b, c, d = r['crop']; im = im.crop((round(a*w), round(b*h), round(c*w), round(d*h)))
    im.thumbnail((1280, 900), Image.LANCZOS); im.save(path(r), quality=88)

def layout(ims, width, row, gap):
    rows, cur = [], []
    for r, im in ims:
        w = round(row*im.width/im.height)
        if cur and sum(c[2] for c in cur) + w + gap*(len(cur) + 2) > width: rows.append(cur); cur = []
        cur.append((r, im, w))
    return rows + [cur]

def sheet(g, row=330, gap=16):
    big, small = ImageFont.load_default(24), ImageFont.load_default(18)
    ims = [(r, Image.open(path(r)).convert('RGB')) for r in g['items']]; best = None
    for width in range(1500, 2700, 20):                                       # pick the width that leaves the fewest holes without a very tall or flat sheet
        rows = layout(ims, width, row, gap); ws = [sum(w for *_, w in c) + gap*(len(c) - 1) for c in rows]
        hole = sum(max(ws) - w for w in ws)/(max(ws)*len(ws)) + .4*max(0, abs(len(ws)*(row + 82)/max(ws) - .6) - .25)
        if best is None or hole < best[0]: best = (hole, rows, max(ws))
    _, rows, full = best
    s = Image.new('RGB', (full + 2*gap, gap + len(rows)*(row + 66 + gap)), PAPER); d = ImageDraw.Draw(s)
    for j, c in enumerate(rows):
        x, y = gap, gap + j*(row + 66 + gap)
        for r, im, w in c:
            s.paste(im.resize((w, row), Image.LANCZOS), (x, y))
            for t, f, col, dy in ((r['code'] + '  ' + r['who'], big, INK, 6), (r['work'], small, SOFT, 36)):
                while d.textlength(t, font=f) > w and len(t) > 4: t = t.rstrip('…')[:-1].rstrip() + '…'
                d.text((x, y + row + dy), t, font=f, fill=col)
            x += w + gap
    s.save(os.path.join(OUT, g['title'] + '.jpg'), quality=88)

# Hero centre in each 1920 x 1080 screenshot, found by eye. Ours is a 640 x 360 capture shown at 3x.
HEROES = [('shot 1145360 0', 'Hades', 955, 540), ('shot 1145350 2', 'Hades II', 1210, 730), ('shot 257850 5', 'Hyper Light Drifter', 950, 640),
          ('shot 894020 6', "Death's Door", 806, 536), ('shot 553420 1', 'TUNIC', 886, 549), ('shot 445980 1', 'Wizard of Legend', 1500, 435),
          ('shot 1313140 1', 'Cult of the Lamb', 846, 603), ('shot 2597080 4', 'Realm of Ink', 964, 491), ('shot 330020 4', 'Children of Morta', 938, 480)]

def scale(half=130, gap=14):
    """Every hero cut out at the same screen scale, in color and then in gray."""
    items = {r['src']: r for g in GROUPS for r in g['items']}
    ours = Image.open(os.path.join(DOCS, 'Game/Media/Places/Fallen Keep view.png')).convert('RGB'); ours = ours.resize((1920, 1080), Image.NEAREST)
    cells = [('Our game today', ours.crop((960 - half, 549 - half, 960 + half, 549 + half)))]
    for src, name, x, y in HEROES:
        im = Image.open(path(items[src])); k = im.width/1920
        cells.append((name, im.crop(tuple(round(v*k) for v in (x - half, y - half, x + half, y + half))).resize((2*half, 2*half), Image.LANCZOS)))
    c, n = 2*half, 5; H = 2*c + 40; f = ImageFont.load_default(22); s = Image.new('RGB', (n*(c + gap) + gap, 2*(H + gap) + gap), PAPER); d = ImageDraw.Draw(s)
    for i, (name, im) in enumerate(cells):
        x, y = gap + i % n*(c + gap), gap + i//n*(H + gap)
        d.text((x, y + 4), name, font=f, fill=(190, 30, 40) if i == 0 else INK); s.paste(im, (x, y + 36)); s.paste(ImageOps.grayscale(im).convert('RGB'), (x, y + 38 + c))
    s.save(os.path.join(OUT, 'Same screen size.jpg'), quality=92)

def own(row=430, gap=16):
    """The blades the game's owner picked before any concept round, on one sheet. Demon daggers.png came from a chat, so there is no link to fetch it again."""
    old = os.path.join(DOCS, 'Archive/player-concepts'); big, small = ImageFont.load_default(24), ImageFont.load_default(18)
    rows = [[('Demon daggers', '9 December', f'{OUT}/Demon daggers.png', None), ('Emiya, black and white twins', '9 December', f'{OUT}/R154 Emiya.jpg', (0, .36, 1, .62)), ('Curves', '16 December', f'{old}/references/pair.png', None), ('Swapped colors', '16 December', f'{old}/references/curve.png', None)],
            [('Thorn and ash', '16 December', f'{old}/references/thorn-and-ash.png', None), ('Inverted palette', '16 December', f'{old}/references/inverted-palette.png', None), ('In the game today', 'Bloodthorn and Ashen', f'{old}/set-021.png', None), ('Yone', 'one red slash, one wind', f'{OUT}/R20 Yone.jpg', None)]]; done = []
    for q in rows:
        r = []
        for t, u, f, c in q:
            if not os.path.exists(f): print('missing', f); continue
            im = Image.open(f).convert('RGB'); w, h = im.size; im = im.crop(tuple(round(a*b) for a, b in zip(c, (w, h, w, h)))) if c else im; r.append((t, u, im.resize((round(row*im.width/im.height), row), Image.LANCZOS)))
        done.append(r)
    s = Image.new('RGB', (max(sum(im.width + gap for *_, im in r) for r in done) + gap, gap + len(done)*(row + 66 + gap)), PAPER); d = ImageDraw.Draw(s)
    for j, r in enumerate(done):
        x, y = gap, gap + j*(row + 66 + gap)
        for t, u, im in r: s.paste(im, (x, y)); d.text((x, y + row + 6), t, font=big, fill=INK); d.text((x, y + row + 36), u, font=small, fill=SOFT); x += im.width + gap
    s.save(os.path.join(OUT, 'Your blades.jpg'), quality=88)

if __name__ == '__main__':
    os.makedirs(OUT, exist_ok=True)
    with ThreadPoolExecutor(8) as p: list(p.map(fetch, [r for g in GROUPS for r in g['items']]))
    for g in GROUPS: sheet(g)
    scale(); own()
