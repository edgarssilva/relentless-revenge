"""Weapon 02: Thorn and ash, pushed. Six shapes drawn from the same bones as Weapon 1, roughed here and inked by Krea 2.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python weapons_big_24.py rough out_dir
    ... python weapons_big_24.py ink out_dir seed strength ["Thorn 2" ...]          (needs serve.sh)
"""
import os, sys
import numpy as np
from PIL import Image, ImageChops, ImageDraw
from scipy import ndimage
from weapons_23 import LOOK
from weapons_hold_23 import curve, cut_him, inked, pieces, redder, turned

W, H, GUARD = 1024, 1216, 930                                                  # page, and how far down the guard sits
RED, BLACK, STEEL, WHITE, PAGE = (156, 38, 51), (10, 10, 10), (186, 188, 196), (238, 239, 242), (225, 225, 225)
# edge: from guard to tip, cutting side then back, x from the middle, y up. thorns: side (-1 cutting, 1 back), how far up 0..1, how long, how wide, how far they lean to the tip. red: where the color sits
T = {
 'Thorn 1': dict(name='The same, wide', edge=[(-92, 0), (-108, 230), (-104, 470), (-52, 700), (150, 880)], back=[(92, 0), (84, 230), (92, 470), (116, 680), (150, 880)], thorns=[(-1, .1, 52, 70, 6), (-1, .27, 58, 80, 6), (-1, .52, 54, 80, 6), (1, .2, 40, 60, 0), (1, .45, 36, 56, 0), (1, .7, 32, 50, 0)], red='middle',
   words='long, wide and gracefully curved, the color runs as a broad band through the middle of the blade, a few thorns stick out of both edges, a long hooked guard'),
 'Thorn 2': dict(name='Few giant thorns', edge=[(-78, 0), (-114, 210), (-118, 430), (-76, 650), (40, 810), (196, 892)], back=[(80, 0), (46, 210), (42, 430), (78, 640), (196, 892)], thorns=[(1, .12, 130, 130, 90), (1, .36, 120, 130, 90), (1, .6, 100, 120, 84)], red='middle',
   words='long, wide and gracefully curved with a clean cutting edge, and only three enormous hooked thorns on its back that lean towards the tip'),
 'Thorn 3': dict(name='Heavy tip', edge=[(-60, 0), (-74, 200), (-128, 440), (-150, 640), (-40, 800), (170, 880)], back=[(60, 0), (52, 220), (62, 440), (96, 660), (170, 880)], thorns=[(1, .16, 60, 80, 40), (1, .38, 66, 86, 44), (1, .6, 70, 90, 48), (-1, .1, 44, 60, 0)], red='edge',
   words='narrow at the guard and swelling into a huge heavy belly near the tip, its whole cutting edge is a broad band of color, thorns on the back'),
 'Thorn 4': dict(name='Whole edge red', edge=[(-78, 0), (-114, 210), (-118, 430), (-76, 650), (40, 810), (196, 892)], back=[(80, 0), (46, 210), (42, 430), (78, 640), (196, 892)], thorns=[(1, .14, 74, 90, 46), (1, .34, 74, 90, 46), (1, .54, 68, 84, 42), (1, .73, 54, 70, 36)], red='edge',
   words='long, wide and gracefully curved, the whole cutting edge is one broad band of color almost half of the blade, a row of four big thorns on the back'),
 'Thorn 5': dict(name='Big hook', edge=[(-86, 0), (-146, 200), (-160, 430), (-110, 660), (40, 830), (216, 860)], back=[(86, 0), (44, 210), (28, 430), (62, 620), (140, 770), (216, 860)], thorns=[(-1, .16, 58, 80, 20), (-1, .4, 60, 84, 24), (1, .1, 54, 74, 20)], red='middle',
   words='very wide and strongly curved like a giant claw, the tip hooks far over, thorns near the guard'),
 'Thorn 6': dict(name='Lightning crack', edge=[(-78, 0), (-114, 210), (-118, 430), (-76, 650), (40, 810), (196, 892)], back=[(80, 0), (46, 210), (42, 430), (78, 640), (196, 892)], thorns=[(1, .15, 78, 96, 50), (1, .4, 78, 96, 50), (1, .64, 64, 84, 40), (-1, .1, 50, 66, 0)], red='crack',
   words='long, wide and gracefully curved, a thick jagged crack shaped like lightning runs through the middle of the blade from the guard to the tip, big thorns on the back'),
}

def at(line, t):
    """Point and direction at part t of a line."""
    p = np.array(line, float); run = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(p, axis=0).T))]); s = t * run[-1]; q = np.array([np.interp(s, run, p[:, k]) for k in (0, 1)]); r = np.array([np.interp(min(s + 6, run[-1]), run, p[:, k]) for k in (0, 1)]) - np.array([np.interp(max(s - 6, 0), run, p[:, k]) for k in (0, 1)]); return q, r / np.hypot(*r)
def one(d, cx, k, dark):
    up = lambda p: (cx + p[0], GUARD - p[1]); e, b = curve(k['edge']), curve(k['back']); main, line = (BLACK if dark else STEEL), (8, 8, 8)
    for side, t, long, wide, lean in k['thorns']:
        l = e if side < 0 else b; q, v = at(l, t); out = np.array([-v[1], v[0]]) * (1 if side < 0 else -1); a, c = at(l, max(0, t - wide / 2 / 900))[0] - out * 14, at(l, t + wide / 2 / 900)[0] - out * 14; tip = q + out * long + v * lean; mid = (a + tip) / 2 + out * long * .16; pts = [up(p) for p in curve([a, mid, tip])] + [up(p) for p in curve([tip, (c + tip) / 2 - v * lean * .1 - out * long * .12, c])]
        d.polygon(pts, fill=main); d.line(pts, fill=line, width=7, joint='curve')
    d.polygon([up(p) for p in e + b[::-1]], fill=main); n = 60; mid = lambda t, f: tuple(at(e, t)[0] * (1 - f) + at(b, t)[0] * f); band = lambda f0, f1, t0=0, t1=1: [up(mid(t, f0(t))) for t in np.linspace(t0, t1, n)] + [up(mid(t, f1(t))) for t in np.linspace(t1, t0, n)]
    if not dark: d.polygon(band(lambda t: 0, lambda t: .42), fill=WHITE)
    if k['red'] == 'middle': d.polygon(band(lambda t: .5 - .19 * (1 - t ** 3), lambda t: .5 + .19 * (1 - t ** 3), .02, .9), fill=RED if dark else BLACK)
    if k['red'] == 'edge': d.polygon(band(lambda t: 0, lambda t: .46), fill=RED if dark else WHITE); dark or d.polygon(band(lambda t: .46, lambda t: .56, 0, .96), fill=BLACK)
    if k['red'] == 'crack':
        z = [.36, .66, .3, .7, .34, .64, .4, .56, .5]; ts = np.linspace(.01, .93, len(z)); f = lambda t: np.interp(t, ts, z); g = lambda t: .17 * (1 - t ** 2.4); d.polygon(band(lambda t: f(t) - g(t), lambda t: f(t) + g(t), .01, .93), fill=RED if dark else BLACK)
    d.line([up(p) for p in e], fill=line, width=8, joint='curve'); d.line([up(p) for p in b], fill=line, width=8, joint='curve')
    for s in (-1, 1): d.polygon([up(p) for p in curve([(0, 22), (s * 90, 16), (s * 150, 20), (s * 176, -40 if s < 0 else 66)])] + [up(p) for p in curve([(s * 176, -40 if s < 0 else 66), (s * 140, -22), (s * 80, -26), (0, -26)])], fill=BLACK)
    d.polygon([up(p) for p in ((-32, -20), (32, -20), (26, -140), (14, -236), (-44, -236), (-36, -140))], fill=BLACK); d.polygon([up(p) for p in ((-48, -226), (18, -226), (8, -268), (-84, -262))], fill=BLACK if dark else STEEL, outline=line)
def grown(f):
    """Thorn 1: the drawing of Weapon 1 itself. The blade grows a lot and gets wider, the grip only a little, and the red line becomes a band."""
    s = Image.new('RGB', (W, H), PAGE)
    for w, cx in zip(pieces(Image.open(f).convert('RGB')), (238, 742)):
        cut = round(w.height * .7); top, low = w.crop((0, 0, w.width, cut)), w.crop((0, cut - 14, w.width, w.height)); a = np.asarray(top).copy(); v = a[..., :3].astype(int); inner = ndimage.binary_erosion(a[..., 3] > 200, iterations=16)
        line = (v[..., 0] - v[..., 1] > 50) if (v[..., 0] - v[..., 1] > 50).sum() > 900 else (v.max(-1) < 60) & inner; line = ndimage.binary_opening(line, iterations=2); red = (v[..., 0] - v[..., 1] > 50).sum() > 900
        wide = ndimage.binary_dilation(line, np.ones((1, 15))) & ndimage.binary_erosion(a[..., 3] > 200, iterations=7); a[wide, :3] = RED if red else BLACK; top = Image.fromarray(a).resize((round(w.width * 2.45), GUARD - 30), Image.LANCZOS); low = low.resize((round(w.width * 1.5), H - GUARD - 20), Image.LANCZOS)
        g = lambda im, row: np.where(np.asarray(im.getchannel('A'))[row] > 128)[0].mean(); x = cx - top.width // 2; s.paste(top, (x, 26), top); s.paste(low, (round(x + g(top, -6) - g(low, 40)), GUARD - 16), low)
    return s
def mixed(f):
    """The mix I suggest: Thorn 1 with three thorns on its back, a bit smaller than the ones on Thorn 2."""
    s = grown(f); d = ImageDraw.Draw(s); dark = np.abs(np.asarray(s).astype(int) - PAGE[0]).max(-1) > 60
    for x0, x1, fill in ((0, 500, BLACK), (505, W, STEEL)):
        for y, long in ((800, 92), (610, 88), (425, 76)):
            e = lambda r: x0 + np.where(dark[r, x0:x1])[0].max() - 10; pts = [(e(y + 56), y + 56), (e(y) + long * .62, y + 6), (e(y) + long, y - 74), (e(y) + long * .3, y - 58), (e(y - 62), y - 62)]; d.polygon(pts, fill=fill); d.line(pts, fill=(8, 8, 8), width=8, joint='curve')
    return s
MIX = dict(name='My advice', words='long, wide and gracefully curved, the color runs as a broad band through the middle of the blade, three big hooked thorns on its back lean towards the tip, a long hooked guard')
def rough(k):
    if k is MIX: return mixed(os.path.join(DRAWN, '../../Weapon 01/Alone/Weapon 1.png'))
    if k is T['Thorn 1']: return grown(os.path.join(DRAWN, '../../Weapon 01/Alone/Weapon 1.png'))
    s = Image.new('RGB', (W, H), PAGE); d = ImageDraw.Draw(s); one(d, 232, k, True); one(d, 738, k, False); return s
def words(k): return ('Two huge heavy fantasy daggers with exactly the same shape and swapped colors, side by side, points up. Each blade is ' + k['words'] + '. Short hooked black guard, short black wrapped handle. The left blade is solid black and its color is bright blood red. The right blade is pale bright steel with a white cutting edge and black where the other one is red. ' + LOOK).replace('deep blood red', 'bright blood red')

DRAWN = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../Media/Moves 03/Drawings'); EMPTY = os.path.join(DRAWN, '../../Weapon 01/Empty hands.png')
PAD = (700, 940, 800, 420)                                                     # room for the longest blades: left, top, right, bottom
# feet: the ground under him. size: how big this drawing is next to the others. gone: old daggers to paint out. Then his right and left hand: middle of the fist, where the blade points,
# turned over or not, and the outline of the hand when the blade passes in front of him (without one it lies behind him)
POSES = {
 'Strike': dict(file=EMPTY, feet=(470, 935), size=.9, gone=[], hands=[((168, 592), (-.86, .51), True, None), ((934, 634), (.84, .54), False, None)]),
 'Standing': dict(file='front idle.png', feet=(440, 955), size=.83, gone=[[(20, 745), (20, 720), (204, 622), (216, 624), (220, 650), (226, 680), (229, 692), (60, 765)]],
    hands=[((276, 618), (-.88, .47), True, None), ((653, 668), (-.82, .57), True, [(637, 560), (635, 602), (601, 639), (606, 658), (621, 663), (653, 715), (663, 702), (677, 689), (700, 671), (692, 644), (684, 621), (679, 595), (687, 560)])]),
 'First hit': dict(file='front hit1.png', feet=(500, 960), size=.83, gone=[[(20, 645), (20, 600), (222, 460), (236, 462), (251, 490), (262, 518), (284, 540), (292, 560), (280, 572), (60, 655)]],
    hands=[((288, 505), (-.89, .46), True, None), ((1055, 502), (-.42, .91), True, [(992, 400), (1001, 431), (1013, 462), (1004, 481), (1002, 521), (1035, 537), (1070, 565), (1074, 540), (1090, 515), (1073, 481), (1057, 462), (1045, 400)])]),
 'End of the dash': dict(file='front through.png', feet=(440, 960), size=.83, gone=[[(245, 0), (300, 0), (296, 98), (325, 103), (325, 115), (298, 125), (256, 142), (234, 146), (228, 138), (232, 130), (252, 120)], [(905, 205), (916, 200), (1152, 90), (1152, 250), (945, 300), (942, 348), (925, 348), (917, 328), (915, 300), (914, 252)]],
    hands=[((266, 164), (.2, -.98), True, None), ((888, 285), (.87, -.49), False, None)]),
}
GRIP = .87                                                                     # how far down the whole weapon he holds it
def posed(name, pair, long):
    """One of his finished drawings with the big blades in his hands. long: length of the whole weapon in drawing pixels, or None for empty hands."""
    k = POSES[name]; im = Image.open(k['file'] if os.path.isabs(k['file']) else os.path.join(DRAWN, k['file'])).convert('RGB'); page = tuple(int(v) for v in np.median(np.asarray(im)[:30].reshape(-1, 3), 0)); [ImageDraw.Draw(im).polygon(g, fill=page) for g in k['gone']]
    l, t, r, b = PAD; s = Image.new('RGB', (im.width + l + r, im.height + t + b), page); him = Image.new('L', s.size, 0); him.paste(cut_him(im), (l, t)); base = Image.new('RGB', s.size, page); base.paste(im, (l, t)); seen = him.copy(); blades = []
    for w, ((x, y), (dx, dy), flip, hand) in zip(pair, k['hands']):
        if not long: continue
        n = np.hypot(dx, dy); a = np.asarray(w.getchannel('A')); row = np.where(a[int(GRIP * w.height)] > 128)[0]; blades.append((turned(w, (row.mean() / w.width, GRIP), long / k['size'] * .9, flip, ((x + l, y + t), (dx / n, dy / n)), s.size), hand))
    for v, hand in blades:
        if not hand: s.paste(v, (0, 0), v); seen = ImageChops.lighter(seen, v.getchannel('A'))
    s.paste(base, (0, 0), him)
    for v, hand in blades:
        if hand: s.paste(v, (0, 0), v); seen = ImageChops.lighter(seen, v.getchannel('A')); m = Image.new('L', s.size, 0); ImageDraw.Draw(m).polygon([(x + l, y + t) for x, y in hand], fill=255); s.paste(base, (0, 0), m)
    s.putalpha(seen); return s

if __name__ == '__main__':
    mode, out = sys.argv[1:3]; os.makedirs(out, exist_ok=True)
    if mode == 'rough': [rough(T[n]).save(os.path.join(out, n + '.png')) for n in T]
    if mode == 'ink':
        for n in sys.argv[5:] or T: k = T.get(n, MIX); inked(rough(k), words(k), int(sys.argv[3]), float(sys.argv[4])).save(os.path.join(out, f'{n} {sys.argv[3]} {sys.argv[4]}.png')); print(n, flush=True)
