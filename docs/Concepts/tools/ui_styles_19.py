"""Style study: the same HUD, the same moment, six looks."""
import math, random
from PIL import Image, ImageDraw
from ui_kit import *

OUT = DOCS / 'Media/UI style 01'; BASE = DOCS / 'Media/UI 02/Base fight.png'
RAGE, NEW, XP = 372, 392, 240
FLOORS, HERE = 5, 2          # third floor of five
SLOT = [('dash', 0), ('hook', 9)]
RELICS = ['blade', 'drop', 'hands']
PLAIN = [INK, C('504057'), C('8A7A92'), C('F4ECF0')]
def rows(): return [(628, 60 + i * 26, i) for i in range(FLOORS)]

def ink(a):
    g = random.Random(4)
    top = bot = 0
    for x in range(640):
        if x % 3 == 0: bot = max(-2, min(4, bot + g.choice((-1, 0, 0, 1))))
        a.rect(x, 0, 1, 15 + bot, INK)
        if g.random() < .018: a.rect(x, 14, g.choice((1, 2)), g.randint(5, 16), INK)
    for y in range(5, 14):                       # dry brush: every hair stops somewhere else
        end = RAGE - g.randint(0, 26) + (8 if 7 < y < 12 else 0); gap = 0
        for x in range(end):
            if x > end - 90 and g.random() < .05: gap = g.randint(3, 14)
            gap -= 1
            if gap > 0 and x > end - 90: continue
            a.dot(x, y, GOLD[4] if y == 6 and g.random() < .7 else GOLD[3] if y < 8 else GOLD[2])
    for y in range(6, 13): a.rect(RAGE + 3, y, NEW - RAGE + g.randint(-6, 8), 1, WHITE)
    for _ in range(26): a.rect(NEW + abs(g.gauss(6, 14)), 8 + g.gauss(3, 7), *(2, 2) if g.random() < .3 else (1, 1), WHITE)
    for x in range(XP): a.rect(x, 1 + (x // 17 % 3 == 0), 1, 2 if x < XP - 20 or x % 3 else 0, ICE[4])
    a.blob(23, 338, 19, INK, 3, .22); a.blob(46, 350, 4, INK, 8); a.blob(8, 312, 2.5, INK, 2); a.blob(44, 320, 1.6, INK, 5)
    a.face(8, 323, [INK, C('5A5A60'), C('B8B8BC'), WHITE])
    for k, (name, cool) in enumerate(SLOT):
        x, y = 60 + k * 26, 344 + cool; a.blob(x, y, 11, INK, 20 + k, .15)
        for t in range(300):
            q = t / 300 * math.tau
            if g.random() < 1 - t / 420: a.dot(x + math.cos(q) * (11 + t / 200), y + math.sin(q) * (11 + t / 200), WHITE if not cool else GRAY)
        a.icon(name, x - 5, y - 5, WHITE if not cool else GRAY)
    for k, name in enumerate(RELICS): a.blob(114 + k * 18, 349, 8, INK, 30 + k, .2); a.icon(name, 109 + k * 18, 344, WHITE)
    for x, y, i in rows():
        if i < FLOORS - 1:
            for j in range(26): a.rect(x - 1 + (j // 7 % 2), y + j, 2 if i < HERE else 1, 1, INK if i < HERE else GRAY)
        a.blob(x, y, 6 if i == HERE else 7 if i == 4 else 4, INK, 40 + i)
        a.blob(x, y, 3.4 if i == HERE else 3.6 if i == 4 else 1.8, WHITE if i <= HERE else BLOOD[2] if i == 4 else GRAY, 50 + i)
    for y in range(272, 304):
        n = 1 - ((y - 288) / 17) ** 2; l = 320 - 92 * n ** .4 - g.randint(0, 9); a.rect(l, y, 184 * n ** .4 + g.randint(4, 26), 1, INK)
    a.text(320, 271, 'CHAIN HOOK', WHITE, None, 1, 0, True); a.text(320, 284, 'Attack after a dash to pull', C('B8B8BC'), None, 1, 0, True)

STONE = [C('2B2E3D'), C('454B5E'), C('5B6478'), C('717B8E'), C('929BAA')]
def slab(a, x, y, w, h, seed=1):
    g = random.Random(seed)
    for j in range(h):
        for i in range(w): a.dot(x + i, y + j, STONE[2])
    for _ in range(w * h // 60):
        i, j = g.randrange(w), g.randrange(h); c = STONE[g.choice((1, 3))]
        for k in range(g.randint(2, 6)): 
            if i + k < w: a.dot(x + i + k, y + j, c)
    a.rect(x, y, w, 1, STONE[4]); a.rect(x, y, 1, h, STONE[3]); a.rect(x, y + h - 1, w, 1, STONE[0]); a.rect(x + w - 1, y, 1, h, STONE[1])
    for cx, cy in ((x, y), (x + w - 1, y), (x, y + h - 1), (x + w - 1, y + h - 1)): a.d[max(0, min(639, cx)), max(0, min(359, cy))] = (0, 0, 0, 0)
def hollow(a, x, y, w, h, c=INK): a.rect(x, y, w, h, c); a.rect(x, y, w, 1, STONE[0]); a.rect(x, y + h, w, 1, STONE[4]); a.rect(x + w, y, 1, h, STONE[3])
def stone(a):
    g = random.Random(9)
    for k in range(10): slab(a, k * 64, 0, 64, 17, k)
    hollow(a, 0, 2, 640, 3); hollow(a, 0, 7, 640, 7)
    a.rect(0, 3, XP, 2, ICE[3]); a.rect(0, 3, XP, 1, ICE[5])
    for x in range(RAGE):
        hot = g.random(); a.rect(x, 8, 1, 6, GOLD[2]); a.dot(x, 8, GOLD[3]); a.dot(x, 13, GOLD[1])
        if hot < .12: a.dot(x, g.randint(9, 12), GOLD[4])
    a.rect(RAGE, 7, NEW - RAGE, 7, WHITE)
    for k in range(1, 10): a.rect(k * 64, 0, 1, 17, STONE[0])
    for x0 in (150, 455, 590):
        x, y = x0, 16
        for _ in range(9): a.dot(x, y, STONE[0]); y -= 1 if y in (16, 15, 6, 5, 1) else 0; x += g.choice((1, 1, 0))
    slab(a, 3, 318, 38, 40, 21); hollow(a, 7, 322, 30, 30, NIGHT); a.face(7, 322, PLAIN)
    for k, (name, cool) in enumerate(SLOT):
        slab(a, 46 + k * 28, 332, 25, 26, 30 + k); hollow(a, 50 + k * 28, 336, 17, 17, NIGHT)
        if cool: a.rect(50 + k * 28, 345, 17, 8, GOLD[1])
        a.icon(name, 53 + k * 28, 340, GOLD[4] if not cool else GRAY)
    for k, name in enumerate(RELICS): slab(a, 106 + k * 19, 341, 17, 17, 40 + k); a.icon(name, 110 + k * 19, 345, STONE[0]); a.icon(name, 109 + k * 19, 344, GOLD[3])
    slab(a, 620, 48, 16, 128, 60); hollow(a, 627, 56, 2, 112)
    a.rect(627, 57, 2, 54, GOLD[2])
    for x, y, i in rows():
        r = 5 if i in (HERE, 4) else 3
        for j in range(-r, r + 1): a.rect(x - r + abs(j), y + j, (r - abs(j)) * 2 + 1, 1, WHITE if i == HERE else GOLD[3] if i < HERE else BLOOD[2] if i == 4 else STONE[0])
    slab(a, 226, 270, 188, 34, 70); a.rect(229, 273, 182, 1, STONE[1]); a.rect(229, 300, 182, 1, STONE[3])
    a.text(321, 272, 'CHAIN HOOK', STONE[4], None, 1, 0, True); a.text(320, 271, 'CHAIN HOOK', INK, None, 1, 0, True); a.text(320, 284, 'Attack after a dash to pull', INK, None, 1, 0, True)

def bare(a):
    a.rect(0, 0, XP, 1, ICE[4]); a.rect(0, 2, 640, 4, INK, 150); a.rect(0, 3, RAGE, 2, GOLD[3]); a.rect(RAGE, 2, NEW - RAGE, 4, WHITE)
    for i in range(-1, 2):
        for j in range(-1, 2): a.face(5 + i, 326 + j, [INK] * 4)
    a.face(5, 326, PLAIN)
    def mark(name, x, y, c):
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)): a.icon(name, x + dx, y + dy, INK)
        a.icon(name, x, y, c)
    for k, (name, cool) in enumerate(SLOT):
        mark(name, 44 + k * 20, 342, WHITE if not cool else GRAY); a.rect(44 + k * 20, 354, 10, 1, GRAY); a.rect(44 + k * 20, 354, 4 if cool else 10, 1, WHITE)
    for k, name in enumerate(RELICS): mark(name, 96 + k * 14, 342, C('8A7A92'))
    for x, y, i in rows():
        n = 9 if i == HERE else 5; a.rect(635 - n, y - 1, n + 1, 4 if i == 4 else 3, INK); a.rect(636 - n, y, n - 1, 2 if i == 4 else 1, WHITE if i == HERE else GOLD[3] if i < HERE else BLOOD[2] if i == 4 else GRAY)
    a.text(320, 276, 'CHAIN HOOK', WHITE, INK, 1, 0, True); a.text(320, 289, 'Attack after a dash to pull', C('B8A9C2'), INK, 1, 0, True)

def cut(a):
    def slant(x, y, w, h, c, k=.6, al=255): a.poly([(x + int(h * k), y), (x + w + int(h * k), y), (x + w, y + h), (x, y + h)], c, al)
    slant(-30, 0, 700, 17, INK); slant(-30, 0, XP + 30, 2, ICE[4], .6); slant(-30, 4, RAGE + 28, 9, GOLD[2]); slant(-30, 4, RAGE + 29, 3, GOLD[3])
    slant(RAGE + 1, 3, NEW - RAGE, 11, WHITE)
    for k in range(3): slant(NEW + 6 + k * 8, 5 + k, 4 - k, 7 - k * 2, WHITE)
    slant(528, 12, 130, 11, WHITE); slant(532, 12, 130, 9, INK); a.text(570, 9, 'LEVEL 4', WHITE, None)
    a.poly([(-2, 312), (47, 306), (38, 360), (-2, 360)], WHITE); a.poly([(-2, 315), (43, 310), (35, 360), (-2, 360)], BLOOD[2]); a.face(4, 324, [INK, INK, C('8A7A92'), WHITE])
    for k, (name, cool) in enumerate(SLOT):
        x = 46 + k * 32; slant(x - 1, 333 + cool, 27, 27, WHITE if not cool else GRAY, .35); slant(x + 1, 335 + cool, 23, 27, INK, .35); a.icon(name, x + 11, 342 + cool, WHITE if not cool else GRAY)
    for k, name in enumerate(RELICS): slant(114 + k * 21, 343, 17, 15, WHITE, .35); a.icon(name, 120 + k * 21, 346, INK)
    for x, y, i in rows():
        w = 22 if i == HERE else 14 if i == 4 else 9; c = WHITE if i == HERE else GOLD[3] if i < HERE else BLOOD[2] if i == 4 else GRAY
        slant(636 - w, y - 5, w + 8, 10, INK, .5); slant(638 - w, y - 3, w + 8, 6, c, .5)
    a.poly([(206, 262), (452, 254), (434, 306), (188, 306)], INK); a.poly([(206, 262), (214, 262), (196, 306), (188, 306)], BLOOD[2])
    a.text(314, 256, 'CHAIN HOOK', WHITE, None, 2, .25, True); a.text(318, 287, 'Attack after a dash to pull', GOLD[4], None, 1, 0, True)

CLOTH = [C('1D1526'), C('2C2236'), C('3F3349'), C('56485F')]
def cloth(a, x, y, w, h, seed, tones=CLOTH, rag=5, side=False):
    g = random.Random(seed); d = 0; ph = g.random() * 9
    for i in range(w):
        if i % 2 == 0: d = max(0, min(rag, d + g.choice((-2, -1, 0, 1, 1))))
        if g.random() < .02: d = rag + 3
        f = math.sin(i / 9 + ph) + .6 * math.sin(i / 4.3 + ph * 2); s = 0
        for j in range(h + d - rag // 2):
            t = 2 if f + j * .02 > .5 else 1 if f > -.7 else 0
            a.dot(x + i, y + j, tones[t])
        a.dot(x + i, y + h + d - rag // 2, tones[0] if f < .5 else tones[3])
def thread(a, x, y, w, c, step=6):
    for i in range(0, w, step): a.rect(x + i, y, step // 2, 1, c)
def banner(a):
    cloth(a, 0, 0, 640, 20, 2, rag=7)
    cloth(a, 0, 5, RAGE, 9, 3, [C('C9621F'), GOLD[2], C('F09434'), GOLD[1]], 2); a.rect(RAGE, 5, NEW - RAGE, 10, WHITE)
    g = random.Random(5)
    for k in range(7): a.line(NEW, 6 + k, NEW + g.randint(4, 15), 6 + k + g.randint(0, 5), GOLD[3] if k % 2 else WHITE)
    a.rect(0, 1, XP, 2, ICE[3]); thread(a, 0, 1, XP, ICE[5], 8); thread(a, 0, 15, 640, CLOTH[3], 8)
    cloth(a, 2, 316, 40, 42, 11, rag=6); a.face(7, 321, PLAIN); thread(a, 4, 318, 36, C('8A7A92'), 6)
    for k, (name, cool) in enumerate(SLOT):
        cloth(a, 47 + k * 28, 332 + cool, 24, 26, 12 + k, rag=5); thread(a, 49 + k * 28, 334 + cool, 20, C('8A7A92') if not cool else GRAY, 4); a.icon(name, 54 + k * 28, 340 + cool, WHITE if not cool else GRAY)
    for k, name in enumerate(RELICS): cloth(a, 106 + k * 19, 341, 16, 15, 20 + k, [BLOOD[0], BLOOD[0], BLOOD[1], BLOOD[1]], 4); a.icon(name, 109 + k * 19, 343, GOLD[4])
    for x, y, i in rows():
        if i < 4:
            for j in range(26): a.rect(x + round(1.4 * math.sin((y + j) / 6)), y + j, 2, 1, GOLD[2] if i < HERE else CLOTH[3] if j % 4 else CLOTH[1])
    for x, y, i in rows():
        r = 5 if i in (HERE, 4) else 3; a.blob(x, y, r + 1.4, INK, 60 + i, .1); a.blob(x, y, r, WHITE if i == HERE else GOLD[3] if i < HERE else BLOOD[2] if i == 4 else CLOTH[3], 60 + i, .1); a.line(x - r + 1, y - 1, x + r - 2, y + 1, CLOTH[1])
    cloth(a, 222, 268, 196, 34, 30, rag=9); thread(a, 226, 271, 188, C('8A7A92'), 6)
    a.text(320, 271, 'CHAIN HOOK', WHITE, CLOTH[0], 1, 0, True); a.text(320, 284, 'Attack after a dash to pull', C('CBBED2'), CLOTH[0], 1, 0, True)

def crown(a):
    a.rect(0, 0, 640, 15, INK); a.rect(0, 1, XP, 2, ICE[3]); a.rect(0, 1, XP, 1, ICE[5])
    a.rect(0, 5, RAGE, 8, GOLD[2]); a.rect(0, 5, RAGE, 2, GOLD[3]); a.rect(0, 12, RAGE, 1, GOLD[1]); a.rect(RAGE, 5, NEW - RAGE, 8, WHITE)
    M = [C('4B2720'), C('8A5A2B'), C('C8923E'), C('F2CF7A')]
    def spike(x, y, w, h, up=False):
        for j in range(h):
            q = round(w / 2 * (1 - j / h)); yy = y - j if up else y + j; a.rect(x - q, yy, q, 1, M[2]); a.rect(x, yy, q + 1, 1, M[1]); a.dot(x - q, yy, M[3])
    for x in range(640):
        if not (268 < x < 281 or 501 < x < 509): a.rect(x, 14, 1, 1, M[3]); a.rect(x, 15, 1, 1, M[2]); a.rect(x, 16, 1, 1, M[0])
    for k, x in enumerate(range(20, 640, 40)): 
        if k not in (6, 12): spike(x, 17, 9, 5 + 4 * (k % 2))
    def ring(x, y, w, h, gap=True):
        a.rect(x, y, w, h, NIGHT); a.frame(x, y, w, h, M[2]); a.rect(x, y, w, 1, M[3]); a.frame(x - 1, y - 1, w + 2, h + 2, M[0])
        if gap: a.rect(x + w - 6, y - 1, 4, 2, NIGHT); a.rect(x + w - 1, y + h - 9, 2, 5, NIGHT)
    ring(5, 324, 32, 32); a.face(6, 325, PLAIN)
    for k in range(3): spike(11 + k * 10, 323, 9, 6 + 5 * (k == 1), True)
    def shard(x, y, r, name, c, ready=True):
        a.poly([(x - 2, y - r - 2), (x + r + 1, y - 2), (x + 3, y + r + 1), (x - r - 1, y + 3)], M[0]); a.poly([(x - 2, y - r), (x + r - 1, y - 2), (x + 3, y + r - 1), (x - r + 1, y + 3)], M[2] if ready else GRAY)
        a.poly([(x - 2, y - r + 3), (x + r - 4, y - 2), (x + 2, y + r - 4), (x - r + 4, y + 2)], NIGHT); a.icon(name, x - 5, y - 5, c)
    shard(57, 341, 16, 'dash', WHITE); shard(90, 350, 16, 'hook', GRAY, False)
    for k, name in enumerate(RELICS): shard(121 + k * 25, 346, 12, name, GOLD[4])
    a.rect(627, 60, 3, 104, M[0]); a.rect(628, 60, 1, 52, M[3])
    for x, y, i in rows():
        r = 6 if i in (HERE, 4) else 4
        for j in range(-r, r + 1): a.rect(x - r + abs(j), y + j, (r - abs(j)) * 2 + 1, 1, M[0])
        r -= 1
        for j in range(-r, r + 1): a.rect(x - r + abs(j), y + j, (r - abs(j)) * 2 + 1, 1, WHITE if i == HERE else M[3] if i < HERE else BLOOD[2] if i == 4 else GRAY)
    ring(226, 272, 188, 32, False); a.rect(300, 271, 9, 3, NIGHT); a.rect(330, 302, 14, 3, NIGHT)
    for x, h in ((234, 6), (244, 10), (254, 6), (386, 6), (396, 10), (406, 6)): spike(x, 271, 8, h, True)
    a.text(320, 272, 'CHAIN HOOK', M[3], None, 1, 0, True); a.text(320, 285, 'Attack after a dash to pull', C('CBBED2'), None, 1, 0, True)

STYLES = [('US 1', 'Ink', ink), ('US 2', 'Carved stone', stone), ('US 3', 'Almost nothing', bare), ('US 4', 'Sharp cuts', cut), ('US 5', 'Torn cloth', banner), ('US 6', 'Broken crown', crown)]
if __name__ == '__main__':
    OUT.mkdir(exist_ok=True); shots = []
    for code, name, draw in STYLES:
        a = Art(BASE); draw(a); im = a.out(2); im.save(OUT / f'{code} {name}.png'); shots.append((code, name, im))
    big = ImageFont.truetype(str(DOCS.parent / 'assets/BitPotionExt.ttf'), 48)
    W, H = 960, 540; s = Image.new('RGB', (W * 2 + 20, (H + 60) * 3), INK); d = ImageDraw.Draw(s); d.fontmode = '1'
    z = Image.new('RGB', (1500, 370 * 6), INK); dz = ImageDraw.Draw(z); dz.fontmode = '1'
    for k, (code, name, im) in enumerate(shots):
        x, y = k % 2 * (W + 20), k // 2 * (H + 60); d.text((x + 10, y + 2), f'{code}  {name}', font=big, fill=WHITE); s.paste(im.resize((W, H), Image.LANCZOS), (x, y + 56))
        y = k * 370; dz.text((10, y), f'{code}  {name}', font=big, fill=WHITE)
        z.paste(im.crop((0, 600, 370, 720)).resize((740, 240), 0), (0, y + 56)); z.paste(im.crop((640, 0, 1010, 50)).resize((740, 100), 0), (760, y + 56)); z.paste(im.crop((455, 510, 825, 613)).resize((740, 206), 0), (760, y + 166))
    s.save(OUT / 'All six.png'); z.save(OUT / 'Close up.png')
