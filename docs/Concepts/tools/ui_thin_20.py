"""UI 03: sheets made from frames of the playable copy (~/.cache/rr-ui-test)."""
from pathlib import Path
from PIL import Image, ImageDraw
from ui_kit import *
OUT = DOCS / 'Media/UI 03'; T = Path.home() / '.cache/rr-ui-test'
BIG = ImageFont.truetype(str(DOCS.parent / 'assets/BitPotionExt.ttf'), 48)
NAMES = ['Bone', 'Blood', 'Violet', 'Cold fire', 'Tide']
def shot(f): return Image.open(T / f).convert('RGB').resize((1280, 720), 0)
def art(f): return Image.open(T / f).convert('RGB').resize((640, 360), 0)
def label(d, x, y, s, c=WHITE): d.text((x, y), s, font=BIG, fill=c)
def grid(name, cells, w=960):
    h = w * 9 // 16; s = Image.new('RGB', (w * 2 + 20, (h + 60) * -(-len(cells) // 2)), INK); d = ImageDraw.Draw(s); d.fontmode = '1'
    for k, (t, im) in enumerate(cells):
        x, y = k % 2 * (w + 20), k // 2 * (h + 60); label(d, x + 10, y + 2, t); s.paste(im.resize((w, h), Image.LANCZOS), (x, y + 56))
    s.save(OUT / name)
shot('films/thin_life/0274.png').save(OUT / 'Screen.png')
# one row per color set: the bar, then the same corner in five regions
R = [('Drowned', 8), ('Forge', 13), ('Frost', 28), ('Garden', 33)]
s = Image.new('RGB', (2412, 60 + 270 * 5), INK); d = ImageDraw.Draw(s); d.fontmode = '1'
for i, (n, _) in enumerate(R): label(d, i * 604 + 8, 2, n)
for k, n in enumerate(NAMES):
    y = 60 + k * 270; label(d, 8, y + 2, f'C {k + 1}  {n}', GOLD[4])
    for i, (_, r) in enumerate(R): s.paste(art(f'shots/v{r}/{100 + k * 4:04}.png').crop((340, 0, 640, 100)).resize((600, 200), 0), (i * 604, y + 56))
s.save(OUT / 'Colors.png')
z = Image.new('RGB', (1640, 640), INK); m = art('shots/v13/0100.png'); d = ImageDraw.Draw(z); d.fontmode = '1'
label(d, 8, 2, 'Him, dash, stolen powers'); z.paste(m.crop((0, 300, 170, 360)).resize((1020, 360), 0), (0, 56))
label(d, 1048, 2, 'Floors'); z.paste(art('shots/v28/0100.png').crop((545, 25, 640, 145)).resize((456, 576), 0), (1048, 56))
label(d, 8, 430, 'Rage when a hit lands'); z.paste(art('films/thin_life/0274.png').crop((0, 0, 170, 24)).resize((1020, 144), 0), (0, 486))
z.save(OUT / 'Close up.png')
# what happens on him, step by step, then the whole screen
def near(f): return art(f'films/{f}.png').crop((230, 60, 430, 230)).resize((600, 510), 0)
s = Image.new('RGB', (2460, 1140), INK); d = ImageDraw.Draw(s); d.fontmode = '1'
for k, (t, f) in enumerate([('Hit, the world stops', 'thin_life/0436'), ('His ink turns red', 'thin_life/0442'), ('It dries', 'thin_life/0450'), ('Back to black', 'thin_life/0460'),
                            ('Revenge, longer stop', 'thin_rage/0474'), ('The ring breaks out', 'thin_rage/0480'), ('', 'thin_rage/0482'), ('Gone', 'thin_rage/0498')]):
    x, y = k % 4 * 620, k // 4 * 570; label(d, x + 8, y + 2, t); s.paste(near(f), (x, y + 56))
s.save(OUT / 'On him.png')
grid('Borders.png', [('Hit, drowned', shot('films/thin_life/0358.png')), ('Hit, forge', shot('films/ink_lava/0112.png')), ('Revenge starts', shot('films/thin_rage/0476.png')), ('Revenge stays on', shot('films/thin_rage/0640.png')), ('Hit during Revenge', shot('films/thin_rage/0530.png')), ('Strong border, key 0', shot('films/strong/0358.png'))], 1280)
grid('Mist.png', [(f'{n}  {t}', shot(f'films/{d}/{f}.png')) for t, f in [('hit', '0012'), ('Revenge starts', '0081'), ('Revenge stays on', '0150')] for n, d in [('B 1 Mist', 'mist'), ('B 2 Pixel mist', 'pixel')]], 1280)
grid('Final.png', [('Hit', shot('films/pixel/0012.png')), ('Revenge', shot('films/pixel/0150.png')), ('Almost dead', shot('films/low/0060.png')), ('Hit on lava', shot('films/pixel_lava/0012.png'))], 1280)
grid('Mist even.png', [(f'B 2  {t}', shot(f'films/{d}.png')) for t, d in [('hit, before', 'pixel_blobs/0012'), ('hit, now', 'pixel_bar/0012'), ('Revenge starts, before', 'pixel_blobs/0081'), ('Revenge starts, now', 'pixel_bar/0081'), ('lava, hit, now', 'pixel_lava/0012'), ('lava, Revenge starts, now', 'pixel_lava/0078')]], 1280)
s = Image.new('RGB', (1940, 660), INK); d = ImageDraw.Draw(s); d.fontmode = '1'
for i, (t, f) in enumerate([('B 1 up close', 'mist'), ('B 2 up close', 'pixel')]):
    label(d, i * 980 + 10, 2, t); s.paste(Image.open(T / f'films/{f}/0012.png').convert('RGB').crop((0, 0, 960, 600)), (i * 980, 56))
s.save(OUT / 'Mist close.png')
s = Image.new('RGB', (2920, 600), INK); d = ImageDraw.Draw(s); d.fontmode = '1'
for i, (t, f) in enumerate([('Rounded', 'bands_corners/'), ('Thin', 'bands_thin/'), ('See-through', 'bands_clear/')]):
    label(d, i * 980 + 10, 2, t); s.paste(shot(f'films/{f}thin_life/0106.png').resize((960, 540), Image.LANCZOS), (i * 980, 56))
s.save(OUT / 'Old rims.png')
