"""Put finished sketches from any round on one labelled sheet.

    uv run -q --with pillow python sheet_03.py sketch_dir out.png columns P25_1 P29_1 ...
Each name is <code>_<seed>, the file name without .png.
"""
import sys, os
from PIL import Image, ImageDraw, ImageFont
import sketch_round_03, sketch_round_04, sketch_revenge_01, sketch_cloak_01, sketch_final_01, sketch_round_07
P = {**sketch_round_03.P, **sketch_round_04.P, **sketch_revenge_01.P, **sketch_cloak_01.P, **{k: v[:2] for k, v in sketch_final_01.P.items()}, **{k: v[:2] for k, v in {**sketch_round_07.P, **sketch_round_07.R}.items()}}

def font(size):
    for f in ('/usr/share/fonts/TTF/DejaVuSans-Bold.ttf', '/usr/share/fonts/noto/NotoSans-Bold.ttf', '/usr/share/fonts/liberation/LiberationSans-Bold.ttf'):
        if os.path.exists(f): return ImageFont.truetype(f, size)
    return ImageFont.load_default(size)

def sheet(src, out, cols, names, w=448, h=576, bar=58, gap=10):
    rows = -(-len(names) // cols)
    page = Image.new('RGB', (cols * (w + gap) + gap, rows * (h + bar + gap) + gap), (28, 28, 32))
    d = ImageDraw.Draw(page); big, small = font(24), font(16)
    for i, n in enumerate(names):
        code = n.split('_')[0]; x = gap + (i % cols) * (w + gap); y = gap + (i // cols) * (h + bar + gap)
        im = Image.open(os.path.join(src, n + '.png')).convert('RGB'); im.thumbnail((w, h), Image.LANCZOS)
        page.paste((214, 214, 214), (x, y, x + w, y + h)); page.paste(im, (x + (w - im.width) // 2, y + (h - im.height) // 2))
        d.text((x + 6, y + h + 4), f'{code}  {P[code][1]}', font=big, fill=(240, 240, 240)); d.text((x + 6, y + h + 34), P[code][0], font=small, fill=(170, 170, 178))
    page.save(out); print(out, page.size)

if __name__ == '__main__':
    sheet(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4:])
