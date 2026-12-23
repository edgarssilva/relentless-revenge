"""Where 17 games put their HUD, for UI 01. Boxes were measured by eye on the reference screenshots, in percent of the screen.

Run ui_references_18.py first, then:
PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy python ui_layouts_18.py
The pictures contain other people's screenshots, so they are written to Media/References/UI and stay out of git. The heat map has none and goes to Media/UI 01.
"""
import json, os
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageOps

HERE = os.path.dirname(os.path.abspath(__file__)); DOCS = os.path.join(HERE, '..', '..')
REF = os.path.join(DOCS, 'Media', 'References', 'UI'); OUT = os.path.join(DOCS, 'Media', 'UI 01'); os.makedirs(OUT, exist_ok=True)
ITEMS = {r['code']: r for g in json.load(open(os.path.join(HERE, 'ui_references.json'))) for r in g['items']}
OURS = os.path.join(DOCS, 'Game/Media/Opening HUD.png')
KIND = {'H': ('Health', (255, 84, 84)), 'E': ('Rage or energy', (255, 160, 48)), 'S': ('Moves and weapons', (90, 170, 255)), 'R': ('Relics', (196, 130, 255)),
        'M': ('Money, level, depth', (255, 226, 90)), 'G': ('Goal, map, time', (96, 220, 130)), 'B': ('Boss', (255, 120, 200))}
BOX = {
 'Ours': [('H', 1.3, 2.5, 25, 6.9), ('E', 1.3, 7.8, 25, 12.2), ('M', 1.3, 13, 25, 17.5), ('S', 1.3, 18.5, 20.3, 24), ('G', 1.3, 24.7, 21.5, 29.8), ('G', 40.8, 9, 59.2, 17)],
 'UI 1': [('H', 45, 19, 52.5, 25), ('E', 27.5, .5, 69, 6), ('M', 32.5, 6, 64, 10.5), ('M', 83, .8, 98.7, 14.5), ('R', 85, 15, 97.8, 29), ('S', 72, 69, 100, 100), ('S', 90, 50, 100, 62.5)],
 'UI 6': [('R', .5, 33, 8.7, 87), ('H', 2, 92, 31.5, 95.7), ('E', 2, 96, 19.5, 99.6), ('M', 94, 95, 99.5, 99), ('B', 29, 2, 72, 7.7)],
 'UI 7': [('H', 2, 84, 23, 88), ('S', 1.5, 88.5, 28.5, 97.5), ('R', 9, 79, 20.5, 83.3), ('G', 30, 0, 70, 11.5), ('G', 81.5, 1, 99, 43.5)],
 'UI 8': [('S', 2, 80.5, 19, 92), ('R', 20.5, 85, 31, 92), ('H', 2, 93.5, 30.7, 98), ('M', 66.5, 87.5, 78.5, 98), ('E', 80, 87, 98.7, 98)],
 'UI 9': [('S', .8, 80, 14.8, 94), ('H', .8, 95, 32, 99), ('S', 37, 85, 64, 99.5), ('M', 90, 81, 99.5, 98.5), ('G', 76, 1.5, 98.7, 6.7)],
 'UI 10': [('S', 2.3, 1.5, 13, 22), ('H', 11.5, 2.3, 20.3, 5.2), ('E', 11.5, 5.5, 20.3, 10.5)],
 'UI 11': [('R', .3, 39.5, 5.7, 51.5), ('R', .3, 70, 5.7, 89.5), ('H', 1.5, 90, 18.7, 99.5), ('S', 31, 86.5, 71, 99.7), ('G', 80, 64, 98, 91), ('G', 78.5, 91.5, 99.5, 99.5)],
 'UI 12': [('H', 9, 4.2, 17.6, 9), ('S', 3, 4.2, 8.6, 10.2)],
 'UI 13': [('H', 5.3, 1.3, 28.3, 7.5), ('M', .8, 1.3, 5, 11.7), ('S', 1, 7.9, 27, 18), ('R', 78.3, 1.6, 99.5, 8.3)],
 'UI 14': [('H', 1.5, 2, 13.5, 9.5), ('R', 1.5, 11, 13.6, 23.5), ('E', 2.3, 41, 8, 82), ('S', .8, 82, 14, 98), ('M', 88.5, 78, 98.3, 95), ('G', 86, 5.5, 98, 31), ('B', 27, 3.8, 73, 10.2)],
 'UI 15': [('H', 3.2, 3, 13, 13), ('M', 3.2, 13.5, 13.7, 17.8), ('S', 3.3, 86.5, 13, 97), ('S', 86.3, 82.3, 98, 97)],
 'UI 16': [('H', 2.7, 2.7, 36, 7.8), ('E', 11, 8, 34.5, 11.8), ('S', 11.5, 13.3, 25, 19), ('M', 82.3, 4.5, 95.3, 15), ('B', 23.3, 87.5, 77, 98.5)],
 'UI 17': [('H', .3, .3, 15, 11), ('E', 15.2, .3, 28, 4), ('S', 90, 0, 100, 5), ('B', .8, 94.8, 98.8, 99)],
 'UI 18': [('H', 3, 2.5, 28, 12.3), ('E', 8, 12.5, 19.8, 17.2), ('S', 2, 81, 21.8, 97), ('R', 23.3, 82.3, 34.7, 90.5), ('B', 35, 3, 65.5, 17.7)],
 'UI 19': [('S', 1.5, 83, 28, 93.6), ('H', 8, 94, 30, 98), ('M', 78, 90, 82.3, 98.5), ('G', 82.5, 81.8, 99.3, 98.7), ('B', 29, 3.5, 71, 19)],
 'UI 20': [('H', 2.3, 2.5, 16.7, 10.3), ('M', 3, 10.6, 7, 14.3), ('S', 84.3, 1, 98, 19), ('G', 2.3, 78.5, 14.2, 97.7)],
 'UI 23': [('H', .3, .3, 18, 4.7), ('S', .3, 5, 3, 13.5), ('E', 14.3, 38, 23.7, 55), ('S', .3, 95, 11.2, 99.7), ('G', 92.2, .3, 99.7, 7.5), ('M', 89.5, 89, 99.7, 99.7), ('B', 18, 86.5, 82, 95)],
}
big, small = ImageFont.load_default(26), ImageFont.load_default(19)

def picture(code):
    r = ITEMS.get(code); p = OURS if code == 'Ours' else os.path.join(REF, f"{code} {r['who']}.jpg")
    return ('Ours today' if code == 'Ours' else f"{code}  {r['who'].split(',')[0]}"), Image.open(p).convert('RGB')

def legend(d, x, y):
    for name, col in KIND.values():
        d.rectangle([x, y + 4, x + 22, y + 26], fill=col); d.text((x + 30, y), name, font=big, fill=(235, 235, 240)); x += 62 + d.textlength(name, font=big)

def layouts(w=620, gap=18, cols=3):
    h = round(w*9/16); codes = list(BOX); rows = -(-len(codes)//cols)
    s = Image.new('RGB', (cols*(w + gap) + gap, 60 + rows*(h + 40 + gap)), (24, 23, 30)); d = ImageDraw.Draw(s); legend(d, gap, 14)
    for i, code in enumerate(codes):
        name, im = picture(code); x, y = gap + i % cols*(w + gap), 60 + i//cols*(h + 40 + gap)
        g = ImageOps.grayscale(im.resize((w, h), Image.LANCZOS)).convert('RGB').point(lambda v: v*.42)
        o = Image.new('RGBA', (w, h)); q = ImageDraw.Draw(o)
        for k, a, b, c, e in BOX[code]: q.rectangle([a*w/100, b*h/100, min(c*w/100, w - 1), min(e*h/100, h - 1)], fill=KIND[k][1] + (110,), outline=KIND[k][1] + (255,), width=2)
        s.paste(Image.alpha_composite(g.convert('RGBA'), o).convert('RGB'), (x, y + 34)); d.text((x, y), name, font=big, fill=(255, 226, 90) if code == 'Ours' else (235, 235, 240))
    s.save(os.path.join(REF, 'Where everyone puts things.jpg'), quality=90)

def heat(w=960, h=540):
    codes = [c for c in BOX if c != 'Ours']; m = np.zeros((h, w))
    for c in codes:
        one = np.zeros((h, w), bool)
        for k, a, b, x, y in BOX[c]:
            if k != 'B': one[round(b*h/100):round(y*h/100), round(a*w/100):round(x*w/100)] = True
        m += one
    share = {c: 100*np.mean(sum(((np.add.outer(np.zeros(180), np.arange(320)*100/320) >= a) & (np.add.outer(np.zeros(180), np.arange(320)*100/320) < x) & (np.add.outer(np.arange(180)*100/180, np.zeros(320)) >= b) & (np.add.outer(np.arange(180)*100/180, np.zeros(320)) < y)) for k, a, b, x, y in BOX[c]) > 0) for c in BOX}
    t = m/m.max(); lo, hi = np.array([30, 29, 40]), np.array([255, 170, 60]); im = Image.fromarray((lo + (hi - lo)*t[..., None]**.7).astype('uint8'))
    s = Image.new('RGB', (w, h + 48), (24, 23, 30)); s.paste(im, (0, 48)); d = ImageDraw.Draw(s); d.text((10, 8), f'HUD in {len(codes)} games, boss bars left out. Brighter means more games use the spot (most: {int(m.max())})', font=small, fill=(235, 235, 240))
    for k, a, b, x, y in BOX['Ours'][:5]: d.rectangle([a*w/100, 48 + b*h/100, x*w/100, 48 + y*h/100], outline=(150, 210, 255), width=2)
    d.text((1.3*w/100, 48 + 31*h/100), 'Ours today', font=small, fill=(150, 210, 255)); s.save(os.path.join(OUT, 'Where the HUD lives.png'))
    print(json.dumps({c: round(v, 1) for c, v in share.items()})); mid = m[h//4:3*h//4, w//4:3*w//4]; print('games touching the middle half', sum(any(k != 'B' and a < 75 and x > 25 and b < 75 and y > 25 for k, a, b, x, y in BOX[c]) for c in codes), mid.max())

def callouts(w=1150, gap=18):
    q = [(1, 49, 17), (2, 24.7, 3.5), (3, 30, 8.5), (4, 80.8, 6), (5, 82.5, 21), (6, 71, 70), (7, 87.6, 56), (8, 61, 44)]
    o = [(1, 27, 5), (2, 27, 10), (3, 27, 15.5), (4, 22.3, 21.3), (5, 23.5, 27.5), (6, 61.5, 13)]
    s = Image.new('RGB', (2*w + 3*gap, round(w*9/16) + 60 + gap), (24, 23, 30)); d = ImageDraw.Draw(s); n = ImageFont.load_default(30)
    for i, (code, marks) in enumerate((('UI 1', q), ('Ours', o))):
        name, im = picture(code); h = round(w*9/16); x = gap + i*(w + gap); s.paste(im.resize((w, h), Image.LANCZOS), (x, 54)); d.text((x, 12), name, font=n, fill=(235, 235, 240))
        for k, a, b in marks:
            cx, cy = x + a*w/100, 54 + b*h/100; d.ellipse([cx - 21, cy - 21, cx + 21, cy + 21], fill=(255, 255, 255), outline=(20, 20, 24), width=4); d.text((cx, cy), str(k), font=n, fill=(20, 20, 24), anchor='mm')
    s.save(os.path.join(REF, 'Quadropus next to ours.jpg'), quality=91)

if __name__ == '__main__': layouts(); heat(); callouts()
