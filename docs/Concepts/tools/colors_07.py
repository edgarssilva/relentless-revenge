"""Turn an ink drawing straight into game pixels: black, gray wash, ice blue and white each become exact palette colors.

    uv run -q --with pillow --with numpy python colors_07.py sketch_dir "../../Media/Player 07"
"""
import sys, os
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from sheet_03 import font
from floors_05 import SPOTS, DOCS
from recolor_06 import edged, place, rgb, shift

CLOTH, ICE, PALE, SKIN = '140019 21182E 35283F', '626E80 9CB6F4 D1DFFF', '7D8B98 A2ACB0 D1DFFF', '985853 B7765E D69E79'
GRAY, LIGHT, DARK = '4A5365 626E80 7D8B98', '626E80 7D8B98 A2ACB0', '21182E 272B3B 383E50'
STRANDS = '140019 272B3B 4A5365'
FACE = (600, 182, 684, 276)   # where things are in R5, in drawing pixels
BLADES = [[(250, 575), (290, 583), (362, 640), (396, 690), (380, 716), (308, 682), (264, 628)], [(712, 596), (742, 580), (812, 634), (868, 710), (792, 682), (726, 628)]]
FACE9, BLADES9 = (612, 250, 690, 330), [[(738, 598), (762, 588), (832, 640), (890, 716), (815, 690), (748, 636)]]
LOOKS = {   # drawing, hood color, face, pale blades, page name
    'R5': ('R5', GRAY, FACE, [], 'as drawn'), 'R5b': ('R5', GRAY, FACE, BLADES, 'pale blades'),
    'R9': ('R9', GRAY, FACE9, BLADES9, 'chunkier, pale blades'), 'R9b': ('R9', LIGHT, FACE9, BLADES9, 'and a lighter hood'),
}

k = lambda *pts: [(round(x * 1.493), round(y * 1.493)) for x, y in pts]
HAIR = {   # hairstyles from Hair 01: the front blade is already pale, the back one is lightened here
    'E1': ('E1', GRAY, (219, 268, 325, 332), [k((10, 450), (40, 428), (112, 376), (130, 392), (90, 428), (50, 446))], 'spiky fringe'),
    'E2': ('E2', GRAY, (264, 268, 357, 352), [k((9, 438), (40, 415), (120, 362), (136, 378), (100, 412), (50, 436))], 'blown to one side'),
    'E3': ('E3', GRAY, (216, 262, 300, 350), [k((7, 430), (40, 412), (110, 370), (130, 385), (95, 412), (45, 432))], 'wild on both sides'),
    'E4': ('E4', GRAY, (228, 258, 325, 335), [k((18, 448), (50, 422), (112, 370), (130, 385), (95, 418), (50, 444))], 'spikes and strands'),
    'E5': ('E5', GRAY, None, [], 'white'),
}

b4 = lambda x0, y0, x1, y1: tuple(round(v * 1.493) for v in (x0, y0, x1, y1))
UP = {   # Hair 02. The sixth value is where the hair is: black there turns blue gray on the lit side
    'U1': ('U1', GRAY, b4(159, 225, 206, 262), [k((6, 458), (40, 440), (110, 385), (128, 392), (90, 432), (45, 458))], 'hood up', b4(75, 78, 215, 232)),
    'U3': ('U3', GRAY, b4(142, 226, 200, 264), [k((14, 450), (50, 428), (110, 378), (140, 396), (95, 425), (50, 448))], 'hood half back', b4(70, 30, 265, 250)),
    'U4': ('U4', GRAY, b4(150, 210, 208, 246), [k((12, 527), (45, 500), (95, 425), (126, 446), (85, 495), (45, 520)), k((370, 492), (500, 490), (526, 476), (492, 513), (440, 520), (370, 522))], 'hood down, spikes', b4(90, 10, 305, 232)),
    'U2': ('U2', GRAY, (*b4(136, 212, 226, 272), 1), [k((8, 527), (45, 508), (92, 432), (118, 450), (85, 490), (45, 520)), k((386, 503), (480, 478), (531, 468), (495, 512), (440, 530), (386, 535))], 'hood down, flame', b4(80, 8, 365, 230)),
}

def shape(a):
    """Everything the page cannot reach from the edge, so pale cloth closed in by ink stays part of him."""
    near = np.abs(a - np.median(np.concatenate([a[:12].reshape(-1, 3), a[-12:].reshape(-1, 3)]), 0)).max(-1) < 13
    ink = Image.fromarray(((~near) * 255).astype('uint8')).filter(ImageFilter.MaxFilter(7)); h, w = near.shape; pad = Image.new('L', (w + 2, h + 2), 0); pad.paste(ink, (1, 1)); ImageDraw.floodfill(pad, (0, 0), 128)
    m = Image.fromarray(((np.asarray(pad)[1:-1, 1:-1] != 128) * 255).astype('uint8')).filter(ImageFilter.MinFilter(7)); return np.asarray(m.filter(ImageFilter.MinFilter(5)).filter(ImageFilter.MaxFilter(5))) > 0

def pixels(path, hood, face, blades, scale, hair=None):
    """scale: game pixels per drawing pixel. Every game pixel takes the material that fills most of it."""
    a = np.asarray(Image.open(path).convert('RGB')).astype(float); m = shape(a); v = a.max(-1); blue = a[..., 2] - a[..., 0]; h, w = m.shape
    kind = np.where(v < 58, 0, np.where(v < 165, 1, 3)); kind[(blue > 14) & (v > 120)] = 2
    tone = np.ones((h, w), int); black = kind == 0; tone[black & ~shift(m, -30, -26)] = 2; tone[black & ~shift(m, 34, 20)] = 0
    tone[kind == 1] = np.digitize(v[kind == 1], (86, 112)); tone[kind == 2] = np.where(v[kind == 2] > 205, 1, 0) + (v[kind == 2] > 226); tone[kind == 3] = np.digitize(v[kind == 3], (185, 215))
    if face: x0, y0, x1, y1 = face[:4]; box = np.zeros((h, w), bool); box[y0:y1, x0:x1] = True; kind[box & ((kind == 3) | ((kind == 1) & (len(face) > 4)))] = 4
    if hair:
        x0, y0, x1, y1 = hair; box = np.zeros((h, w), bool); box[y0:y1, x0:x1] = True; box &= kind == 0; kind[box] = 5; tone[box] = 1; tone[box & ~shift(m, -46, -40)] = 2; tone[box & ~shift(box, 24, 30)] = 0
    for poly in blades:
        b = Image.new('L', (w, h), 0); ImageDraw.Draw(b).polygon(poly, fill=255); b = np.asarray(b) > 0; kind[b] = 3; tone[b] = np.where(shift(b, 0, 16), 1, 2)[b]
    ys, xs = np.where(m); box = (slice(ys.min(), ys.max() + 1), slice(xs.min(), xs.max() + 1)); kind, tone, m = kind[box], tone[box], m[box]; h, w = m.shape
    T = np.array([[rgb(c) for c in r.split()] for r in (CLOTH, hood, ICE, PALE, SKIN, STRANDS)]); H, W = round(h * scale), round(w * scale); out = np.zeros((H, W, 4), 'uint8'); c = 1 / scale
    for y in range(H):
        for x in range(W):
            s = (slice(int(y * c), int((y + 1) * c)), slice(int(x * c), int((x + 1) * c))); b = m[s]
            if b.size == 0 or b.mean() < .45: continue
            n = np.bincount((kind[s] * 3 + tone[s])[b], minlength=18).astype(float); n[6:9] *= 1.3; n[9:15] *= 1.35; k = n.reshape(6, 3).sum(1).argmax(); out[y, x] = (*T[k, n[k * 3:k * 3 + 3].argmax()], 255)   # pale lines are thin, help them a little
    return Image.fromarray(out)

def main(d, out, LOOKS=LOOKS):
    Z, W, H = 3, 92, 70; cw, ch = W * Z + 6, H * Z + 6; page = Image.new('RGB', (118 + len(LOOKS) * cw, 40 + 7 * ch), (28, 28, 32)); dr = ImageDraw.Draw(page)
    minis = {c: edged(pixels(os.path.join(d, n + '.png'), hood, face, blades, 56 / 1085, *hair)) for c, (n, hood, face, blades, _, *hair) in LOOKS.items()}; score = {c: [] for c in LOOKS}
    for i, c in enumerate(LOOKS): dr.text((122 + i * cw, 9), f'{c}  {LOOKS[c][4]}', font=font(17), fill=(235, 235, 235))
    for r, (name, spot) in enumerate(SPOTS.items()):
        view = Image.open(os.path.join(DOCS, 'Game/Media/Places', name + ' view.png')).convert('RGB')
        for k, word in enumerate(name.split()): dr.text((8, 40 + r * ch + 70 + k * 24), word, font=font(17), fill=(200, 200, 208))
        for i, c in enumerate(LOOKS): t, n = place(view, spot, minis[c], W, H); score[c].append(round(n)); page.paste(t.resize((W * Z, H * Z), Image.NEAREST), (118 + i * cw, 40 + r * ch))
    page.save(os.path.join(out, 'On the floors.png')); print(page.size, score)

if __name__ == '__main__': main(sys.argv[1], sys.argv[2], HAIR if 'hair' in sys.argv else UP if 'up' in sys.argv else LOOKS)
