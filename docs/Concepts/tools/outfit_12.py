"""Outfit 01: one body, one change at a time. The hood from F1 on the body of N1, then different cloth on that.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy python outfit_12.py out_dir guide [J2 L2 ...]       rough shapes only
    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy python outfit_12.py out_dir 0.3 [J2 L2 ...]         inked, needs serve.sh
J2 comes first: once it is saved as Media/Outfit 01/J2.png, the L ones are built on it, so the man stays the same.
"""
import os, random, sys, time
import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter
from revenge_10 import W, H, curve, ink
from revenge_11 import PROMPT

HERE = os.path.dirname(os.path.abspath(__file__)); M = os.path.join(HERE, '../../Media'); N1, F1, J2 = (os.path.join(M, p) for p in ('Revenge 03/N1.png', 'Hood 01/F1.png', 'Outfit 01/J2.png'))
CLEAN = PROMPT[:PROMPT.index('lightning bursts out')] + '{}. ' + PROMPT[PROMPT.index('One full-body'):].replace('Glowing pale ice blue lightning is the only color in the drawing.', 'No color except the pale ice blue steel of the blades.').replace('His ripped gray hood has fallen down behind his neck, and he wears a short torn cape on the shoulders.', 'He wears a loose ripped gray hood over his head and a short torn cape on the shoulders.')
PAGE, CLOTH, DARK, PALE, SKIN, INK, Z, OX, OY = (32, 32, 34), (150, 148, 148), (62, 62, 66), (206, 206, 208), (176, 174, 174), (5, 5, 7), .86, 34, 150
at = lambda x, y: (x * Z + OX, y * Z + OY)

class Pen:
    """Rough shapes at double size, so their edges come out soft."""
    def __init__(s, im): s.im = im.resize((W * 2, H * 2), Image.LANCZOS); s.d = ImageDraw.Draw(s.im)
    def shape(s, p, fill, line=5, closed=True): q = [(x * 2, y * 2) for x, y in p]; s.d.polygon(q, fill=fill); line and s.d.line(q + q[:1] if closed else q, fill=INK, width=line * 2, joint='curve')
    def stroke(s, p, w=4, fill=INK): s.d.line([(x * 2, y * 2) for x, y in curve(p, 8)], fill=fill, width=w * 2, joint='curve')
    def strip(s, p, w0, w1, fill, line=4):
        """A strip of cloth with a split end."""
        c = curve(p, 8); n = len(c) - 1; L, R = [], []
        for i, (x, y) in enumerate(c): a, b = c[max(0, i - 1)], c[min(n, i + 1)]; dx, dy = b[0] - a[0], b[1] - a[1]; k = max(1e-6, (dx * dx + dy * dy) ** .5); w = (w0 + (w1 - w0) * i / n) / 2; L.append((x - dy / k * w, y + dx / k * w)); R.append((x + dy / k * w, y - dx / k * w))
        (x, y), (u, v) = c[-1], c[-4]; dx, dy = x - u, y - v; k = max(1, (dx * dx + dy * dy) ** .5); dx, dy = dx / k * w1, dy / k * w1; s.shape(L + [(L[-1][0] + dx * .9, L[-1][1] + dy * .9), (x + dx * .1, y + dy * .1), (R[-1][0] + dx * .5, R[-1][1] + dy * .5)] + R[::-1], fill, line)
    def done(s): return s.im.resize((W, H), Image.LANCZOS)

def hooded():
    """F1's hood, hair and short cape moved onto N1. Both came from the same pose, so they line up."""
    im = Image.open(N1).convert('RGB'); d = ImageDraw.Draw(im)
    d.polygon([(140, 200), (420, 200), (470, 340), (470, 366), (500, 440), (430, 500), (350, 552), (300, 560), (222, 540), (150, 480)], fill=PAGE); d.polygon([(396, 392), (470, 364), (536, 420), (572, 470), (560, 536), (420, 548), (380, 470)], fill=CLOTH); [d.line(curve(l), fill=(20, 20, 22), width=3) for l in ([(410, 390), (470, 366), (560, 332)], [(440, 420), (520, 430), (600, 418)], [(470, 470), (540, 480), (620, 470)])]; d.polygon([(236, 545), (262, 520), (330, 520), (430, 545), (430, 580), (330, 580), (270, 570)], fill=INK)
    f = Image.open(F1).convert('RGB'); a = np.asarray(f).astype(int); area = Image.new('L', f.size, 0); ImageDraw.Draw(area).polygon([(96, 110), (240, 80), (380, 84), (452, 250), (520, 350), (600, 440), (592, 545), (500, 548), (380, 530), (336, 512), (290, 470), (262, 430), (176, 396), (92, 280)], fill=255)
    on = (a.max(-1) < 178) & (a[..., 2] - a[..., 0] < 16) & (np.asarray(area) > 0); on = Image.fromarray((on * 255).astype('uint8')).filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.MinFilter(7))
    lum = a.mean(-1); hair = Image.new('L', f.size, 0); ImageDraw.Draw(hair).polygon([(90, 100), (216, 158), (236, 210), (226, 338), (190, 392), (90, 390)], fill=255); on = Image.fromarray(np.where((np.asarray(hair) > 0) & (lum > 70), 0, np.asarray(on)).astype('uint8')); lift = np.where(lum > 40, np.clip(146 + (lum - 96) * .12, 128, 160), lum * .4); g = Image.fromarray(np.repeat(lift[..., None], 3, 2).astype('uint8')); jaw = [(230, 342), (322, 340), (300, 374), (270, 398), (240, 376)]
    ImageDraw.Draw(g).polygon(jaw, fill=SKIN); ImageDraw.Draw(on).polygon(jaw, fill=255); size = (round(W * Z), round(H * Z)); im.paste(g.resize(size, Image.LANCZOS), (OX, OY), on.resize(size, Image.LANCZOS)); return im

def lum_in(im, poly, low=88):
    """The light cloth inside a rough outline, without the ink lines."""
    a = np.asarray(im).astype(int); m = Image.new('L', im.size, 0); ImageDraw.Draw(m).polygon(poly, fill=255); return Image.fromarray(((a.min(-1) > low) & (np.asarray(m) > 0)).astype('uint8') * 255)
def tone(im, mask, value):
    """Give that cloth another gray and keep its lines and folds."""
    a = np.asarray(im).astype(float); m = np.asarray(mask.filter(ImageFilter.GaussianBlur(.8))).astype(float)[..., None] / 255; mid = np.median(a[np.asarray(mask) > 0].mean(-1)); return Image.fromarray(np.clip(a * (1 - m) + (value + (a - mid) * .5) * m, 0, 255).astype('uint8'))
def keep(im, base, poly):
    """Put a part of the first drawing back in front."""
    m = Image.new('L', im.size, 0); ImageDraw.Draw(m).polygon(poly, fill=255); im.paste(base, (0, 0), m); return im
SEAM = [(400, 372), (416, 392), (442, 428), (470, 472), (498, 508), (536, 546)]      # where the short cape ends and the long cloak starts
HOOD = [(150, 330), (200, 250), (345, 220)] + SEAM + [(560, 600), (480, 625), (330, 610), (262, 520)]; JAW = [(224, 436), (322, 434), (306, 470), (268, 502), (238, 480)]
CLOAK = [(404, 372), (470, 355), (660, 285), (890, 200), (900, 420), (876, 584), (700, 535)] + SEAM[::-1]
STRIPS = [([(404, 360), (730, 322), (900, 262)], 150), ([(430, 412), (744, 367), (900, 362)], 74), ([(462, 456), (752, 416), (900, 448)], 206), ([(492, 500), (726, 466), (900, 530)], 104), ([(540, 560), (700, 560), (900, 620)], 178)]
ARM = [(476, 640), (550, 616), (550, 700), (572, 655), (615, 676), (592, 722), (545, 790), (524, 872), (440, 834), (460, 790), (486, 760), (496, 700)]; HILT = [(536, 790), (532, 750), (572, 658), (614, 676), (594, 720)]

def sash(p):
    p.strip([(338, 636), (300, 706), (312, 780), (268, 856), (284, 936)], 24, 36, PALE); p.strip([(350, 640), (356, 716), (396, 790), (386, 872)], 20, 28, PALE)
    p.shape([(318, 616), (350, 600), (420, 630), (478, 664), (490, 712), (440, 700), (372, 668), (326, 648)], PALE); [p.stroke(l, 3) for l in ([(340, 616), (410, 646), (480, 690)], [(336, 634), (400, 664), (450, 688)])]; p.shape([(318, 612), (346, 604), (360, 632), (340, 656), (316, 640)], PALE)
def wraps(p):
    p.shape([(484, 652), (546, 634), (548, 700), (534, 764), (486, 764), (496, 700)], PALE)
    for y in range(664, 760, 18): p.stroke([(488, y + 10), (518, y + 4), (547, y - 8)], 3)
    p.shape([(172, 668), (190, 632), (228, 652), (208, 694), (180, 692)], PALE); [p.stroke([(178 + k, 676 - k), (212 + k // 2, 688 - k)], 3) for k in (0, 16, 30)]
    p.shape([(612, 888), (630, 936), (644, 988), (606, 1006), (566, 950), (602, 954)], PALE); [p.stroke([(574 + k * .55, 954 + k), (610 + k * .5, 938 + k), (630 + k * .3, 922 + k)], 3) for k in (0, 18, 36, 54)]
    p.shape([(606, 1004), (644, 986), (684, 1068), (656, 1120), (610, 1088), (616, 1040)], INK, 4); p.stroke([(622, 1010), (650, 1050), (664, 1080)], 2, (120, 120, 124))
def skirt(p):
    p.shape([(548, 700), (620, 736), (724, 742), (654, 784), (742, 850), (650, 846), (684, 936), (612, 880), (560, 800)], DARK); p.shape([(326, 624), (400, 650), (486, 694), (480, 786), (442, 752), (428, 846), (384, 772), (346, 880), (318, 780), (252, 852), (266, 744), (292, 676)], DARK)
    [p.stroke(l, 3) for l in ([(350, 650), (330, 720), (320, 776)], [(410, 670), (400, 730), (386, 768)], [(450, 690), (446, 730), (442, 750)])]; p.shape([(320, 616), (350, 602), (484, 668), (488, 700), (330, 640)], INK, 3); p.stroke([(334, 626), (410, 658), (484, 692)], 3, (120, 120, 124))
def sleeve(p):
    p.shape([(470, 618), (542, 612), (556, 676), (584, 760), (628, 852), (590, 846), (592, 890), (548, 830), (522, 776), (484, 752), (486, 690)], PALE); [p.stroke(l, 3) for l in ([(504, 630), (516, 700), (540, 770), (570, 830)], [(530, 626), (546, 710), (580, 790)])]
def strips(im):
    """Every long strip of the cloak comes from another banner."""
    top = [(404, 360), (470, 340), (660, 270), (900, 190)]
    for low, g in STRIPS: im = tone(im, ImageChops.multiply(lum_in(im, CLOAK), lum_in(Image.new('RGB', im.size, (255,) * 3), top + low[::-1])), g); top = low
    p = Pen(im); [p.stroke([(max(l[0][0], 470), l[0][1] + (l[1][1] - l[0][1]) * max(0, 470 - l[0][0]) / (l[1][0] - l[0][0])), l[1]], 4) for l, _ in STRIPS[:-1]]; return p.done()
def lined(im):
    im = tone(im, lum_in(im, CLOAK), 58); p = Pen(im); p.shape([(548, 540), (690, 526), (780, 554), (868, 574), (806, 602), (858, 672), (766, 632), (690, 612), (632, 584)], PALE); p.stroke([(600, 556), (700, 560), (790, 584)], 3); p.stroke([(660, 580), (740, 598), (800, 632)], 3); return p.done()

NAMES = {'J2': ('Hood on, same clothes', 'his loose torn gray hood is up over his head, black hair spikes stick out of the front of the hood, his eyes are hidden in black shadow and only his jaw shows'),
 'J3': ('Hood on, sash and wraps', 'a wide pale cloth sash with long loose ends is tied around his waist, and his forearms and shins are wrapped in pale cloth strips'),
 'L2': ('Pale sash', 'a wide pale cloth sash with two long loose ends is tied around his waist over plain black clothes'), 'L3': ('Pale wraps', 'his forearms and shins are wrapped in pale cloth strips, the rest of his clothes are plain black'),
 'L4': ('Torn half coat', 'a torn dark gray half coat hangs from his waist in long ragged strips over his black trousers'), 'L5': ('One wide sleeve', 'one arm has a very wide loose pale sleeve, the rest of his clothes are plain black'),
 'L6': ('Dark cloak, pale inside', 'his cloak is almost black on the outside and pale on the inside'), 'L7': ('Strips of many banners', 'every long strip of his cloak is a different plain gray, from pale to nearly black'),
 'L8': ('Pale hood, dark cloak', 'his hood and short cape are pale, his long cloak is dark gray')}

def build(code):
    if code == 'J2': return hooded()
    base = Image.open(J2).convert('RGB') if os.path.exists(J2) else hooded()
    if code == 'L6': return lined(base)
    if code == 'L7': return strips(base)
    if code == 'L8': m = lum_in(base, HOOD); ImageDraw.Draw(m).polygon(JAW, fill=0); return tone(tone(base, m, 212), lum_in(base, CLOAK), 80)
    p = Pen(base); [f(p) for f in dict(J3=(wraps, sash), L2=(sash,), L3=(wraps,), L4=(skirt,), L5=(sleeve,))[code]]; im = p.done()
    if code == 'L4': im = keep(im, base, ARM)
    if code == 'L5': im = keep(im, base, HILT)
    if code in ('J3', 'L2'): im = keep(im, base, [(260, 500), (560, 540), (548, 600), (470, 606), (440, 590), (330, 600)])      # the cape hangs over the sash
    return im

if __name__ == '__main__':
    out, how = sys.argv[1:3]; os.makedirs(out, exist_ok=True)
    for c in sys.argv[3:] or NAMES:
        im = build(c)
        if how == 'guide': im.save(os.path.join(out, c + '_guide.png')); continue
        t = time.time(); ink(im, '', float(how), text=CLEAN.format(NAMES[c][1])).save(os.path.join(out, f'{c}_{how}.png')); print(c, round(time.time() - t, 1), 's', flush=True)
