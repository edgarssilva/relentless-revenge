"""Moves 01: cuts the key drawings out and packs them into one sheet for the test copy of the game.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python moves_sheet_16.py drawings_dir moves_16.json hero.png

Red is the ink tone, green how much a spot is loose cloth, alpha the cut-out. moves_16.json holds, per drawing, in its own pixels:
foot [x, y] on the ground under his hips, size: correction so his head stays the same in every drawing, cloak: outlines of the cloth that may sway,
root: where that cloth hangs from, holes: points where the page shows through, flip: true if he was drawn facing right.
"""
import json, os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from builds_sheet_15 import cut
from moves_16 import POSE

CELL, FOOT, COLUMNS, ROWS = 512, (182, 440), 8, 4
SIZE = 0.365   # sheet pixels per drawing pixel, so he is about 195 pixels tall on a 2560 x 1440 screen when crouched
ORDER = ['idle', 'run1', 'run2', 'run3', 'run4', 'dash', 'wind1', 'hit1', 'hit2', 'wind3', 'hit3', 'flip', 'land', 'kneel', 'ready', 'skid']

def cell(im, d):
    a = np.asarray(im.convert('L')).astype(float); m = cut(im, d.get('holes', ())).filter(ImageFilter.MinFilter(5))   # no page left around the ink
    tone = np.clip((a - 14) / (232 - 14), 0, 1) * 255
    w = Image.new('L', im.size, 0)
    if d.get('cloak'):
        [ImageDraw.Draw(w).polygon([tuple(p) for p in c], fill=255) for c in d['cloak']]; y, x = np.mgrid[:im.height, :im.width]; far = np.hypot(x - d['root'][0], y - d['root'][1]); on = np.asarray(w) > 0
        w = Image.fromarray((on * np.clip(far / far[on].max(), 0, 1) ** 1.4 * 255).astype('uint8')).filter(ImageFilter.GaussianBlur(14))
    k = SIZE * d.get('size', 1); fx, fy = d['foot']; out = []
    for v in (Image.fromarray(tone.astype('uint8')), w, m):
        v = v.convert('L'); box = (fx - FOOT[0] / k, fy - FOOT[1] / k, fx + (CELL - FOOT[0]) / k, fy + (CELL - FOOT[1]) / k)
        if d.get('flip'): v = v.transpose(Image.FLIP_LEFT_RIGHT); W = im.width; box = (W - fx - FOOT[0] / k, box[1], W - fx + (CELL - FOOT[0]) / k, box[3])
        out.append(v.transform((CELL * 3, CELL * 3), Image.EXTENT, box, Image.BICUBIC).resize((CELL, CELL), Image.LANCZOS))
    t, w, m = out; clip = np.asarray(m)[[0, -1]].max(), np.asarray(m)[:, [0, -1]].max()
    if max(clip) > 40: print('   touches the edge of its cell', clip)
    return Image.merge('RGBA', (t, w, Image.new('L', t.size, 0), m))

if __name__ == '__main__':
    d, notes, out = sys.argv[1:4]; notes = json.load(open(notes)); s = Image.new('RGBA', (CELL * COLUMNS, CELL * ROWS))
    for i, name in enumerate([f'{side} {p}' for side in ('front', 'back') for p in ORDER]):
        n = notes.get(name)
        while n and 'use' in n: name = n['use']; n = {**notes[name], **{k: v for k, v in n.items() if k != 'use'}}
        if not n: print('missing', name); continue
        s.paste(cell(Image.open(os.path.join(d, n.get('file', name) + '.png')).convert('RGB'), n), (i % COLUMNS * CELL, i // COLUMNS * CELL))
    s.save(out); print(out, s.size)
