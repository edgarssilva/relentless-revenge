"""Looks 01: a tight black shirt, loose pale trousers and flat black shoes, with and without the hood and cloak.

    ~/.local/share/sketch-model/serve.sh                       (in another terminal)
    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python looks_14.py out_dir guide|0.38 [names]
"""
import base64, io, json, os, sys, time, urllib.request
import numpy as np
from PIL import Image, ImageDraw
from parts_sheets_13 import cut

W, H = 896, 1152
INK = ('Character design sketch for a dark Korean action comic, thick rough uneven black brush ink lines and flat gray wash on an empty plain medium gray page. Sleek, sharp and angular shapes, large areas of solid black next to large plain light areas, very little detail, no thin lines. '
       'Cold and dangerous mood, not cute. ')
MAN = ('One full-body young man, a quick and dangerous thief with super deformed proportions and a sturdy strong build, three heads tall, big head, short strong legs, broad shoulders, thick bare muscular arms, big hands. A serious sharp narrow face, cold narrow pale ice blue eyes, thick black eyebrows, thick spiky black hair that points up. ')
CLOTHES = ('He wears a tight plain black short-sleeved shirt that shows his strong chest, very loose wide plain pale gray trousers that are gathered tight below the knee, a pale cloth band around the waist with a small black knot, bare ankles, and flat soft plain black slip-on shoes. ')
END = 'In each hand he holds one big heavy dagger with a very wide pale steel blade, as long as his forearm and hand together, both blades hang low at his sides. He stands calm and upright, relaxed, feet apart. Three-quarter view from slightly above, turned slightly to the left, whole body in frame, empty background, no text.'

def ask(text, seed, start=None, strength=.5):
    png = lambda im: (lambda b: (im.save(b, 'PNG'), base64.b64encode(b.getvalue()).decode())[1])(io.BytesIO()); body = dict(prompt=text, width=W, height=H, steps=8, cfg_scale=1.0, seed=seed, batch_size=1, sampler_name='euler')
    if start: body.update(init_images=[png(start)], mask=png(Image.new('L', start.size, 255)), denoising_strength=strength)
    r = urllib.request.Request('http://127.0.0.1:7861/sdapi/v1/' + ('img2img' if start else 'txt2img'), json.dumps(body).encode(), {'Content-Type': 'application/json'}); return Image.open(io.BytesIO(base64.b64decode(json.load(urllib.request.urlopen(r, timeout=300))['images'][0].split(',')[-1]))).convert('RGB')

HERE = os.path.dirname(os.path.abspath(__file__)); MEDIA = os.path.join(HERE, '..', '..', 'Media'); PAGE, GRAY, INNER, K, PALE = (150, 151, 154), (112, 116, 127), (58, 60, 68), (7, 7, 10), (222, 224, 230)
def open_(*p): return Image.open(os.path.join(MEDIA, *p)).convert('RGB')
def mask(b): return Image.fromarray((b * 255).astype('uint8'))
def shape(im, p, color, w=8): d = ImageDraw.Draw(im); d.polygon(p, fill=color); d.line(p + p[:1], fill=K, width=w, joint='curve')
NECK, TOP, SIZE = 474, 372, .5   # where the neck stands, where the shirt starts, how big the portrait is on the body

def head(im, name, keep, dark=False):
    """Put the finished portrait on the body. keep says which part of it."""
    h = open_('Parts 01', 'Base', name + '.png'); a, on = cut(h, False); k = Image.new('L', h.size, 0); ImageDraw.Draw(k).polygon(keep, fill=255); m = np.minimum(np.asarray(mask(on)), np.asarray(k)); a = np.asarray(a).astype(int)
    if dark: l = a.mean(-1); gray = (l > 70) & (l < 150) & (np.ptp(a, axis=-1) < 32); a[gray] = (40, 42, 50)
    n = round(832 * SIZE); im.paste(Image.fromarray(a.astype('uint8')).resize((n, n), Image.LANCZOS), (NECK - round(385 * SIZE), TOP + 6 - round(616 * SIZE)), Image.fromarray(m).resize((n, n), Image.LANCZOS))
FACE = [(0, 0), (832, 0), (832, 180), (560, 260), (505, 330), (488, 390), (474, 452), (436, 486), (425, 560), (345, 618), (285, 622), (240, 592), (180, 500), (0, 500)]; CAPE = [(0, 0), (832, 0), (832, 705), (700, 690), (600, 705), (540, 680), (470, 740), (400, 716), (330, 745), (240, 712), (130, 668), (0, 600)]; COWL = [(0, 0), (832, 0), (832, 420), (690, 560), (560, 600), (430, 690), (330, 740), (220, 700), (130, 668), (0, 600)]

def body():
    """Look 1 before inking: the standing drawing made stockier, his own head, bigger blades, closed shoes."""
    im, on = cut(open_('Looks 01', 'Base', 'Stand.png')); box = (100, 232, 700, 1152); size = (round(600 * 1.24), round(920 * .82)); X = NECK - round(366 * 1.24); g = Image.new('RGB', (W, H), PAGE); g.paste(im.crop(box).resize(size, Image.LANCZOS), (X, TOP), mask(on).crop(box).resize(size, Image.LANCZOS)); d = ImageDraw.Draw(g)
    at = lambda x, y: (X + (x * 1.28 - 100) * 1.24, TOP + (y * 1.28 - 232) * .82)   # from the 700 x 900 preview to the page
    for p in ([at(214, 790), at(268, 752), at(300, 738), at(336, 738), at(338, 758), at(330, 778)], [at(438, 772), at(476, 770), at(486, 812), at(494, 850), at(488, 880), at(466, 896), at(442, 888), at(430, 856), at(432, 812)]): d.polygon(p, fill=K)
    d.line([at(436, 866), at(448, 880), at(468, 886), at(484, 872)], fill=(150, 152, 158), width=5, joint='curve'); d.line([at(442, 790), at(478, 788)], fill=(150, 152, 158), width=4)
    d.polygon([at(230, 474), at(242, 516), at(130, 640), at(96, 634)], fill=PAGE)
    d.polygon([(NECK - 30, TOP - 50), (NECK + 42, TOP - 60), (NECK + 50, TOP + 22), (NECK - 34, TOP + 22)], fill=(214, 214, 216)); head(g, 'Head', FACE)
    for hx, hy, L in ((*at(236, 500), 330), (*at(436, 562), 372)):
        c, s = -.64, .77; q = lambda u, v: (hx + c * u + s * v, hy + s * u - c * v); shape(g, [q(10, -26), q(L * .55, -36), q(L * .85, -22), q(L, 26), q(L * .7, 40), q(10, 32)], PALE, 7); shape(g, [q(-6, -44), q(16, -44), q(16, 48), q(-6, 48)], K, 4)
    return g

def cloak(im, on):
    """The long torn cloak goes behind him."""
    g = Image.new('RGB', (W, H), PAGE); x, y = NECK, TOP; shape(g, [(x - 118, y + 60), (x - 176, y + 260), (x - 236, y + 470), (x - 262, y + 610), (x - 214, y + 540), (x - 206, y + 690), (x - 158, y + 560), (x - 120, y + 700), (x - 84, y + 590), (x - 10, y + 716), (x + 20, y + 600), (x + 96, y + 736), (x + 118, y + 610), (x + 206, y + 744), (x + 204, y + 600), (x + 316, y + 706), (x + 284, y + 560), (x + 404, y + 612), (x + 338, y + 470), (x + 410, y + 462), (x + 322, y + 340), (x + 250, y + 200), (x + 150, y + 40)], GRAY, 8)
    shape(g, [(x - 96, y + 80), (x - 150, y + 470), (x - 60, y + 520), (x + 60, y + 540), (x + 170, y + 500), (x + 130, y + 80)], INNER, 5); d = ImageDraw.Draw(g)
    for p in ([(x + 170, y + 130), (x + 240, y + 330), (x + 262, y + 540)], [(x + 200, y + 120), (x + 300, y + 330), (x + 350, y + 500)], [(x + 160, y + 200), (x + 190, y + 420), (x + 180, y + 600)]): d.line(p, fill=K, width=4, joint='curve')
    g.paste(im, (0, 0), mask(on)); return g

SIMPLE = 'The main idea: a very strong calm fighter in the simplest possible clothes. '; NAMES = {   # name, long cloak, portrait, how much of the portrait, black cloth, words
 'Look 1': ('Just the clothes', False, None, None, False, 'No hood, no cloak, nothing on his back. '),
 'Look 2': ('Hood down, short', False, 'Head', CAPE, False, 'A loose ripped gray cloth hood has fallen down around his neck and shoulders. No long cloak. '),
 'Look 3': ('Hood up, short', False, 'Hood', CAPE, False, 'He wears a loose ripped gray cloth hood over his head that ends in a short torn cape on the shoulders, black hair spikes poke out of the front. No long cloak. '),
 'Look 4': ('Hood down, cloak', True, 'Head', CAPE, False, 'A loose ripped gray cloth hood has fallen down around his neck and a long torn plain gray cloak hangs behind him. '),
 'Look 5': ('Hood up, cloak', True, 'Hood', CAPE, False, 'He wears a loose ripped gray cloth hood over his head, black hair spikes poke out of the front, and a long torn plain gray cloak hangs behind him. '),
 'Look 6': ('Black hood on shirt', False, 'Hood', COWL, True, 'The tight black shirt has its own black cloth hood, he wears it over his head, black hair spikes poke out of the front. No cloak. ')}
def words(n): return INK + SIMPLE + MAN + CLOTHES.replace('flat soft plain black slip-on shoes', 'soft plain black cloth shoes that cover the whole foot') + NAMES[n][5] + END
def build(n, base):
    _, long, part, keep, dark, _ = NAMES[n]
    if long: _, on = cut(base); base = cloak(base, on)
    if part: head(base, part, keep, dark)
    return base

if __name__ == '__main__':
    out, how = sys.argv[1:3]; os.makedirs(out, exist_ok=True); one = os.path.join(out, 'Look 1.png')
    for n in sys.argv[3:] or NAMES:
        t = time.time(); g = body() if n == 'Look 1' else build(n, Image.open(one).convert('RGB'))
        if how == 'guide': g.save(os.path.join(out, n + ' guide.png'))
        else: ask(words(n), 4, g, float(how)).save(os.path.join(out, n + '.png')); print(n, round(time.time() - t, 1), 's', flush=True)
