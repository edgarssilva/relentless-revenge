"""Compare the lighter cloaks at game size on the seven floors, in the exact H1 colors.

    uv run -q --with pillow --with numpy python cloaks_02.py key_dir "../../Archive/Media/Cloak 02"
Reads the color keys KT1.png and so on from key_dir. The heavy cloak from Player 06 comes first for comparison.
"""
import sys, os
from PIL import Image, ImageDraw
from sheet_03 import font
from floors_05 import SPOTS, DOCS
from recolor_06 import read, tiny, edged, place, look, BLACK, ICE

NAMES = {'T1': 'Three thin strips', 'T2': 'Two long tails', 'T3': 'Short cape', 'T4': 'One side only', 'T5': 'Coat tails only'}

def small(path, colors):
    fig = read(path); return edged(tiny(fig, colors, round(56 * fig[0].shape[0] / 1100)))   # same scale for all, however high the cloth flies

def main(keys, out):
    H1 = look(BLACK, ICE); figs = {'Before': small(os.path.join(DOCS, 'Archive/Media/Player 06/Color key.png'), H1)}
    figs.update({c: small(os.path.join(keys, f'K{c}.png'), H1) for c in NAMES if os.path.exists(os.path.join(keys, f'K{c}.png'))})
    Z, W, H = 3, 88, 68; cw, ch = W * Z + 6, H * Z + 6; page = Image.new('RGB', (118 + len(figs) * cw, 40 + 7 * ch), (28, 28, 32)); dr = ImageDraw.Draw(page)
    for i, c in enumerate(figs): dr.text((122 + i * cw, 9), f'{c}  {NAMES.get(c, "the heavy one")}', font=font(16), fill=(235, 235, 235))
    for r, (name, spot) in enumerate(SPOTS.items()):
        view = Image.open(os.path.join(DOCS, 'Game/Media/Places', name + ' view.png')).convert('RGB')
        for k, word in enumerate(name.split()): dr.text((8, 40 + r * ch + 70 + k * 24), word, font=font(17), fill=(200, 200, 208))
        for i, c in enumerate(figs): page.paste(place(view, spot, figs[c], W, H)[0].resize((W * Z, H * Z), Image.NEAREST), (118 + i * cw, 40 + r * ch))
    page.save(os.path.join(out, 'Cloaks on floors.png')); print(page.size)

if __name__ == '__main__': main(sys.argv[1], sys.argv[2])
