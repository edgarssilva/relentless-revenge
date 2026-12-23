"""Looks 01: the sheet with every look big, small on two floors, and in plain light and dark.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python looks_sheets_14.py "../../Media/Looks 01" captures_dir
"""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
import color_12
from scipy import ndimage
from color_12 import label, pixels, rgb, rim, stand
from looks_14 import NAMES
from parts_sheets_13 import cut
from resolution_08 import floor
from sheet_03 import font

P = 1.28   # these shapes were measured on a 700 x 900 preview
PANTS = [(262, 428), (440, 428), (474, 500), (556, 655), (528, 734), (440, 726), (336, 692), (240, 690), (196, 650), (232, 540)]; ARMS = [[(440, 385), (540, 380), (540, 560), (506, 612), (444, 600), (432, 566), (468, 530), (462, 470)], [(222, 365), (296, 365), (280, 430), (264, 462), (240, 512), (225, 554), (190, 545), (205, 440)]]; LEGS = [[(270, 684), (345, 690), (345, 760), (200, 790), (180, 780)], [(436, 726), (520, 726), (506, 784), (440, 786)]]; BLADES = [[(222, 540), (244, 590), (120, 720), (60, 780), (40, 700)], [(476, 588), (500, 636), (330, 830), (280, 850), (276, 760), (420, 610)]]
TROUSERS = {'Trousers 1': ('Pale', 'A2ACB0'), 'Trousers 2': ('Gray', '626E80'), 'Trousers 3': ('Dark blue', '293F7E'), 'Trousers 4': ('Dark gray', '383E50'), 'Trousers 5': ('Black', '272B3B')}
SKIN, HOOD, CLOAK, BLADE, SHIRT = 'B7765E', '7D8B98', '4A5365', 'D1DFFF', '21182E'
def area(ps, size):
    m = Image.new('L', size, 0); d = ImageDraw.Draw(m); [d.polygon([(x * P, y * P) for x, y in p], fill=255) for p in ps]; return np.asarray(m) > 0
def dress(im, pants):
    """Flat colors under the ink of a finished look."""
    im, on = cut(im); a = np.asarray(im).astype(float); l = a.mean(-1); yy = np.arange(im.height)[:, None] / P; light = on & (l > 165); mid = on & (l > 52) & (l <= 165) & (np.ptp(a, axis=-1) < 40); out = a.copy()
    arms, blades, legs, pant = (area(x, im.size) for x in (ARMS, BLADES, LEGS, [PANTS])); eye = on & (yy < 330) & (a[..., 2] - a[..., 0] > 22) & (l > 90); face = light & (yy < 330) & ~eye
    own = np.where(arms, 2, np.where(legs, 3, 4)); own[~light | (yy < 330)] = 0; ids, n = ndimage.label(light & (yy >= 330))   # an area closed in by ink lines that is mostly blade is all blade
    for i, box in enumerate(ndimage.find_objects(ids), 1):
        here = ids[box] == i
        if blades[box][here].mean() > .6: own[box][here] = 1
    blade, arm, leg, pan = ((own == k) & light for k in (1, 2, 3, 4)); hood = mid & (yy < 350); cloak = mid & (yy >= 350); black = on & (l < 30)
    for m, c in ((black, SHIRT), (hood, HOOD), (cloak, CLOAK), (pan, pants), (leg, SKIN), (arm, SKIN), (face, SKIN), (blade, BLADE), (eye, '9CB6F4')):
        if m.sum() < 12: continue
        s = np.asarray(Image.fromarray((m * 255).astype('uint8')).filter(ImageFilter.GaussianBlur(.8)))[..., None] / 255; k = np.ones_like(l) if m is black else np.clip(l / np.median(l[m]), .55, 1.12); out = out * (1 - s) + np.clip(rgb(c) * k[..., None], 0, 255) * s
    pal = [rgb('140019'), rgb(SHIRT)] + [rgb(c) * k for c in (pants, SKIN, HOOD, CLOAK, BLADE) for k in (1, .72)]; return Image.fromarray(np.clip(out, 0, 255).astype('uint8')), on, np.array(pal)
def trousers(d, view, looks=('Look 5', 'Look 4')):
    size, tall, gap, bar, Z = 440, 566, 8, 44, 4; w, h = size // Z, 138; s = Image.new('RGB', (len(TROUSERS) * (size + gap) - gap, bar + len(looks) * (tall + gap) + h * Z), (20, 20, 22)); dr = ImageDraw.Draw(s)
    for i, (n, (name, c)) in enumerate(TROUSERS.items()):
        x = i * (size + gap); label(dr, x, 9, n, name, 20)
        for r, look in enumerate(looks):
            im, on, pal = dress(Image.open(os.path.join(d, look + '.png')).convert('RGB'), c); s.paste(im.resize((size, tall), Image.LANCZOS), (x, bar + r * (tall + gap)))
            if r == 0: old = color_12.shades; color_12.shades = lambda code=None: pal; s.paste(stand(view, rim(pixels(im, on=on)), w, h, Z), (x, bar + len(looks) * (tall + gap))); color_12.shades = old
    s.save(os.path.join(d, 'Trousers.png')); print(s.size)

if __name__ == '__main__':
    d, shots = sys.argv[1:3]; floors = [(0, 'Fallen Keep'), (6, 'Rotten Garden'), (5, 'Frozen Crypt')]; size, tall, gap, bar, Z = 440, 566, 8, 44, 4; w, h = size // Z, 138; W = len(NAMES) * (size + gap) - gap; s = Image.new('RGB', (W, bar + tall + len(floors) * (h * Z + gap)), (20, 20, 22)); dr = ImageDraw.Draw(s); views = [floor(shots, i, 2) for i, _ in floors]
    for i, n in enumerate(NAMES):
        x = i * (size + gap); label(dr, x, 9, n, NAMES[n][0], 20); im, on = cut(Image.open(os.path.join(d, n + '.png')).convert('RGB')); s.paste(im.resize((size, tall), Image.LANCZOS), (x, bar)); fig = rim(pixels(im, on=on))
        for r, v in enumerate(views): s.paste(stand(v, fig, w, h, Z), (x, bar + tall + gap + r * (h * Z + gap)))
    for r, (_, n) in enumerate(floors): dr.text((8, bar + tall + gap + r * (h * Z + gap) + h * Z - 34), n, font=font(20), fill=(255, 255, 255), stroke_width=3, stroke_fill=(0, 0, 0))
    s.save(os.path.join(d, 'Looks.png')); print(s.size)
    trousers(d, views[0])
