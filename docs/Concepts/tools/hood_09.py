"""Hood 01: keep the liked U1 drawing as it is and redraw only the hood. Rough cloth shapes go in first as a guide, then Krea 2 inks over them.

    uv run -q --with pillow python hood_09.py out_dir seed[,seed] strength [F1 F2 ...]      (needs serve.sh running; "guide" as strength only saves the guides)
"""
import base64, io, json, os, sys, time, urllib.request
from PIL import Image, ImageDraw, ImageFilter
from sketch_round_07 import R, UPS

HERE = os.path.dirname(os.path.abspath(__file__)); U1 = os.path.join(HERE, '../../Media/Hair 02/U1.png')
PAGE, CLOTH, FOLD, INK = (225, 225, 227), (94, 94, 94), (122, 122, 120), (8, 8, 8)
FRONT = [(224, 164), (262, 200), (296, 252), (320, 308), (330, 350), (300, 392), (268, 422)]       # the opening of the hood
HEM = [(286, 448), (336, 476), (408, 488), (480, 492), (540, 468), (570, 446)]                     # bottom of the short cape
BACK = [(362, 96), (366, 160), (400, 215), (436, 266), (470, 320), (512, 372), (560, 430)]         # peak, neck, shoulder

def along(line, t):
    n = [((a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2) ** .5 for a, b in zip(line, line[1:])]; t *= sum(n)
    for (a, b), l in zip(zip(line, line[1:]), n):
        if t <= l: return (a[0] + (b[0] - a[0]) * t / l, a[1] + (b[1] - a[1]) * t / l)
        t -= l
    return line[-1]

def rag(d, line, pull, spans, fill=CLOTH):
    """Torn points hanging off an edge. Each span is start, end, length; pull is the way the cloth hangs."""
    for a, b, l in spans:
        p, q = along(line, a), along(line, b); mid = along(line, a + (b - a) * .62); tip = (mid[0] + pull[0] * l, mid[1] + pull[1] * l); nick = (q[0] + pull[0] * l * .32, q[1] + pull[1] * l * .32)
        back = lambda s: (s[0] - pull[0] * 9, s[1] - pull[1] * 9); d.polygon([back(p), p, tip, nick, q, back(q)], fill=fill); d.line([p, tip, nick, q], fill=INK, width=5, joint='curve')

def strip(d, pts, w0, w1=4, fill=CLOTH):
    """A long loose strip of cloth with a split end."""
    n = len(pts); L, M = [], []
    for i, (x, y) in enumerate(pts):
        a, b = pts[max(0, i - 1)], pts[min(n - 1, i + 1)]; dx, dy = b[0] - a[0], b[1] - a[1]; k = max(1, (dx * dx + dy * dy) ** .5); w = w0 + (w1 - w0) * i / (n - 1); L.append((x - dy / k * w, y + dx / k * w)); M.append((x + dy / k * w, y - dx / k * w))
    x, y = pts[-1]; a = pts[-2]; e = [(L[-1][0] + (x - a[0]) * .5, L[-1][1] + (y - a[1]) * .5), (x, y), (M[-1][0] + (x - a[0]) * .3, M[-1][1] + (y - a[1]) * .3)]
    d.polygon(L + e + M[::-1], fill=fill); d.line(L + e + M[::-1], fill=INK, width=5, joint='curve')

def slit(d, pts): d.polygon(pts, fill=INK)

FRAY = [(0, .13, 34), (.13, .3, 52), (.3, .42, 30), (.42, .62, 66), (.62, .76, 36), (.76, .97, 54)]
POINTS = [(0, .2, 46), (.2, .36, 74), (.36, .55, 40), (.55, .75, 82), (.75, 1, 52)]
def f1(d): rag(d, FRONT, (-.62, .78), FRAY); rag(d, HEM, (.15, .99), [(a, b, l * .6) for a, b, l in POINTS])
def f2(d):
    strip(d, [(318, 300), (286, 352), (262, 412), (214, 452), (158, 470)], 15); strip(d, [(332, 352), (316, 412), (300, 470), (262, 520)], 13); strip(d, [(238, 172), (214, 214), (208, 262)], 12)
    strip(d, [(380, 190), (450, 196), (520, 178), (596, 204)], 15); strip(d, [(420, 250), (500, 262), (570, 246), (650, 276)], 13); rag(d, HEM, (.25, .97), [(a, b, l * 1.25) for a, b, l in POINTS])
def f3(d):
    d.polygon([(224, 164), (290, 112), (362, 92), (430, 112), (486, 168), (510, 240), (498, 304), (470, 330), (430, 270), (360, 160)], fill=CLOTH); d.line([(224, 164), (290, 112), (362, 92), (430, 112), (486, 168), (510, 240), (498, 304), (470, 330)], fill=INK, width=6, joint='curve')
    for l in ([(372, 120), (420, 190), (440, 268)], [(430, 130), (462, 200), (468, 300)], [(320, 130), (366, 200), (392, 290)]): d.line(l, fill=INK, width=4, joint='curve')
    rag(d, FRONT, (-.7, .7), [(0, .22, 30), (.22, .5, 58), (.5, .7, 34), (.7, .97, 60)]); rag(d, HEM, (.1, 1), POINTS)
def f4(d):
    slit(d, [(268, 158), (330, 138), (346, 160), (300, 186)]); slit(d, [(322, 196), (384, 212), (396, 246), (348, 232)]); slit(d, [(330, 268), (380, 300), (372, 330), (338, 306)])
    for t in ([(272, 158), (222, 70), (304, 146)], [(298, 150), (286, 28), (336, 144)], [(336, 200), (398, 92), (376, 216)]): slit(d, t)
    rag(d, FRONT, (-.62, .78), FRAY); rag(d, HEM, (.15, .99), POINTS)
def f5(d):
    strip(d, [(352, 128), (430, 108), (510, 128), (590, 100), (680, 124), (772, 92)], 34, 10); strip(d, [(400, 214), (486, 208), (560, 234), (640, 216)], 18, 6); rag(d, FRONT, (-.62, .78), FRAY[1:5]); rag(d, HEM, (.2, .98), [(a, b, l * .8) for a, b, l in POINTS])
WORDS = {
 'F1': ('Frayed edge', f1, 'the front edge of his gray hood is torn into ragged uneven points of cloth hanging over his face, and the bottom of his short cape is torn into ragged points'),
 'F2': ('Long loose strips', f2, 'his gray hood is falling apart into long loose torn strips of cloth, some hanging in front of his face and some blowing behind his head'),
 'F3': ('Too big and baggy', f3, 'his gray hood is far too big, a baggy sagging old cloth with deep soft folds drooping behind his head, its edges torn and ragged'),
 'F4': ('Hair through the holes', f4, 'his old gray hood has big ripped holes and black spikes of hair stick out through the holes, every edge torn and ragged'),
 'F5': ('Long torn tail', f5, 'the peak of his gray hood stretches into one long ragged torn tail of cloth blowing behind his head, every edge torn'),
}

def guide(code):
    k = 2; im = Image.open(U1).convert('RGB'); big = im.resize((im.width * k, im.height * k), Image.LANCZOS)
    class Pen:                                      # draw at double size so the guide has soft edges
        def __init__(s): s.d = ImageDraw.Draw(big)
        def polygon(s, p, fill): s.d.polygon([(x * k, y * k) for x, y in p], fill=fill)
        def line(s, p, fill, width, joint=None): s.d.line([(x * k, y * k) for x, y in p], fill=fill, width=width * k, joint=joint)
    WORDS[code][1](Pen()); return big.resize(im.size, Image.LANCZOS)

def b64(im): f = io.BytesIO(); im.save(f, 'PNG'); return base64.b64encode(f.getvalue()).decode()
AREA = [(150, 40), (420, 20), (860, 40), (860, 200), (700, 320), (640, 420), (640, 600), (300, 600), (130, 540), (130, 440), (200, 400), (236, 330), (190, 250), (150, 200)]
def redraw(code, seed, strength):
    im = guide(code); mask = Image.new('L', im.size, 0); ImageDraw.Draw(mask).polygon(AREA, fill=255)
    words = R['U1'][2].replace(UPS['U1'][1], WORDS[code][2] + '. ' + UPS['U1'][1][0].upper() + UPS['U1'][1][1:]).replace('He wears a deep heavy cloth hood with a soft folded peak, and a short layered cape on the shoulders.', 'He wears a loose old torn cloth hood and a short torn cape on the shoulders.')
    body = dict(prompt=words, init_images=[b64(im)], mask=b64(mask), denoising_strength=strength, width=im.width, height=im.height, steps=8, cfg_scale=1.0, seed=seed, batch_size=1, sampler_name='euler')
    r = urllib.request.Request('http://127.0.0.1:7861/sdapi/v1/img2img', json.dumps(body).encode(), {'Content-Type': 'application/json'})
    out = Image.open(io.BytesIO(base64.b64decode(json.load(urllib.request.urlopen(r, timeout=300))['images'][0].split(',')[-1]))).convert('RGB')
    keep = Image.open(U1).convert('RGB'); keep.paste(out, (0, 0), mask.filter(ImageFilter.GaussianBlur(6))); return keep

if __name__ == '__main__':
    out = sys.argv[1]; os.makedirs(out, exist_ok=True); codes = sys.argv[4:] or list(WORDS)
    if sys.argv[3] == 'guide': [guide(c).save(os.path.join(out, c + '_guide.png')) for c in codes]; sys.exit()
    for s in [int(x) for x in sys.argv[2].split(',')]:
        for c in codes: t = time.time(); redraw(c, s, float(sys.argv[3])).save(os.path.join(out, f'{c}_{s}_{sys.argv[3]}.png')); print(c, s, round(time.time() - t, 1), 's', flush=True)
