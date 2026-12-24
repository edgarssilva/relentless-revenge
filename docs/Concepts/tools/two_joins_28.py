"""How the Rage bar and the screen border join. Run: two_joins_28.py <folder with k0 to k3 film frames> <out folder>"""
import sys, subprocess
from PIL import Image, ImageDraw, ImageFont
src, out = sys.argv[1:3]
path = subprocess.run(['fc-match', '-f', '%{file}', 'Noto Sans:bold'], capture_output=True, text=True).stdout
big, small = ImageFont.truetype(path, 21), ImageFont.truetype(path, 16)
NAMES = [('Now', 'Two separate things. Hurt mist hides the red side'), ('Join 1 · Open top', 'The border leaves the top to the bar'),
         ('Join 2 · Smoking bar', 'Mist hangs from the bar, in the color of each side'), ('Join 3 · Melted', 'Same mist, and the bar itself frays into it')]
W, H, CUT = 640, 360, 92
sheet = Image.new('RGB', (2 * 1280 + 12, 4 * (CUT * 2 + 44)), (20, 20, 22)); draw = ImageDraw.Draw(sheet)
for j, (name, why) in enumerate(NAMES):
    y = j * (CUT * 2 + 44)
    draw.text((10, y + 8), name, font=big, fill=(156, 200, 255)); draw.text((290, y + 12), why, font=small, fill=(225, 225, 225))
    for c, t in enumerate((50, 160)):
        im = Image.open(f'{src}/k{j}/{t:04d}.png').convert('RGB').resize((W, H), 0)
        sheet.paste(im.crop((0, 0, W, CUT)).resize((1280, CUT * 2), 0), (c * 1292, y + 40))
sheet.save(f'{out}/Bar and border.png')
