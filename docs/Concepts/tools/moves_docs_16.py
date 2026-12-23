"""Moves 01: the pictures and the video for the page, from frames filmed in the test copy (2560 x 1440, one file per frame).

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow python moves_docs_16.py frames_dir hero.png "../../Media/Moves 01"
"""
import os, subprocess, sys
from PIL import Image, ImageDraw
from color_12 import label
from moves_sheet_16 import CELL, COLUMNS, ORDER

W, H = 600, 500
DASH = [(420, 'Strikes a pose'), (430, 'Gone'), (436, 'Too fast'), (446, 'Off balance'), (464, 'Catches himself'), (500, 'Out of breath')]
COMBO = [(530, 'Right arm'), (566, 'Left arm'), (592, 'Both arms'), (616, 'Flips to the front'), (632, 'Comes down'), (650, 'Slams')]

def frame(d, n): return Image.open(os.path.join(d, f'{n:04}.png')).convert('RGB')
def strip(d, shots, out):
    s = Image.new('RGB', (3 * (W + 8) - 8, 2 * (H + 44 + 8) - 8), (20, 20, 22)); dr = ImageDraw.Draw(s)
    for i, (n, text) in enumerate(shots): x, y = i % 3 * (W + 8), i // 3 * (H + 52); label(dr, x, y + 9, str(i + 1), text); s.paste(frame(d, n).crop((1280 - W // 2, 680 - H // 2, 1280 + W // 2, 680 + H // 2)), (x, y + 44))
    s.save(out); print(out, s.size)

def drawings(hero, out):
    """Every drawing he is made of, in the order the sheet holds them. Rows of eight: front, front, back, back."""
    a = Image.open(hero); r, _, _, m = a.split(); s = Image.new('RGB', a.size, (222, 222, 224)); s.paste(Image.merge('RGB', (r, r, r)), (0, 0), m); rows = [s.crop((0, y * CELL + 56, a.width, y * CELL + 476)) for y in range(4)]
    t = Image.new('RGB', (a.width, 4 * 428 - 8), (20, 20, 22))
    for i, v in enumerate(rows): t.paste(v, (0, i * 428))
    t.resize((t.width // 2, t.height // 2), Image.LANCZOS).save(out); print(out)

if __name__ == '__main__':
    d, hero, out = sys.argv[1:4]; os.makedirs(out, exist_ok=True); strip(d, DASH, os.path.join(out, 'Dash.png')); strip(d, COMBO, os.path.join(out, 'Combo.png')); drawings(hero, os.path.join(out, 'Drawings.png'))
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-framerate', '30', '-pattern_type', 'glob', '-i', os.path.join(d, '*.png'), '-vf', 'crop=1280:720:640:320', '-c:v', 'libx264', '-crf', '19', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', os.path.join(out, 'Moves.mp4')], check=True); print('video')
