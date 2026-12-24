"""Weapon 06: Red 6 in darker reds, and the new blue blades next to it, alone, in his hands and at real size.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python weapons_blues_sheet_30.py "../../Media/Weapon 06" captures_dir [reds] [alone] [floor] [big "Blue 8,Blue 9"]
Reads Red 6 from Weapon 04, Drawn/Blue 7.png and on (weapons_blues_30.py) inside the folder, and Standing.png of Weapon 03.
"""
import os, sys
from PIL import Image
import weapons_ash_30 as ash
import weapons_big_24 as big
import weapons_big_sheet_24 as sheet
import weapons_demon_sheet_26 as demon
import weapons_twins_sheet_27 as twins
import weapons_up_sheet_25 as up
from weapons_blues_30 import B

WITH = 'Blue 8'                                                # the blue next to the reds
RED = 'Dark 1'                                                 # the red used next to every blue
FIT = {'Blue 7': (1.08, .81), 'Blue 8': (1.08, .8), 'Blue 9': (1.08, .82), 'Blue 10': (1.08, .8), 'Blue 11': (1.08, .83), 'Blue 12': (1.08, .81), 'Blue 13': (1.05, .8), 'Blue 14': (1.05, .83), 'Blue 15': (1.08, .81)}                                                       # name: (length next to Size 2, where the hand holds it from the top)
CUT = {'Blue 8': dict(loops=False, thin=1, bright=14)}          # thin bolts, and no holes to look for
def on_grip(w, s, g): h = round(w.height * twins.MORE / s); c = Image.new('RGBA', (w.width, h)); c.paste(w, (0, round(big.GRIP * h - g * w.height))); return c
def red(d, name=RED): return on_grip(ash.blade(os.path.join(d, '../Weapon 04'), name), *twins.FIT['Red 6'])
def blue(d, n):
    if n in twins.FIT: return twins.fitted(n, os.path.join(d, '../Weapon 04'))
    w, = demon.cut(Image.open(os.path.join(d, 'Drawn', n + '.png')), (1,), tint=75, **CUT.get(n, {})); return on_grip(w, *FIT.get(n, (1, .84)))
def lit(name, work):
    """The light of the chosen red. It gets weaker as the red gets darker, the blue light stays."""
    keep = demon.shine; k = ash.light(name) / .75; demon.RED = tuple(round(v * (.55 + .45 * k)) for v in demon.RED); out = work(); demon.RED = (255, 40, 40); return out
def alone(w, size=(330, 627), bg=(225, 225, 225)):
    k = min((size[0] - 24) / w.width, (size[1] - 24) / w.height); w = w.resize((round(w.width * k), round(w.height * k)), Image.LANCZOS); c = Image.new('RGBA', size); c.paste(w, ((size[0] - w.width) // 2, (size[1] - w.height) // 2)); return demon.shine(Image.new('RGB', size, bg), c, .5, .6)

if __name__ == '__main__':
    d, shots = sys.argv[1:3]; jobs = sys.argv[3:] or ['reds', 'alone', 'floor']; up.poses(os.path.join(d, '../Weapon 03')); big.GRIP = .82; out = lambda n: os.path.join(d, n + '.png'); L = up.SIZE * twins.MORE; names = [n for n in B if os.path.exists(out('Drawn/' + n))]
    if 'reds' in jobs:
        other = blue(d, WITH if WITH in names else 'Blue 5'); sheet.grid([(n, ash.DARK[n][0], lit(n, lambda: alone(ash.blade(os.path.join(d, '../Weapon 04'), n), (420, 700)))) for n in ash.DARK], 4, out('Darker red'))
        sheet.grid([(n, ash.DARK[n][0], lit(n, lambda: demon.place(big.posed('Standing', (red(d, n), other), L), 'Standing', shots, fl, 420, 330))) for fl in (0, 6) for n in ash.DARK], 4, out('Darker red at real size'))
    if 'alone' in jobs: sheet.grid([(n, B[n][0], Image.open(out('Drawn/' + n)).convert('RGB').resize((400, 760), Image.LANCZOS)) for n in names], (len(names) + 1) // 2 if len(names) > 5 else len(names), out('New blues'))
    if 'floor' in jobs: r = red(d); sheet.grid([(n, B[n][0], lit(RED, lambda: demon.place(big.posed('Standing', (r, blue(d, n)), L), 'Standing', shots, 0, 480, 340))) for n in names], 3, out('With the red, at real size'))
    if 'big' in jobs:
        for n in jobs[jobs.index('big') + 1].split(','):
            two = (red(d), blue(d, n)); im = {k: big.posed(k, two, L) for k in big.POSES}; sheet.grid([(k, '', lit(RED, lambda: demon.page(im[k]))) for k in im], 2, out('In his hands, ' + n)); sheet.grid([(k, '', lit(RED, lambda: demon.place(im[k], k, shots, fl, 560, 400, 70))) for k, fl in zip(im, (0, 0, 6, 6))], 2, out('Real size, ' + n))
