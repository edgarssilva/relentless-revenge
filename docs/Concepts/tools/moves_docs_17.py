"""Moves 02: the pictures and the video for the page, from frames filmed in the test copy (2560 x 1440, one file per frame).

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python moves_docs_17.py old_frames_dir frames_dir hero.png "../../Media/Moves 02"
"""
import os, subprocess, sys
from PIL import Image, ImageDraw
from color_12 import label
from moves_docs_16 import frame
from moves_sheet_16 import CELL

W, H = 560, 470
DASH = [(428, 'Leg back, leaning in'), (432, 'Gone'), (436, 'Already past them'), (444, 'Frozen, cloak settles'), (466, 'Holds it'), (500, 'Out of breath')]
AWAY = [(990, 'Leg back'), (1004, 'Already past them'), (1024, 'Holds it')]
COMBO = [(520, 'Heaves it back'), (532, 'Right arm'), (560, 'Left arm'), (594, 'Both arms'), (622, 'Flips to the front'), (680, 'Drops to one knee')]
PAIRS = [('Breathing', 100, 100), ('Running', 380, 380), ('Dash, start', 428, 428), ('Dash, end', 446, 450), ('First cut', 530, 532)]

def crop(d, n, w=W, h=H): return frame(d, n).crop((1280 - w // 2, 680 - h // 2, 1280 + w // 2, 680 + h // 2))
def strip(d, shots, out):
    s = Image.new('RGB', (3 * (W + 8) - 8, -(-len(shots) // 3) * (H + 52) - 8), (20, 20, 22)); dr = ImageDraw.Draw(s)
    for i, (n, text) in enumerate(shots): x, y = i % 3 * (W + 8), i // 3 * (H + 52); label(dr, x, y + 9, str(i + 1), text); s.paste(crop(d, n), (x, y + 44))
    s.save(out); print(out, s.size)
def compare(old, new, out):
    w, h = 380, 360; s = Image.new('RGB', (len(PAIRS) * (w + 8) - 8, 2 * (h + 52) - 8), (20, 20, 22)); dr = ImageDraw.Draw(s)
    for i, (text, a, b) in enumerate(PAIRS):
        for r, (d, n, when) in enumerate(((old, a, 'Before'), (new, b, 'Now'))): label(dr, i * (w + 8), r * (h + 52) + 9, when, text); s.paste(crop(d, n, w, h), (i * (w + 8), r * (h + 52) + 44))
    s.save(out); print(out, s.size)
def drawings(hero, out):
    """Every drawing he is made of, eighteen from the front, then eighteen from behind."""
    a = Image.open(hero); r, _, _, m = a.split(); s = Image.new('RGB', a.size, (222, 222, 224)); s.paste(Image.merge('RGB', (r, r, r)), (0, 0), m); s = s.resize((a.width // 2, a.height // 2), Image.LANCZOS); c = CELL // 2; cut = 30; t = Image.new('RGB', (9 * c, 4 * (c - cut)), (222, 222, 224))
    for i in range(36): x, y = i % 8 * c, i // 8 * c; t.paste(s.crop((x, y + cut, x + c, y + c)), (i % 9 * c, i // 9 * (c - cut)))
    t.save(out); print(out, t.size)

if __name__ == '__main__':
    old, d, hero, out = sys.argv[1:5]; os.makedirs(out, exist_ok=True); compare(old, d, os.path.join(out, 'Before and now.png')); strip(d, DASH, os.path.join(out, 'Dash.png')); strip(d, AWAY, os.path.join(out, 'Dash away.png')); strip(d, COMBO, os.path.join(out, 'Combo.png')); drawings(hero, os.path.join(out, 'Drawings.png'))
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-framerate', '30', '-pattern_type', 'glob', '-i', os.path.join(d, '*.png'), '-vf', 'crop=1280:720:640:320', '-c:v', 'libx264', '-crf', '19', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', os.path.join(out, 'Moves.mp4')], check=True); print('video')
