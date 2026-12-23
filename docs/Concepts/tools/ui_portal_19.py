"""UI 02: portal pick sketches, and the sheets made from film frames."""
import math, random
from pathlib import Path
from PIL import Image, ImageDraw
from ui_kit import *

OUT = DOCS / 'Media/UI 02'; TEST = Path.home() / '.cache/rr-ui-test'
BIG = ImageFont.truetype(str(DOCS.parent / 'assets/BitPotionExt.ttf'), 48)
M = [C('4B2720'), C('8A5A2B'), C('C8923E'), C('F2CF7A')]
def glow(a, x, y, w, c, power=.5):
    B = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5]
    for j in range(-w // 2, w // 2 + 1):
        for i in range(-w, w + 1):
            r = math.hypot(i / w, j / (w / 2))
            if r < 1 and (1 - r) * power * 1.6 > (B[(int(y + j) & 3) * 4 + (int(x + i) & 3)] + .5) / 16: a.dot(x + i, y + j, c, 200)
def shard(a, x, y, icon, live):
    glow(a, x, y + 22, 26 if live else 17, GOLD[3] if live else M[1], .8 if live else .45)
    for k in range(5): a.dot(x + (-7, 6, -3, 8, 1)[k], y + 12 + (k * 5) % 9, GOLD[4])
    r = 15 if live else 12
    a.poly([(x - 2, y - r - 3), (x + r, y - 3), (x + 4, y + r + 3), (x - r, y + 4)], INK); a.poly([(x - 2, y - r), (x + r - 2, y - 2), (x + 3, y + r), (x - r + 2, y + 3)], M[2] if live else M[1])
    a.poly([(x - 2, y - r), (x + r - 2, y - 2), (x, y)], M[3] if live else M[2]); a.poly([(x - 2, y - r + 4), (x + r - 5, y - 2), (x + 2, y + r - 4), (x - r + 5, y + 2)], NIGHT)
    a.icon(icon, x - 5, y - 5, WHITE if live else GOLD[3])
def card(a, x, y, title, line, w=150):
    a.rect(x, y, w, 32, INK); a.frame(x + 1, y + 1, w - 2, 30, GRAY); a.text(x + 7, y + 1, title, GOLD[4], None); a.text(x + 7, y + 14, line, C('CBBED2'), None)
def p1():
    a = Art(OUT / 'Base portal.png'); c = (357, 261); spots = [(262, 236, 'hook', True), (452, 246, 'blade', False), (356, 316, 'drop', False)]
    for x, y, _, live in spots:
        for k in range(16):
            t = k / 16
            if k % 2: a.rect(x + (c[0] - x) * t, y + 20 + (c[1] - y - 20) * t, 1, 1, M[2])
    for x, y, i, live in spots: shard(a, x, y, i, live)
    card(a, 94, 214, 'CHAIN HOOK', 'Attack after a dash to pull', 148); return a
def p2():
    a = Art(OUT / 'Base channel.png'); x0, y0 = 317, 201
    for n, (icon, c) in enumerate((('hook', GOLD[3]), ('blade', GRAY), ('drop', GRAY))):
        mid = (150, 30, 270)[n]
        for t in range(-520, 521):
            q = math.radians(mid - t / 10); live = n == 0
            for r in range(5 if live else 3): a.dot(x0 + math.cos(q) * (52 + r), y0 - math.sin(q) * (30 + r * .6), WHITE if live and r == 2 else c)
        q = math.radians(mid); x, y = x0 + math.cos(q) * 78, y0 - math.sin(q) * 50 - (6 if n < 2 else -2)
        a.blob(x, y, 10, INK, n + 3, .08); a.blob(x, y, 8.4, c if n == 0 else DUSK, n + 3, .08); a.icon(icon, x - 5, y - 5, INK if n == 0 else C('8A7A92'))
    card(a, 84, 130, 'CHAIN HOOK', 'Attack after a dash to pull', 148); return a
def p3():
    a = Art(OUT / 'Base fall.png')
    for k, (icon, live) in enumerate((('blade', False), ('hook', True), ('drop', False))):
        x, y = 210 + k * 110, 172 - 12 * (k == 1)
        for j in range(60): 
            if j % 3: a.dot(x + (j % 7 - 3), y - 20 - j, GOLD[3] if live else M[1])
        shard(a, x, y, icon, live)
    card(a, 246, 204, 'CHAIN HOOK', 'Attack after a dash to pull', 148); return a
def p4():
    a = Art(OUT / 'Base portal.png'); g = random.Random(2)
    for k in range(120):
        t = k / 120; x = 357 + (330 - 357) * t + 34 * math.sin(t * math.pi); y = 250 - 62 * t; s = 3 if t > .85 else 2 if t > .4 else 1
        a.rect(x, y, s, s, GOLD[4] if t > .7 else GOLD[3])
        if g.random() < .3: a.dot(x + g.randint(-7, 7), y + g.randint(-6, 8), GOLD[3])
    glow(a, 326, 186, 34, GOLD[3], .7); a.rect(196, 58, 248, 34, INK); a.rect(196, 58, 248, 1, M[2]); a.rect(196, 91, 248, 1, M[2])
    shard(a, 214, 75, 'hook', False); a.text(236, 59, 'YOU TOOK THE CHAIN HOOK', GOLD[4], None); a.text(236, 73, 'Attack after a dash to pull', C('CBBED2'), None); return a
def sheet(name, cells, cols=2, w=960):
    h = w * 9 // 16; n = -(-len(cells) // cols); s = Image.new('RGB', (w * cols + 20 * (cols - 1), (h + 60) * n), INK); d = ImageDraw.Draw(s); d.fontmode = '1'
    for k, (label, im) in enumerate(cells):
        x, y = k % cols * (w + 20), k // cols * (h + 60); d.text((x + 10, y + 2), label, font=BIG, fill=WHITE); s.paste(im.resize((w, h), Image.LANCZOS if im.width % w else 0), (x, y + 56))
    s.save(OUT / name)
if __name__ == '__main__':
    shot = lambda f: Image.open(TEST / f).convert('RGB').resize((1280, 720), 0)
    sheet('Portal picks.png', [('P 1  Three pieces around it', p1().out()), ('P 2  Where you stand', p2().out()), ('P 3  While falling', p3().out()), ('P 4  No choice', p4().out())])
    sheet('Health four ways.png', [('H 1  Hidden', shot('shots/four/0130.png')), ('H 2  Over his head when hurt', shot('shots/four/0132.png')), ('H 3  In his picture', shot('shots/four/0134.png')), ('H 4  Bar in the corner', shot('shots/four/0136.png'))])
    sheet('Rage moments.png', [('Hit', shot('films/health/0120.png')), ('Almost there', shot('films/rage/0354.png')), ('Revenge starts', shot('films/rage/0378.png')), ('Revenge running out', shot('films/rage/0460.png'))])
    m = shot('films/health/0120.png'); d = ImageDraw.Draw(m); d.fontmode = '1'; f = ImageFont.truetype(str(DOCS.parent / 'assets/BitPotionExt.ttf'), 48)
    d.line((875, 40, 875, 4), fill=WHITE, width=2); d.line((265, 40, 265, 22), fill=WHITE, width=2)
    for n, x, y in ((1, 860, 40), (2, 250, 40), (3, 555, 246), (4, 30, 590), (5, 92, 610), (6, 150, 630), (7, 1180, 230), (8, 60, 330)):
        d.rectangle((x - 4, y, x + 30, y + 38), fill=INK, outline=WHITE, width=2); d.text((x + 6, y - 4), str(n), font=f, fill=GOLD[4])
    m.save(OUT / 'Map.png')
