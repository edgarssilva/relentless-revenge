"""Icons 01: the options, drawn on the game's own 640 x 360 grid over real screenshots.
    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy python sheets.py out_dir"""
import sys, math, random
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from pixels import cut, small, HEX
RAW = Path.home() / '.cache/rr-icons'; SHOTS = Path.home() / '.cache/rr-ui-system/shots'; REPO = Path.home() / 'repos/relentless-revenge'
C = lambda h: tuple(int(v) for v in HEX(h))
INK, BLACK, WHITE, PALE, SOFT = C('140019'), C('0b0710'), (255, 255, 255), C('f4ecf0'), C('b7a9bd')
TONES = {'red': [C('3c101a'), C('7a1c28'), C('c4303a'), C('ff7466')], 'blue': [C('1c3875'), C('2b549e'), C('7cb4f8'), C('d1ecff')], 'both': [C('331c5c'), C('57338f'), C('b989e6'), C('e6d5f5')]}
BONE = C('e8e0c8')
FILES = {'second shadow': 'raw 1', 'cracked crown': 'raw 1', 'black candle': 'raw 1', 'long night': 'raw 1', 'storm jar': 'raw3 4', 'greedy coin': 'raw 1',
         'backblast': 'raw2 2', 'ambush': 'raw3 5', 'blood price': 'raw 1', 'split bell': 'raw3 6', 'loose spring': 'raw2 3', 'live smoke': 'raw2 2',
         'bell choir': 'raw2 3', 'needle dance': 'raw2 2', 'thundercloud': 'raw2 2'}
KIND = {n: k for k, ns in {'item': list(FILES)[:6], 'red': list(FILES)[6:9], 'blue': list(FILES)[9:12], 'both': list(FILES)[12:]}.items() for n in ns}
TIER = {'greedy coin': 1, 'black candle': 2, 'long night': 2, 'storm jar': 2, 'second shadow': 3, 'cracked crown': 3}
SAYS = {'backblast': 'Your dash leaves a burst behind', 'split bell': 'Enemies your blades kill explode', 'bell choir': 'Bursts set off more bursts', 'second shadow': 'Get up once with half health', 'needle dance': 'A kill after a dash gives it back',
        'black candle': 'Double damage, half health', 'storm jar': 'Every floor starts with half Rage', 'greedy coin': 'Double gold, but hits cost some', 'cracked crown': 'An elite on every floor', 'long night': 'Longer Revenge, slower Rage'}
BIG, CACHE = {}, {}
def big(n):
    if n not in BIG: d, s = FILES[n].split(); BIG[n] = cut(RAW / d / f'{n} s{s}.png')
    return BIG[n]
def art(n, size, edge=True):
    k = (n, size, edge)
    if k not in CACHE: CACHE[k] = small(big(n), size, KIND[n], edge)
    return CACHE[k]
MARK = {}
src = (REPO / 'src/rendering/hud/pictures.rs').read_text()
for part in src.split('const ')[1:]:
    if '&[' in part: MARK[part.split(':')[0]] = [r.split('"')[1] for r in part.split('&[')[1].split('];')[0].splitlines() if '"' in r]
class Letters:
    """The game's own letters, from assets/letters."""
    def __init__(s, name):
        s.set = {}
        for i, part in enumerate((REPO / f'assets/letters/{name}.txt').read_text().rstrip().split('\n\n')):
            l = part.split('\n'); q = l[0].rsplit(' ', 3); s.set[chr(32 + i)] = (int(q[1]), int(q[2]), int(q[3]), l[1:])
    def getlength(s, t): return sum(s.set[c][0] for c in t)
SMALL, NAME = Letters('body'), Letters('title')

class Pen:
    def __init__(s, shot=None, size=(640, 360), back=C('21182e')):
        s.im = (Image.open(SHOTS / shot).convert('RGB').resize((640, 360), 0) if shot else Image.new('RGB', size, back)); s.a = np.asarray(s.im).astype(float).copy()
    def rect(s, x, y, w, h, c, a=1.):
        x, y = int(x), int(y); x1, y1 = min(x + int(w), s.a.shape[1]), min(y + int(h), s.a.shape[0]); x, y = max(x, 0), max(y, 0)
        if x < x1 and y < y1: s.a[y:y1, x:x1] = s.a[y:y1, x:x1] * (1 - a) + np.array(c) * a
    def put(s, im, x, y, alpha=1., tint=None):
        i = np.asarray(im).astype(float); h, w = i.shape[:2]; x, y = int(x), int(y); t = s.a[y:y + h, x:x + w]; i = i[:t.shape[0], :t.shape[1]]
        m = (i[..., 3:] / 255) * alpha; c = i[..., :3] if tint is None else np.array(tint)[None, None]; t[:] = t * (1 - m) + c * m
    def text(s, x, y, t, c=PALE, font=None, middle=False, right=False):
        font = font or SMALL; w = int(font.getlength(t)); x = int(x - (w // 2 if middle else w if right else 0)); dots = []
        for ch in t:
            wide, left, top, rows = font.set[ch]; dots += [(x + left + i, int(y) + top + j) for j, r in enumerate(rows) for i, v in enumerate(r) if v == '#']; x += wide
        for i, j in dots: s.rect(i - 1, j - 1, 3, 3, INK)
        for i, j in dots: s.rect(i, j, 1, 1, c)
        return w
    def out(s, box=None, k=1):
        im = Image.fromarray(s.a.round().clip(0, 255).astype('uint8')); im = im.crop(box) if box else im; return im.resize((im.width * k, im.height * k), 0)

def shadow(p, x, y, r=9, a=.42):
    for dy in range(-3, 4): h = int(r * math.sqrt(max(0, 1 - (dy / 3.6) ** 2))); p.rect(x - h, y + dy, 2 * h + 1, 1, BLACK, a)
def smoke(p, x, y, blade, t, n=0):
    dark, deep, *_ = TONES[blade]
    for k in range(5):
        c = t * .55 + k / 5 + n * .37; u, g = c % 1, random.Random(int(c) * 31 + k * 7 + n * 101)
        p.rect(x + g.uniform(-8, 8) + math.sin(u * 7 + g.random() * 6) * 2, y - 9 - u * 18, 4 if u < .5 else 2, 2 if u < .3 else 1, dark if u < .6 else deep, .95)
def bolt(p, x, y, ang, long, g, c):
    for _ in range(int(long)):
        ang += g.uniform(-.9, .9) * .6; x += math.cos(ang) * 1.4; y += math.sin(ang) * 1.4; p.rect(x, y, 1, 1, c[2]); 
        if g.random() < .3: p.rect(x, y, 1, 1, c[3])
def spark(p, x, y, blade, t, n=0, much=.45, r=12):
    g = random.Random(int(t * 9) * 13 + n * 57)
    for a in (.4, 2.6, 4.4):
        if g.random() < much: b = a + g.uniform(-.5, .5); bolt(p, x + math.cos(b) * r, y + math.sin(b) * r, b, 8, g, TONES[blade])
def aura(p, x, y, blade, t, n=0, r=12):
    if blade != 'blue': smoke(p, x, y, blade, t, n)
    if blade != 'red': spark(p, x, y, blade, t, n, r=r)
def gem(p, x, y, r, blade, on=False, fill=1.):
    _, deep, main, light = TONES[blade]; e = main if on else deep; x, y = int(x), int(y)
    for dy in range(-r - 1, r + 2): h = r + 1 - abs(dy); p.rect(x - h, y + dy, 2 * h + 1, 1, INK)
    for dy in range(-r, r + 1):
        h = r - abs(dy); p.rect(x - h, y + dy, 2 * h + 1, 1, BLACK, fill)
        for i in range(min(2, h + 1)): p.rect(x - h + i, y + dy, 1, 1, light if on and dy < 0 else e); p.rect(x + h - i, y + dy, 1, 1, e if dy < 0 else deep)
def mark(p, name, x, y, c):
    for j, row in enumerate(MARK[name]):
        for i, v in enumerate(row):
            if v == '#': p.rect(x + i, y + j, 1, 1, c)
def crown(p, x, y, blade):
    _, deep, main, light = TONES[blade]
    for j, row in enumerate(['#..#..#', '#.###.#', '#######']):
        for i, v in enumerate(row):
            if v == '#': p.rect(x - 4 + i, y + j - 1, 3, 3, INK)
    for j, row in enumerate(['#..#..#', '#.###.#', '#######']):
        for i, v in enumerate(row):
            if v == '#': p.rect(x - 3 + i, y + j, 1, 1, light if j == 0 else main)
def power(p, x, y, name, style, on=False, t=0., n=0, tier=1, glow=True):
    b = KIND[name]
    if tier == 3:
        for k in (0, 1, 2, 3):                      # a second, open edge around it
            for i in range(5, 17):
                r = 22; sx, sy = [(1, 1), (1, -1), (-1, 1), (-1, -1)][k]; p.rect(x + sx * i, y + sy * (r - i), 1, 1, TONES[b][2] if (i // 4 + int(t * 5)) % 3 else TONES[b][3])
    if glow and style != 3: aura(p, x, y, b, t, n, r=13 if tier < 3 else 21)
    if style == 1: gem(p, x, y, 15 if on else 12, b, on); mark(p, name.upper().replace(' ', '_'), x - 4, y - 4, WHITE if on else SOFT)
    if style == 2: gem(p, x, y, 16 if on else 14, b, on); a = art(name, 21 if on else 18, False); p.put(a, x - a.width // 2, y - a.height // 2)
    if style == 3:
        for r, al in ((15, .10), (11, .14), (7, .2)): disc(p, x, y, r, TONES[b][2], al)
        a = art(name, 24 if on else 20); p.put(a, x - a.width // 2, y - a.height // 2); aura(p, x, y, b, t, n, r=11)
    if tier == 2: crown(p, x, y - (16 if on else 14) - 4, b)
def disc(p, x, y, r, c, a, squash=1.):
    for dy in range(-int(r * squash), int(r * squash) + 1): h = int(math.sqrt(max(0, r * r - (dy / squash) ** 2))); p.rect(x - h, y + dy, 2 * h + 1, 1, c, a)
def light(p, x, y, tier, t, c=BONE, n=0):
    """How rare it is. 1: a glint now and then. 2: light on the floor and a short ray. 3: a tall ray and dust that rises."""
    if tier >= 2:
        k = 1 + .08 * math.sin(t * 2.4 + n)
        for r, a in ((19, .08), (14, .10), (9, .14)) if tier == 2 else ((26, .09), (19, .12), (12, .17)): disc(p, x, y, r * k, c, a, .5)
        tall = 34 if tier == 2 else 104
        for w, a in ((9, .10), (5, .13)) if tier == 2 else ((13, .11), (8, .14), (3, .2)):
            for h in range(tall): p.rect(x - w // 2, y - h, w, 1, c, a * (1 - h / tall) ** .8 * k)
    if tier == 3:
        for k in range(9):
            u = (t * .22 + k / 9 + n * .3) % 1; g = random.Random(k * 17 + n); p.rect(x + g.uniform(-9, 9) + math.sin(t * 2 + k) * 1.5, y - u * 78, 1, 2 if k % 3 == 0 else 1, WHITE if k % 2 else c, .9 * (1 - u))
def glint(p, x, y, t, n=0):
    u = (t * .5 + n * .37) % 1
    if u < .16:
        s = 3 if .04 < u < .12 else 1
        for i in range(-s, s + 1): p.rect(x + i, y, 1, 1, WHITE, 1 - abs(i) / (s + 1)); p.rect(x, y + i, 1, 1, WHITE, 1 - abs(i) / (s + 1))
def item(p, x, y, name, style=2, tier=None, t=0., n=0, c=BONE, lit=True, size=24):
    """x, y is its place on the floor."""
    tier = TIER[name] if tier is None else tier; shadow(p, x, y); bob = round(math.sin(t * 2.2 + n * 2.1))
    if lit: light(p, x, y, tier, t, c, n)
    a = art(name, size); X, Y = x - a.width // 2, y - 6 - a.height + 2 - bob
    if style == 3:
        cx, cy = x, y - 20 - bob
        disc(p, cx, cy, 17, INK, 1); disc(p, cx, cy, 16, c, 1); disc(p, cx, cy, 14, BLACK, 1); a = art(name, 21); X, Y = cx - a.width // 2, cy - a.height // 2
    if style == 2:
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)): p.put(a, X + dx, Y + dy, tint=c)
    p.put(a, X, Y); glint(p, X + a.width * .68, Y + a.height * .3, t, n)
def label(p, x, y, name, c=PALE, right=False, middle=False):
    p.text(x, y, name.title(), WHITE, NAME, right=right, middle=middle); p.text(x, y + 19, SAYS[name], c, right=right, middle=middle)

F1, F2 = ImageFont.truetype('/usr/share/fonts/TTF/JetBrainsMonoNerdFont-Bold.ttf', 30) if Path('/usr/share/fonts/TTF/JetBrainsMonoNerdFont-Bold.ttf').exists() else ImageFont.load_default(30), ImageFont.load_default(24)
F1 = ImageFont.load_default(32)
def stack(panels, cols, gap=14, back=(20, 12, 28)):
    """panels: (title, line, picture)"""
    w = max(i.width for *_, i in panels); rows = [panels[i:i + cols] for i in range(0, len(panels), cols)]; hs = [max(i.height for *_, i in r) + (84 if any(l for _, l, _ in r) else 52) for r in rows]
    S = Image.new('RGB', (cols * w + (cols + 1) * gap, sum(hs) + gap * (len(rows) + 1)), back); D = ImageDraw.Draw(S); y = gap
    for r, h in zip(rows, hs):
        for i, (t, l, im) in enumerate(r):
            x = gap + i * (w + gap); D.text((x + 4, y + 4), t, font=F1, fill=(255, 255, 255)); 
            if l: D.text((x + 4, y + 44), l, font=F2, fill=(183, 169, 189))
            S.paste(im, (x, y + h - max(j.height for *_, j in r)))
        y += h + gap
    return S

def portal(style, t=.9):
    p = Pen('portal/0480.png'); W = [(268, 226, 'backblast', True), (408, 226, 'split bell', False), (338, 288, 'bell choir', False)]
    for n, (x, y, k, on) in enumerate(W):
        shadow(p, x, y + 18, 11)
        power(p, x, y, k if k != 'bell choir' else 'live smoke', style, on, t + n * .4, n)
    label(p, 246, 213, 'backblast', right=True); return p.out((70, 150, 480, 330), 2)
if __name__ == '__main__':
    out = Path(sys.argv[1]); out.mkdir(parents=True, exist_ok=True); H = lambda im, k: im.resize((im.width * k, im.height * k), 0)
    # everything drawn so far
    S = Image.new('RGB', (5 * 390 + 14, 3 * 330 + 14), C('383e50')); D = ImageDraw.Draw(S)
    for i, n in enumerate(FILES):
        x, y = 14 + i % 5 * 390, 14 + i // 5 * 330; b = big(n).resize((200, 200), Image.LANCZOS); S.paste(b, (x + 4, y + 62), b); a = H(art(n, 24), 6); S.paste(a, (x + 214, y + 84), a)
        D.text((x + 6, y + 6), n.title(), font=F1, fill=(255, 255, 255)); D.text((x + 6, y + 280), {'item': 'Item', 'red': 'Red power', 'blue': 'Blue power', 'both': 'Evolution'}[KIND[n]], font=F2, fill=(200, 204, 214))
    S.save(out / 'All.png')
    stack([('Power 1 · Mark', 'In the game today', portal(1)), ('Power 2 · Painted in the diamond', 'A small picture in the colors of its blade', portal(2)), ('Power 3 · Only the picture', 'No diamond, just smoke and lightning', portal(3))], 3).save(out / 'Powers.png')
    def drop(style):
        p = Pen('clean2/0400.png')
        for n, (x, y, k) in enumerate([(256, 232, 'black candle'), (312, 256, 'second shadow'), (372, 226, 'cracked crown')]): item(p, x, y, k, style, 1, 1.0 + n, n, lit=False)
        return p.out((190, 150, 450, 300), 3)
    stack([('Item 1 · The real thing', 'Its own colors, nothing around it', drop(1)), ('Item 2 · With a pale edge', 'The same, you can see it on every floor', drop(2)), ('Item 3 · In a ring', 'Like a power, but round', drop(3))], 3).save(out / 'Items.png')
    def rare(how):
        p = Pen('clean2/0400.png'); names = ['greedy coin', 'storm jar', 'second shadow']; col = [C('a2acb0'), C('5d7ee0'), C('ffb343')]
        for n, (x, y) in enumerate([(252, 236), (314, 262), (380, 234)]):
            if how == 1: item(p, x, y, names[n], 2, n + 1, 1.1 + n, n)
            if how == 2: item(p, x, y, names[n], 2, min(n + 1, 2) if n else 1, 1.1, n, c=col[n])
            if how == 3:
                item(p, x, y, names[n], 2, 1, 1.1, n)
                for k in range(n + 1): X = x - n * 4 + k * 8; [p.rect(X - 2 + abs(d), y + 7 + d, 5 - 2 * abs(d), 1, WHITE if abs(d) < 2 else INK) for d in range(-2, 3)]
        return p.out((190, 120, 450, 300), 3)
    stack([('Rare 1 · More light', 'Coin common, jar rare, shadow very rare', rare(1)), ('Rare 2 · Colors', 'Gray, blue, gold, like most games', rare(2)), ('Rare 3 · Gems', 'One, two or three under it', rare(3))], 3).save(out / 'Rarity.png')
    p = Pen(size=(420, 92), back=C('383e50'))
    for n, (k, tr, s) in enumerate([('backblast', 1, 'Power'), ('live smoke', 2, 'Stolen from a boss'), ('bell choir', 3, 'Evolution')]): x = 70 + n * 140; shadow(p, x, 62, 11); power(p, x, 38, k, 2, True, 1.3 + n * .2, n, tr); p.text(x, 70, s, middle=True)
    p.out(None, 4).save(out / 'Power tiers.png')
    def floor(shot, box):
        p = Pen(shot); x0, y0 = box
        for n, k in enumerate(['greedy coin', 'black candle', 'second shadow']): item(p, x0 + 34 + n * 50, y0 + 96 + (n % 2) * 14, k, 2, None, 1.1 + n, n)
        for n, k in enumerate(['ambush', 'split bell', 'needle dance']): power(p, x0 + 190 + n * 44, y0 + 78 + (n % 2) * 14, k, 2, True, 1.2 + n * .3, n, 3 if n == 2 else 1)
        return p.out((x0, y0, x0 + 310, y0 + 140), 3)
    stack([('Floor 4', '', floor('clean/0200.png', (165, 150))), ('Floor 7', '', floor('enter/0180.png', (165, 150))), ('Floor 13', '', floor('lava/0180.png', (165, 150))), ('Floor 33', '', floor('garden/0240.png', (165, 150)))], 2).save(out / 'Floors.png')
