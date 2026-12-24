"""Weapon 07: the mixes of Blue 7 and Blue 11 in darker blues, next to Red 6 in Dark 1, alone, in his hands and at real size.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python weapons_mix_sheet_31.py "../../Media/Weapon 07" captures_dir [alone] [blues] [floor] [big "Blue 16,Blue 17"]
Reads Drawn/Blue 16.png and on (weapons_mix_31.py) inside the folder, and Standing.png of Weapon 03.
"""
import os, sys
import numpy as np
from PIL import Image
import weapons_big_24 as big
import weapons_big_sheet_24 as sheet
import weapons_blues_sheet_30 as last
import weapons_demon_sheet_26 as demon
import weapons_twins_sheet_27 as twins
import weapons_up_sheet_25 as up
from weapons_mix_31 import M

BEST, BLUE = 'Blue 17', 'Deep 1'                               # the mix used to compare the blues, and the blue used everywhere else
# name: what it is, then the shadow, the big blue and the light side of the blade. Deep 1 is as much darker than before as Dark 1 is for the red (three quarters of the light)
DEEP = {
 'Before': ('the old light blue', ((92, 164, 222), (168, 232, 246), (226, 248, 252))),
 'Deep 1': ('a bit darker', ((36, 98, 176), (84, 180, 232), (190, 234, 250))),
 'Deep 2': ('darker', ((20, 68, 146), (42, 138, 212), (158, 216, 246))),
 'Deep 3': ('very dark', ((12, 38, 100), (24, 88, 170), (116, 184, 232))),
}
FIT = {}
def deep(im, name):
    """Every blue in the drawing by how light it is. The white bolt, the white base with its gray blue shadows and the black lines stay."""
    a = np.asarray(im.convert('RGB')).astype(float); least = np.interp(np.arange(len(a)), [620, 700, 850, 870], [12, 38, 38, 300])[:, None]; on = np.clip((a[..., 1] - a[..., 0] - least) / 11, 0, 1)[..., None]; lum = a @ [.3, .59, .11]; low, mid, light = (np.array(c, float) for c in DEEP[name][1])
    new = np.stack([np.interp(lum, [0, 40, 118, 168, 222, 252], [0, low[c] * .4, low[c], mid[c], light[c], 255]) for c in range(3)], -1); return Image.fromarray((a * (1 - on) + new * on).clip(0, 255).astype('uint8'))
def cut(d, n, name=None): im = Image.open(os.path.join(d, 'Drawn', n + '.png')); return demon.cut(im, (1,), None, deep(im, name or BLUE), tint=75)[0]
def blue(d, n, name=None): return last.on_grip(cut(d, n, name), *FIT.get(n, (1.08, .82)))

if __name__ == '__main__':
    d, shots = sys.argv[1:3]; jobs = sys.argv[3:] or ['alone', 'blues', 'floor']; up.poses(os.path.join(d, '../Weapon 03')); big.GRIP = .82; out = lambda n: os.path.join(d, n + '.png'); L = up.SIZE * twins.MORE; names = [n for n in M if os.path.exists(out('Drawn/' + n))]; red = last.red(d); lit = lambda work: last.lit(last.RED, work)
    him = lambda n, name=None: big.posed('Standing', (red, blue(d, n, name)), L); page = lambda n, name, size: last.alone(cut(d, n, name), size)
    if 'alone' in jobs: sheet.grid([(n, M[n][0].lower(), page(n, BLUE, (480, 912))) for n in names], len(names), out('The mixes'))
    if 'blues' in jobs: sheet.grid([(n, DEEP[n][0], page(BEST, n, (400, 760))) for n in DEEP], 4, out('Darker blue')); sheet.grid([(n, DEEP[n][0], lit(lambda: demon.place(him(BEST, n), 'Standing', shots, fl, 420, 330))) for fl in (0, 6) for n in DEEP], 4, out('Darker blue at real size'))
    if 'floor' in jobs: sheet.grid([(n, M[n][0].lower(), lit(lambda: demon.place(him(n), 'Standing', shots, fl, 420, 330))) for fl in (0, 6) for n in names], len(names), out('With the red, at real size'))
    if 'big' in jobs:
        for n in jobs[jobs.index('big') + 1].split(','):
            two = (red, blue(d, n)); im = {k: big.posed(k, two, L) for k in big.POSES}; sheet.grid([(k, '', lit(lambda: demon.page(im[k]))) for k in im], 2, out('In his hands, ' + n)); sheet.grid([(k, '', lit(lambda: demon.place(im[k], k, shots, fl, 560, 400, 70))) for k, fl in zip(im, (0, 0, 6, 6))], 2, out('Real size, ' + n))
