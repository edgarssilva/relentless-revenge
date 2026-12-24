"""Weapon 04: the red and the blue weapons side by side, as pairs in his hands, and at real size.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python weapons_twins_sheet_27.py "../../Media/Weapon 04" captures_dir [alone] [floor] [big "Pair 1,Pair 2"]
Reads Drawn/Red 1.png, Drawn/Blue 1.png and on (weapons_twins_27.py) inside that folder, and Standing.png of Weapon 03.
"""
import os, sys
from PIL import Image
import weapons_big_24 as big
import weapons_big_sheet_24 as sheet
import weapons_demon_sheet_26 as demon
import weapons_up_sheet_25 as up
from weapons_twins_27 import W

PAIRS = {'Pair 1': ('Red 2', 'Blue 2'), 'Pair 2': ('Red 3', 'Blue 3'), 'Pair 3': ('Red 5', 'Blue 4'), 'Pair 4': ('Red 4', 'Blue 5'), 'Pair 5': ('Red 6', 'Blue 6')}
FIT = {'Red 1': (1, .84), 'Red 2': (1, .79), 'Red 3': (1, .825), 'Red 4': (1, .84), 'Red 5': (1, .83), 'Red 6': (1, .83), 'Blue 1': (1, .84), 'Blue 2': (1.08, .81), 'Blue 3': (1.1, .85), 'Blue 4': (1.03, .85), 'Blue 5': (1.05, .85), 'Blue 6': (1.1, .85)}
TURN = {'Red 4': True, 'Blue 5': False, 'Blue 6': False}     # their smoke and bolts say which way is out, not the point
# FIT is name: (length next to Size 2, where the hand holds it from the top)
MORE = 1.35
def fitted(n, d):
    """One weapon on a canvas that puts its grip where the hand is, so every weapon can have its own length."""
    w, = demon.cut(Image.open(os.path.join(d, 'Drawn', n + '.png')), (0 if n[0] == 'R' else 1,), TURN.get(n)); s, g = FIT.get(n, (1, .82)); h = round(w.height * MORE / s); c = Image.new('RGBA', (w.width, h)); c.paste(w, (0, round(big.GRIP * h - g * w.height))); return c
def both(p, d): return [fitted(n, d) for n in PAIRS[p]]
def title(p): a, b = (W[n][0] for n in PAIRS[p]); return f'{a} and {b.lower()}'

if __name__ == '__main__':
    d, shots = sys.argv[1:3]; jobs = sys.argv[3:] or ['alone', 'floor', 'big', ','.join(PAIRS)]; up.poses(os.path.join(d, '../Weapon 03')); big.GRIP = .82; out = lambda n: os.path.join(d, n + '.png'); L = up.SIZE * MORE
    if 'alone' in jobs: sheet.grid([(n, W[n][0], Image.open(out('Drawn/' + n)).convert('RGB').resize((330, 627), Image.LANCZOS)) for n in W], 6, out('Red and blue'))
    if 'floor' in jobs: sheet.grid([(p, title(p), demon.place(big.posed('Standing', both(p, d), L), 'Standing', shots, fl, 480, 350)) for fl in (0, 6) for p in PAIRS], len(PAIRS), out('Pairs at real size'))
    if 'big' in jobs:
        for p in jobs[jobs.index('big') + 1].split(','):
            two = both(p, d); im = {k: big.posed(k, two, L) for k in big.POSES}; sheet.grid([(k, '', demon.page(im[k])) for k in im], 2, out('In his hands, ' + p)); sheet.grid([(k, '', demon.place(im[k], k, shots, fl, 560, 400, 70)) for k, fl in zip(im, (0, 0, 6, 6))], 2, out('Real size, ' + p))
