"""Moves 02: packs the drawings into the sheet for the test copy, eighteen per side now.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python moves_sheet_17.py "../../Media/Moves 02/Drawings" moves_17.json hero.png [check.png]

The marks in moves_17.json mean the same as in moves_16.json, plus erase: outlines of stray ink to paint over, and ink: a line to draw back in. check.png shows every drawing cut out, with the ground point in red and the loose cloth in blue.
"""
import json, os, sys
from PIL import Image, ImageDraw
from moves_sheet_16 import CELL, COLUMNS, FOOT, cell

ROWS = 5
ORDER = ['idle', 'run1', 'run2', 'run3', 'run4', 'dash', 'wind1', 'hit1', 'hit2', 'wind3', 'hit3', 'flip', 'land', 'kneel', 'ready', 'spent', 'wind2', 'through']

def clean(im, d):
    dr = ImageDraw.Draw(im); page = im.getpixel((12, 12)); [dr.polygon([tuple(p) for p in c], fill=page) for c in d.get('erase', ())]
    if d.get('ink'): dr.line([tuple(p) for p in d['ink']], fill=(8, 8, 8), width=6, joint='curve')
    return im

def check(s, names, out):
    r, g, _, m = s.split(); v = Image.new('RGB', s.size, (150, 160, 170)); v.paste(Image.merge('RGB', (r, r, r)), (0, 0), m); v.paste((40, 90, 255), (0, 0), g.point(lambda x: x // 2)); dr = ImageDraw.Draw(v)
    for i, n in enumerate(names): x, y = i % COLUMNS * CELL, i // COLUMNS * CELL; dr.rectangle((x, y, x + CELL - 1, y + CELL - 1), outline=(0, 0, 0)); dr.line((x, y + FOOT[1], x + CELL, y + FOOT[1]), fill=(255, 60, 60)); dr.ellipse((x + FOOT[0] - 6, y + FOOT[1] - 6, x + FOOT[0] + 6, y + FOOT[1] + 6), fill=(255, 0, 0)); dr.text((x + 8, y + 6), n, fill=(140, 0, 0), font_size=30)
    v.resize((v.width // 2, v.height // 2), Image.LANCZOS).save(out)

if __name__ == '__main__':
    d, notes, out = sys.argv[1:4]; notes = json.load(open(notes)); s = Image.new('RGBA', (CELL * COLUMNS, CELL * ROWS)); names = [f'{side} {p}' for side in ('front', 'back') for p in ORDER]
    for i, name in enumerate(names):
        n = notes.get(name)
        while n and 'use' in n: name = n['use']; n = {**notes[name], **{k: v for k, v in n.items() if k != 'use'}}
        if not n: print('missing', name); continue
        s.paste(cell(clean(Image.open(os.path.join(d, n.get('file', name) + '.png')).convert('RGB'), n), n), (i % COLUMNS * CELL, i // COLUMNS * CELL))
    s.save(out); print(out, s.size)
    if len(sys.argv) > 4: check(s, names, sys.argv[4])
