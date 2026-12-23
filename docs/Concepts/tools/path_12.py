"""The path to the current player as one strip. Add a step to STEPS when a round changes him.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow python path_12.py "../../Media"
"""
import os, sys
from PIL import Image, ImageDraw, ImageOps
from sheet_03 import font

STEPS = [('Player 03/P39.png', 'P39', 'The deep hood'), ('Player 03/P30.png', 'P30', 'Hair pokes out'), ('Player 04/P47.png', 'P47', 'Ink look, banner cloak'), ('Player 07/R9.png', 'R9', 'Thicker body'),
         ('Hair 02/U1.png', 'U1', 'Spikes point up'), ('Hood 01/F1.png', 'F1', 'Ripped, loose hood'), ('Hood 01/W1.png', 'W1', 'Hood off in Revenge'), ('Revenge 03/N4.png', 'N4', 'Now')]
DARK, TEXT, ICE = (20, 20, 22), (232, 236, 242), (166, 214, 250)

if __name__ == '__main__':
    m = sys.argv[1]; w, h, gap, bar, cols = 448, 576, 10, 84, 4; rows = -(-len(STEPS) // cols); s = Image.new('RGB', (cols * (w + gap) - gap, rows * (h + bar + gap) - gap), DARK); d = ImageDraw.Draw(s)
    for i, (p, code, words) in enumerate(STEPS):
        x, y = i % cols * (w + gap), i // cols * (h + bar + gap); im = Image.open(os.path.join(m, p)).convert('RGB'); s.paste(ImageOps.pad(im, (w, h), Image.LANCZOS, color=im.getpixel((6, 6))), (x, y + bar))
        d.text((x + 10, y + 12), f'{i + 1}', font=font(40), fill=ICE); d.text((x + 58, y + 10), words, font=font(24), fill=TEXT); d.text((x + 58, y + 44), code, font=font(18), fill=(150, 156, 166))
    s.save(os.path.join(m, 'Path/The path.png'))
