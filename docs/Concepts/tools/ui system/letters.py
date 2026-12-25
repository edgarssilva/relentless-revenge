"""The first letters, replaced by "letters 02". Turns the fonts of the menus into the pixel letters in assets/letters, one text file per size.
Those files are the real thing: fix a letter there by hand, this only makes the first version.
The 3 in title.txt was redrawn that way, because the old one reads as a z.
Run: PYTHONDONTWRITEBYTECODE=1 ~/.cache/rr-base-model/venv/bin/python letters.py"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
REPO = Path(__file__).resolve().parents[4]; FONTS = Path.home() / '.cache/rr-ui-system/fonts'; OUT = Path.home() / '.cache/rr-ui-system/letters'   # copy over by hand, so nothing redrawn is lost
FIX = {'t': ('.#..', '.#..', '###.', '.#..', '.#..', '.#..', '..#.'), 'k': ('#..', '#..', '#.#', '#.#', '##.', '#.#', '#.#')}
def bake(name, file, size, fix={}):
    font = ImageFont.truetype(str(file), size); rows = size * 2; art = {}
    for c in map(chr, range(32, 127)):
        wide = round(font.getlength(c)); im = Image.new('L', (wide + 12, rows)); d = ImageDraw.Draw(im); d.fontmode = '1'; d.text((4, 0), c, font=font, fill=255); p = im.load()
        if c in fix: p = None; art[c] = (wide, {(i, 4 + j) for j, r in enumerate(fix[c]) for i, v in enumerate(r) if v == '#'}); continue
        art[c] = (wide, {(i - 4, j) for j in range(rows) for i in range(wide + 12) if p[i, j]})
    top = min(j for ch in 'ABCDEFGHIKLMNOPRSTUVWXYZ' for _, j in art[ch][1])   # zero is the top of a capital
    out = []
    for c, (wide, dots) in art.items():
        head = 'space' if c == ' ' else c
        if not dots: out.append(f'{head} {wide} 0 0'); continue
        x0, y0 = min(i for i, _ in dots), min(j for _, j in dots); x1, y1 = max(i for i, _ in dots), max(j for _, j in dots)
        out.append(f'{head} {wide} {x0} {y0 - top}\n' + '\n'.join(''.join('#' if (i, j) in dots else '.' for i in range(x0, x1 + 1)) for j in range(y0, y1 + 1)))
    OUT.mkdir(parents=True, exist_ok=True); (OUT / name).write_text('\n\n'.join(out) + '\n'); print(name, 'capital', max(j for _, j in art['H'][1]) - top + 1, 'high')
bake('body.txt', REPO / 'assets/BitPotionExt.ttf', 16, FIX)
bake('title.txt', FONTS / 'Jacquard12-Regular.ttf', 21)
bake('headline.txt', FONTS / 'Jacquard24-Regular.ttf', 43)
