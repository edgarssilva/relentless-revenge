"""Moves 03: the pictures and the video for the page, from frames filmed in the test copy (2560 x 1440, one file per frame).

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python moves_docs_18.py old_frames_dir frames_dir hero.png "../../Media/Moves 03"
"""
import os, subprocess, sys
from PIL import Image, ImageDraw
from color_12 import label
from moves_docs_17 import crop, drawings, strip

PAIRS = [('Standing', 100, 100), ('Running', 292, 292), ('Running away', 780, 780), ('End of the dash', 460, 460), ('Same, from behind', 1024, 1024)]
RUN = [(286, 'Running'), (292, 'The cape flies'), (304, 'and flaps'), (774, 'Away from us'), (780, 'The cape flies'), (786, 'and flaps')]

def compare(old, new, out):
    w, h = 380, 360; s = Image.new('RGB', (len(PAIRS) * (w + 8) - 8, 2 * (h + 52) - 8), (20, 20, 22)); dr = ImageDraw.Draw(s)
    for i, (text, a, b) in enumerate(PAIRS):
        for r, (d, n, when) in enumerate(((old, a, 'Before'), (new, b, 'Now'))): label(dr, i * (w + 8), r * (h + 52) + 9, when, text); s.paste(crop(d, n, w, h), (i * (w + 8), r * (h + 52) + 44))
    s.save(out); print(out, s.size)

if __name__ == '__main__':
    old, d, hero, out = sys.argv[1:5]; os.makedirs(out, exist_ok=True); compare(old, d, os.path.join(out, 'Before and now.png')); strip(d, RUN, os.path.join(out, 'Running.png')); drawings(hero, os.path.join(out, 'Drawings.png'))
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-framerate', '30', '-pattern_type', 'glob', '-i', os.path.join(d, '*.png'), '-vf', 'crop=1280:720:640:320', '-c:v', 'libx264', '-crf', '19', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', os.path.join(out, 'Moves.mp4')], check=True); print('video')
