"""UI system 01: four choices drawn on the game's own 640 x 360 grid, over real screenshots.
Scenes come from shot.sh. Run: PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy python options.py"""
import sys, math, random
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import numpy as np
from PIL import Image, ImageDraw, ImageFont
import ui_kit as K
from ui_kit import Art, C, INK, NIGHT, DUSK, GRAY, WHITE, GOLD, DOCS, FONT
OUT = DOCS / 'Media/UI system 01'; WORK = Path.home() / '.cache/rr-ui-system'
BLACK = C('0b0710'); PALE = C('f4ecf0'); SOFT = C('b7a9bd'); FAINT = C('8a7a92')
RED = [C('3c101a'), C('7a1c28'), C('c4303a'), C('ff7466')]
BLUE = [C('1c3875'), C('2b549e'), C('7cb4f8'), C('d1ecff')]
BOTH = [C('331c5c'), C('57338f'), C('b989e6'), C('e6d5f5')]
MIST_RED = [(C('2c0d18'), .32), (C('220b17'), .6), (C('180915'), .8), (C('110813'), .92), (BLACK, .96)]
MIST_BLUE = [(C('16264e'), .32), (C('121e40'), .58), (C('0e152e'), .79), (C('0c0d1e'), .92), (BLACK, .96)]
SIDE = {'red': RED, 'blue': BLUE, 'both': BOTH}
BIG = ImageFont.truetype(str(DOCS.parent / 'assets/BitPotionExt.ttf'), 48)

# ---- letters: the game font with its two broken letters redrawn
FIX = {'t': ('.#..', '.#..', '###.', '.#..', '.#..', '.#..', '..#.'), 'k': ('#..', '#..', '#.#', '#.#', '##.', '#.#', '#.#')}
def mask(s, font=FONT, fix=True, track=0):
    w = int(sum(round(font.getlength(c)) + track for c in s)) + 8; h = int(font.size * 1.5) + 4
    m = Image.new('L', (w, h)); d = ImageDraw.Draw(m); d.fontmode = '1'; x = 1; p = m.load()
    for c in s:
        if fix and c in FIX:
            for j, row in enumerate(FIX[c]):
                for i, v in enumerate(row):
                    if v == '#': p[x + i, 4 + j] = 255
        else: d.text((x, 0), c, font=font, fill=255)
        x += int(round(font.getlength(c))) + track
    return m.crop((0, 0, x + 1, h))
def text(a, x, y, s, c=PALE, edge=INK, scale=1, right=False, middle=False, font=FONT, fix=True, track=0):
    m = mask(s, font, fix, track); m = m.resize((m.width * scale, m.height * scale), 0); q = m.load()
    if middle: x -= m.width // 2
    if right: x -= m.width
    for col, moves in ((edge, [(1, 0), (-1, 0), (0, 1), (0, -1)] if edge else []), (c, [(0, 0)])):
        for dx, dy in moves:
            for j in range(m.height):
                for i in range(m.width):
                    if q[i, j]: a.dot(x + i + dx, y + j + dy, col)
    return m.width
def size(s, scale=1): return mask(s).width * scale

# ---- pictures of the powers, read from the game itself
ART = {}
src = (WORK / 'game/src/rendering/hud/pictures.rs').read_text()
for part in src.split('const ')[1:]:
    ART[part.split(':')[0]] = [r.split('"')[1] for r in part.split('&[')[1].split('];')[0].splitlines() if '"' in r]
def icon(a, name, x, y, c, s=1, edge=INK):
    cells = [(i, j) for j, r in enumerate(ART[name]) for i, v in enumerate(r) if v == '#']
    if edge:
        for i, j in cells: a.rect(x + i * s - 1, y + j * s - 1, s + 2, s + 2, edge)
    for i, j in cells: a.rect(x + i * s, y + j * s, s, s, c)

# ---- grounds
def scene(name, dim=0., keep=None):
    im = Image.open(WORK / 'shots' / name).convert('RGB').resize((640, 360), 0)
    if dim:
        v = np.asarray(im).astype(float); n = np.array(C('06040f')); d = np.full((360, 640, 1), dim) if keep is None else keep[..., None] * dim
        im = Image.fromarray((v * (1 - d) + n * d).round().astype('uint8'))
    a = Art(); a.base = im; return a
def dashes(seed, lo=5, hi=17, rows=2):
    """Noise in short flat strokes, the way the border mist and the water are broken up."""
    g = random.Random(seed); f = np.zeros((360, 640))
    for y in range(0, 360, rows):
        x = -g.randint(0, hi)
        while x < 640:
            w = g.randint(lo, hi); f[y:y + rows, max(x, 0):max(x + w, 0)] = g.random(); x += w
    return f
def mist(a, depth, tones, seed=1, rough=.16):
    """depth: 0 at the free edge, 1 where it is solid. tones: (color, strength) from the free edge inward."""
    v = depth + (dashes(seed) - .5) * rough; b = np.asarray(a.base).astype(float)
    for k, (c, s) in enumerate(tones):
        m = v > k / len(tones); b[m] = np.asarray(a.keep if hasattr(a, 'keep') else a.base).astype(float)[m] * (1 - s) + np.array(c) * s
    a.base = Image.fromarray(b.round().astype('uint8'))
X, Y = np.meshgrid(np.arange(640), np.arange(360))
wave = lambda t, n, s: np.interp(t, np.arange(n + 1) * 360 / n, [random.Random(s * 99 + i).uniform(-1, 1) for i in range(n + 1)])

MID = ImageFont.truetype(str(WORK / 'fonts/Jacquard12-Regular.ttf'), 21); OLD = ImageFont.truetype(str(WORK / 'fonts/Jacquard24-Regular.ttf'), 43)
# ---- the same pause screen for every frame
ROWS = ['Resume', 'Powers', 'Settings', 'Give up', 'Quit']
LOOT = [('CHAIN_HOOK', 'Chain Hook', 'red'), ('SPLIT_BELL', 'Split Bell', 'blue'), ('DAMAGING_DASH', 'Damaging Dash', 'blue'), ('FLIP_FINISHER', 'Flip', 'both')]
def content(a, lx, ly, rx, ry, edge=INK, mix=False, floor='Floor 4, Entrance'):
    if mix: text(a, lx, ly - 17, 'Paused', WHITE, edge, font=OLD, fix=False)
    else: text(a, lx, ly, 'PAUSED', WHITE, edge, 2)
    text(a, lx + 1, ly + 27, floor, SOFT, edge)
    for i, r in enumerate(ROWS): text(a, lx + 1, ly + 58 + i * 20, r, WHITE if i == 0 else SOFT, edge)
    if mix: slash(a, lx - 22, ly + 61, 17, RED, 1); slash(a, lx + size('Resume') + 6, ly + 69, 17, BLUE, -1)
    else: a.rect(lx - 9, ly + 64, 3, 3, WHITE); a.rect(lx - 10, ly + 65, 5, 1, WHITE); a.rect(lx - 8, ly + 63, 1, 5, WHITE)
    text(a, rx, ry, 'THIS RUN', WHITE, edge)
    for i, (n, t, s) in enumerate(LOOT): icon(a, n, rx + 1, ry + 25 + i * 19, SIDE[s][2], 1, edge); text(a, rx + 18, ry + 22 + i * 19, t, PALE, edge)
    for i, (t, v) in enumerate([('Damage', '32'), ('Critical', '15%'), ('Gold', '640')]): text(a, rx + 1, ry + 108 + i * 15, t, SOFT, edge); text(a, rx + 108, ry + 108 + i * 15, v, GOLD[4] if t == 'Gold' else PALE, edge, right=True)

def frame_nothing():
    a = scene('clean/0300.png', .8)
    content(a, 84, 84, 430, 88)
    a.rect(84, 128, 128, 1, FAINT); a.rect(430, 106, 110, 1, FAINT); a.rect(430, 191, 110, 1, GRAY)
    return a
def frame_cut():
    a = scene('clean/0300.png', .5); x0, x1, y0, y1 = 52, 588, 62, 300; c = 16
    cut = lambda y, o: 370 - (y - y0) * .5 + o               # two down, one across: always clean pixels
    left = (X > x0) & (Y > y0) & (Y < y1) & (X < cut(Y, -5)) & ((X - x0) * .5 + (Y - y0) > c) & (~((x0 + 0 > X)))
    right = (X < x1) & (Y > y0 + 8) & (Y < y1 + 8) & (X > cut(Y, 5)) & ((x1 - X) * .5 + (y1 + 8 - Y) > c)
    b = np.asarray(a.base).copy()
    for m in (left, right): b[m] = (b[m] * .05 + np.array(BLACK) * .95).round()
    for m, col, hot, side in ((left, RED[2], RED[3], -1), (right, BLUE[2], BLUE[3], 1)):
        e = m & (np.roll(~m, side, 1)) & (abs(X - cut(Y, 0)) < 9); glow = m & (abs(X - cut(Y, side * 5)) < 4)
        b[glow] = (b[glow] * .5 + np.array(col) * .3).round(); b[e] = col
        far = m & (np.roll(~m, 1, 0) | np.roll(~m, -1, 0) | np.roll(~m, 1, 1) | np.roll(~m, -1, 1)) & (abs(X - cut(Y, 0)) >= 9); b[far] = C('35283f')
    a.base = Image.fromarray(b); content(a, 84, 78, 432, 102, None); return a
def frame_mist(name='clean/0300.png', mix=False, floor='Floor 4, Entrance'):
    a = scene(name, .15); a.keep = a.base.copy()
    d1 = (258 + 9 * wave(Y, 7, 3) + 5 * wave(Y, 19, 4) - X) / 80; d2 = (X - (640 - 252) - 9 * wave(Y, 7, 5) - 5 * wave(Y, 19, 6)) / 80
    mist(a, d1, MIST_RED, 3, .3)
    a.keep = a.base.copy()
    mist(a, d2, MIST_BLUE, 9, .3)
    content(a, 58, 84, 478, 88, mix=mix, floor=floor); return a
def cloth(a, x, w, h, seed, tones):
    """Heavy cloth: a few long folds, sides that wander, a hem of long uneven tatters."""
    g = random.Random(seed); knots = [0]
    while knots[-1] < w: knots.append(knots[-1] + g.randint(9, 34))
    drop = [g.uniform(-26, 26) for _ in knots]; hem = np.interp(range(w), knots, drop); v = 0
    for i in range(w): v = v * .8 + g.gauss(0, 1.5); hem[i] += v
    folds = sorted((g.randint(8, w - 8), g.randint(3, 9), g.choice((-1, -1, 1))) for _ in range(9))
    side = lambda j, s: 3 * wave(np.array([j]), 5, s)[0] + 2 * wave(np.array([j]), 23, s + 1)[0] + j / 40
    for j in range(12, 360):
        lo, hi = side(j, seed), w - side(j, seed + 7)
        for i in range(w):
            if j > h + hem[i] or i < lo or i > hi: continue
            k = 1
            for c, r, up in folds:
                q = i - c - (j - 12) * (c / w - .5) * .05
                if 0 <= q < r * (.5 + j / h * .8): k = 2 if up > 0 else 0
            if j > h + hem[i] - 2 or i - lo < 2 or hi - i < 2: k = 0
            a.dot(x + i, j, tones[k])
    for _ in range(9): i = g.randint(8, w - 8); a.rect(x + i, h + hem[i], 1, g.randint(3, 14), tones[0])
def frame_banner():
    a = scene('clean/0300.png', .5); T = [C('15131d'), C('1d1b27'), C('262431')]
    a2 = Art(); cloth(a, 48, 184, 268, 5, T); cloth(a, 420, 160, 246, 8, T)
    content(a, 82, 62, 442, 62, None); return a
FRAMES = [('Frame 1  Nothing', frame_nothing), ('Frame 2  Cut in two', frame_cut), ('Frame 3  Mist', frame_mist), ('Frame 4  War banner', frame_banner)]

# ---- where you are
def plain():
    a = Art(); a.base = Image.new('RGB', (640, 360), C('0f0b16')); return a
def slash(a, x, y, n, tones, flip=1):
    """A short cut, thick in the middle. One down for two across, like the edges of the floor."""
    for i in range(n):
        t = i / (n - 1); w = 1 + round(2.2 * math.sin(math.pi * t) ** .8); yy = y + flip * (i // 2)
        a.rect(x + i, yy - w // 2, 1, w, tones[2]); 
        if w > 1: a.dot(x + i, yy - w // 2, tones[3])
        if w > 2: a.dot(x + i, yy - w // 2 + w, tones[1])
def mark(k):
    a = plain(); x, y, d = 60, 14, 27; names = ['Resume', 'Powers', 'Settings', 'Give up']; on = 1
    if k == 3: a.rect(x - 16, y + 8, 1, d * 3, GRAY)
    for i, n in enumerate(names):
        yy = y + i * d; w = size(n); c = SOFT
        if i == on:
            c = WHITE
            if k == 1: slash(a, x - 23, yy + 3, 17, RED, 1); slash(a, x + w + 5, yy + 11, 17, BLUE, -1)
            if k == 2:
                W = 96; m = 56
                for q in range(W):
                    s = RED if q < m else BLUE; near = abs(q - m); col = BOTH[2] if near < 5 else s[2] if near < 30 else s[1] if near < 44 else s[0]
                    a.dot(x - 2 + q, yy + 14, col); 
                    if near < 24: a.dot(x - 2 + q, yy + 15, BOTH[1] if near < 5 else s[1])
            if k == 4:
                g = random.Random(6)
                for j in range(16):
                    lo = g.randint(-3, 2) - (4 if 4 < j < 11 else 0); hi = w + 18 + g.randint(-9, 4) + (7 if 3 < j < 12 else 0)
                    a.rect(x - 8 + lo, yy + j - 1, hi - lo, 1, PALE)
                    for _ in range(2):
                        if j > 2: a.rect(x + w + g.randint(4, 14), yy + j - 1, g.randint(1, 5), 1, C('0f0b16'))
                c = BLACK
        if k == 3:
            cx, cy, r = x - 16, yy + 8, 4 if i == on else 2
            for q in range(-r - 1, r + 2): n2 = r + 1 - abs(q); a.rect(cx - n2, cy + q, n2 * 2 + 1, 1, C('0f0b16'))
            for q in range(-r, r + 1):
                n2 = r - abs(q)
                if i == on: a.rect(cx - n2, cy + q, n2 * 2 + 1, 1, WHITE if q < 1 else C('a2acb0'))
                else: a.dot(cx - n2, cy + q, FAINT); a.dot(cx + n2, cy + q, FAINT)
        text(a, x + (3 if i == on and k != 4 else 0), yy, n, c, None)
    return a.base_crop() if hasattr(a, 'base_crop') else a
MARKS = ['Mark 1  Two cuts', 'Mark 2  The Rage line', 'Mark 3  Floor gem', 'Mark 4  Brush']

# ---- letters
F = lambda n, s: ImageFont.truetype(str(WORK / 'fonts' / n), s)
def letters(k, S=4):
    a = plain(); body = 'Kills burst and hurt everyone near.'
    if k == 4:
        im = a.out(S).crop((0, 0, 312 * S, 108 * S)); d = ImageDraw.Draw(im); t = F('AlegreyaSansSC-Bold.ttf', 17 * S); b = F('AlegreyaSans-Medium.ttf', 12 * S)
        d.text((16 * S, 5 * S), 'Split Bell', font=t, fill=WHITE); d.text((16 * S, 31 * S), body, font=b, fill=PALE); d.text((16 * S, 47 * S), 'Attack after a dash. Locked 31/50', font=b, fill=SOFT); d.text((16 * S, 69 * S), 'Damage 32   +12%   640', font=b, fill=GOLD[4]); return im
    if k == 3:
        t = F('Jersey15-Regular.ttf', 27); b = F('Jersey10-Regular.ttf', 56 / 3)
        text(a, 15, 2, 'Split Bell', WHITE, None, font=t, fix=False); fx = dict(font=b, fix=False); h = [33, 50, 74]
    else:
        fx = dict(fix=k > 0); h = [36, 51, 75]
        if k == 2: text(a, 15, 5, 'Split Bell', WHITE, None, font=MID, fix=False)
        else: text(a, 15, 3, 'SPLIT BELL', WHITE, None, 2, **fx)
    text(a, 16, h[0], body, PALE, None, **fx); text(a, 16, h[1], 'Attack after a dash. Locked 31/50', SOFT, None, **fx); text(a, 16, h[2], 'Damage 32   +12%   640', GOLD[4], None, **fx)
    return a.out(S).crop((0, 0, 312 * S, 108 * S))
LETTERS = [(1, 'Letters 1  Yours, repaired'), (2, 'Letters 2  Old script titles'), (3, 'Letters 3  Heavy'), (4, 'Letters 4  Smooth')]

# ---- choosing a power
OFFER = [('BACKBLAST', 'Backblast', 'red', ['Your dash leaves', 'a burst behind']), ('HEAVY_LANDING', 'Heavy Landing', 'both', ['The flip pulls', 'enemies in']), ('SPLIT_BELL', 'Split Bell', 'blue', ['Enemies you kill', 'explode'])]
def gem(a, cx, cy, r, s, name, k=1, live=True):
    t = SIDE[s]
    for q in range(-r - 1, r + 2): n = r + 1 - abs(q); a.rect(cx - n, cy + q, n * 2 + 1, 1, INK)
    for q in range(-r, r + 1):
        n = r - abs(q); a.rect(cx - n, cy + q, n * 2 + 1, 1, BLACK); e = t[2] if live else t[1]
        for z in range(min(2, n + 1)): a.dot(cx - n + z, cy + q, t[3] if live and q < 0 else e); a.dot(cx + n - z, cy + q, e if q < 0 else t[1])
    icon(a, name, cx - 5 * k + 1, cy - 5 * k + 1, WHITE if live else SOFT, k, None)
def prompt(a, x, y, key, what):
    w = size(key) + 5; a.rect(x, y + 1, w, 13, PALE); a.rect(x, y + 13, w, 1, FAINT); text(a, x + 2, y, key, BLACK, None); text(a, x + w + 4, y, what, PALE); return w + 10 + size(what)
def pick_world(mix=False):
    a = scene('portal/0480.png'); c = (340, 246); pos = [(268, 222), (340, 298), (416, 222)]; on = 0
    for i, (x, y) in enumerate(pos):
        n, t, s, l = OFFER[i]
        for q in range(-5, 6): w = int(13 * (1 - (q / 5.5) ** 2) ** .5); a.rect(x - w, y + 20 + q // 2, w * 2, 1, BLACK, 110)
        gem(a, x, y, 15 if i == on else 12, s, n, 1, i == on)
        for z in range(5): g = random.Random(i * 9 + z); a.dot(x + g.randint(-10, 10), y + g.randint(14, 24), SIDE[s][2])
    x, y = pos[0]; text(a, x - 22, y - 32 - 6 * mix, 'Backblast', WHITE, right=True, **(dict(font=MID, fix=False) if mix else {})); text(a, x - 22, y - 17, 'Your dash leaves a burst behind', PALE, right=True)
    return a
def pick_cards():
    a = scene('portal/0480.png', .72); text(a, 320, 30, 'TAKE ONE', WHITE, scale=2, middle=True); on = 1
    for i, (n, t, s, l) in enumerate(OFFER):
        w, h = 124, 176; x, y = 118 + i * 140, 84 - (8 if i == on else 0); T = SIDE[s]; live = i == on
        a.rect(x, y, w, h, BLACK, 245); a.frame(x, y, w, h, T[2] if live else T[0])
        for q in range(0, 34): a.rect(x + 1, y + 1 + q, w - 2, 1, T[0], int(150 * (1 - q / 34) ** 1.2) // 26 * 26)
        icon(a, n, x + w // 2 - 20, y + 26, T[2] if live else T[1], 4, None)
        text(a, x + w // 2, y + 84, t, WHITE if live else SOFT, None, middle=True); a.rect(x + 34, y + 104, w - 68, 1, T[1])
        for j, r in enumerate(l): text(a, x + w // 2, y + 112 + j * 15, r, PALE if live else FAINT, None, middle=True)
    prompt(a, 276, 296, 'Space', 'Take'); return a
def pick_rows():
    a = scene('portal/0480.png'); a.keep = a.base.copy()
    mist(a, (292 + 8 * wave(Y, 7, 3) + 4 * wave(Y, 19, 4) - X) / 70, [(C('140c22'), .4), (C('110a1b'), .7), (C('0e0816'), .86), (BLACK, .95)], 3, .3)
    text(a, 34, 62, 'TAKE ONE', WHITE, scale=2); on = 1
    for i, (n, t, s, l) in enumerate(OFFER):
        y = 112 + i * 50; live = i == on; T = SIDE[s]
        a.rect(34, y, 2, 32, T[2] if live else T[1]); icon(a, n, 46, y + 6, T[2] if live else T[1], 2, None)
        text(a, 78 + 3 * live, y - 1, t, WHITE if live else SOFT, None); text(a, 78 + 3 * live, y + 15, ' '.join(l), PALE if live else FAINT, None)
    prompt(a, 34, 272, 'Space', 'Take'); return a
def pick_sides():
    a = scene('portal/0480.png'); a.keep = a.base.copy()
    mist(a, (190 + 8 * wave(Y, 7, 3) + 4 * wave(Y, 19, 4) - X) / 70, MIST_RED, 3, .3); a.keep = a.base.copy()
    mist(a, (X - 456 - 8 * wave(Y, 7, 5) - 4 * wave(Y, 19, 6)) / 70, MIST_BLUE, 9, .3)
    for (n, t, s, l), x, live in ((OFFER[0], 76, True), (OFFER[2], 562, False)):
        gem(a, x, 128, 27, s, n, 2, live); text(a, x, 166, t, WHITE if live else SOFT, middle=True)
        for j, r in enumerate(l): text(a, x, 184 + j * 14, r, PALE if live else FAINT, middle=True)
    text(a, 320, 34, 'Feed one blade', WHITE, middle=True); return a
PICKS = [('Pick 1  Pieces at the portal', pick_world), ('Pick 2  Three cards', pick_cards), ('Pick 3  Three rows', pick_rows), ('Pick 4  Red side or blue side', pick_sides)]

def grid(name, cells, gap=20):
    w, h = cells[0][1].size; s = Image.new('RGB', (w * 2 + gap, (h + 60) * -(-len(cells) // 2)), INK); d = ImageDraw.Draw(s); d.fontmode = '1'
    for k, (t, im) in enumerate(cells): x, y = k % 2 * (w + gap), k // 2 * (h + 60); m = mask(t); s.paste(WHITE, (x + 5, y + 4), m.resize((m.width * 3, m.height * 3), 0)); s.paste(im, (x, y + 56))
    s.save(OUT / name)
if __name__ == '__main__':
    OUT.mkdir(exist_ok=True); want = sys.argv[1:] or ['frames', 'marks', 'letters', 'picks', 'mix']
    if 'frames' in want:
        c = [(t, f().out(2)) for t, f in FRAMES]; grid('Frames.png', c)
        for t, im in c: im.save(OUT / f'{t.split("  ")[0]}.png')
    if 'marks' in want: grid('Marks.png', [(t, mark(k + 1).out(4).crop((0, 0, 1000, 480))) for k, t in enumerate(MARKS)])
    if 'letters' in want: grid('Letters.png', [(t, letters(k)) for k, t in LETTERS])
    if 'mix' in want: grid('My mix.png', [('Paused, on lava', frame_mist('lava/0300.png', True, 'Floor 13, Dungeon').out(2)), ('A power at the portal', pick_world(True).out(2))])
    if 'picks' in want:
        c = [(t, f().out(2)) for t, f in PICKS]; grid('Picks.png', c)
        for t, im in c: im.save(OUT / f'{t.split("  ")[0]}.png')
