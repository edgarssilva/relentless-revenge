"""Sheets for Revenge 03: the options, the ribbons growing boss by boss, and every option on a real floor at his size in the game.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy python sheets_11.py "../../Media/Revenge 03" captures_dir
"""
import os, sys
from PIL import Image, ImageDraw
import sheets_10
from sheets_10 import DARK, ICE, SPOT, TEXT, floor, font, on_floor, row

sheets_10.NAMES.update(N1='W1, no crown', N2='Eye trail', N3='Ribbons and trail', N4='Ribbons, burning eyes', N5='Lightning, burning eyes', S1='After boss 1', S2='After boss 3', S3='After boss 7')

if __name__ == '__main__':
    d, shots = sys.argv[1:3]; row(d, 'Options.png', ['N1', 'N2', 'N3', 'N4', 'N5'], 700); row(d, 'Best.png', ['N1', 'N4'], 1100); row(d, 'Growing.png', ['S1', 'S2', 'S3'], 900)
    codes = ['N1', 'N2', 'N3', 'N4', 'N5', 'S3']; W, H, gap = 440, 400, 6; f = font(22); s = Image.new('RGB', (len(codes) * (W + gap) - gap, 3 * (H + gap) + 44), DARK); dr = ImageDraw.Draw(s)
    for r, (i, light, name) in enumerate(((0, 1, 'Fallen Keep'), (5, 1, 'Frozen Crypt'), (0, .36, 'Fallen Keep, the room goes dark'))):
        view = floor(shots, i, 2).resize((2560, 1440), Image.NEAREST).point(lambda v: int(v * light))
        for n, c in enumerate(codes):
            X, Y = round(SPOT[0] * 4 / 3), round(SPOT[1] * 4 / 3) - 100; s.paste(on_floor(view, Image.open(os.path.join(d, c + '.png'))).crop((X - W // 2, Y - H // 2, X + W // 2, Y + H // 2)), (n * (W + gap), 44 + r * (H + gap)))
            if r == 0: dr.text((n * (W + gap) + 8, 9), c, font=f, fill=ICE); dr.text((n * (W + gap) + 52, 9), sheets_10.NAMES[c], font=f, fill=TEXT)
        dr.text((10, 44 + r * (H + gap) + H - 34), name, font=f, fill=(255, 255, 255), stroke_width=3, stroke_fill=(0, 0, 0))
    s.save(os.path.join(d, 'Game size.png'))
