"""Parts 01: the rough shapes laid over a base drawing before Krea 2 inks it, for the options words alone did not change."""
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

K, PALE, BONE, COAL = (6, 6, 9), (222, 222, 226), (206, 203, 198), (30, 31, 37)
def on(im, poly, color, only=None):
    """Fill a shape. only='light' keeps the ink that is already there, only='skin' also keeps the gray cloth."""
    m = Image.new('L', im.size, 0); ImageDraw.Draw(m).polygon(poly, fill=255); m = np.asarray(m) > 0; a = np.asarray(im).copy()
    if only: m &= a.min(-1) > (105 if only == 'light' else 150)
    a[m] = color; return Image.fromarray(a)
def line(im, pts, w, color=K): ImageDraw.Draw(im).line(pts, fill=color, width=w, joint='curve'); return im
BANGS = [[(205, 350), (312, 340), (268, 488)], [(378, 320), (436, 320), (424, 446)], [(100, 330), (204, 340), (160, 478)]]
def edge(im, poly, w=6): return line(im, poly + poly[:1], w)

def mask(im):
    im = on(im, [(176, 478), (232, 470), (330, 482), (432, 452), (440, 520), (404, 585), (340, 616), (285, 622), (255, 604), (200, 535)], COAL, 'light'); im = line(im, [(178, 480), (232, 470), (330, 482), (430, 452)], 7)
    for p in ([(238, 480), (252, 560), (285, 612)], [(425, 465), (340, 530), (300, 600)]): im = line(im, p, 4, (70, 73, 84))
    return im
def bandage(im, hood=False):
    if not hood:
        for p in ([(486, 388), (600, 372), (700, 300), (716, 344), (610, 420), (490, 424)], [(488, 410), (590, 440), (690, 520), (660, 546), (570, 474), (486, 432)]): im = edge(on(im, p, PALE), p)
    p = [(158, 398), (260, 392), (445, 372), (482, 384), (486, 432), (440, 446), (300, 474), (240, 486), (190, 478)]; im = edge(on(im, p if not hood else [(158, 398), (260, 392), (424, 374), (426, 450), (300, 474), (240, 486), (190, 478)], PALE), p if not hood else [(158, 398), (260, 392), (424, 374), (426, 450), (300, 474), (240, 486), (190, 478)])
    im = line(im, [(172, 436), (260, 446), (424, 408)], 4)
    for b in BANGS: im = on(im, b, K)
    return im
def scar(im):
    for pts, w in (([(338, 434), (356, 470), (336, 498), (366, 530), (350, 566), (372, 596)], 12), ([(356, 470), (392, 486), (400, 512), (424, 520)], 7), ([(336, 498), (308, 512), (300, 538)], 6), ([(366, 530), (398, 544), (404, 570)], 6), ([(350, 566), (322, 580), (316, 602)], 5), ([(330, 404), (318, 380), (330, 352)], 7)): im = line(im, pts, w)
    return im
def jaw(im):
    p = [(432, 440), (452, 486), (420, 580), (346, 640), (262, 632), (198, 552), (176, 486), (212, 520), (300, 540), (384, 512)]; im = edge(on(im, p, BONE), p, 8)
    for x, y, h in ((196, 512, 34), (228, 532, 44), (262, 542, 36), (298, 546, 36), (334, 538, 40), (372, 522, 48)): t = [(x - 15, y + 4), (x + 15, y + 2), (x + 2, y - h)]; im = edge(on(im, t, PALE), t, 5)
    return line(im, [(212, 566), (290, 594), (400, 560)], 5)
def black(im):
    p = [(300, 320), (282, 392), (262, 440), (282, 478), (246, 520), (268, 546), (250, 578), (276, 600), (282, 628), (520, 640), (500, 330)]; eye = [(292, 440), (312, 418), (362, 410), (366, 426), (340, 442)]
    im = on(im, p, K, 'skin'); im = on(im, [(296, 400), (380, 390), (376, 450), (290, 450)], K); im = on(im, eye, (236, 250, 255)); ImageDraw.Draw(im).ellipse((322, 414, 344, 438), fill=(120, 205, 250)); return im
def glove(im):
    im = on(im, [(424, 230), (540, 230), (532, 330), (548, 384), (500, 420), (400, 390), (436, 320)], K, 'light'); p = [(414, 232), (526, 226), (526, 262), (424, 268)]; return edge(on(im, p, PALE), p, 5)
def burned(im):
    im = on(im, [(392, 226), (420, 200), (440, 236), (466, 194), (486, 232), (508, 200), (536, 230), (534, 330), (556, 400), (540, 440), (500, 490), (470, 470), (400, 410), (388, 372), (438, 320)], K, 'light')
    for pts, w in (([(480, 250), (470, 292), (490, 326), (466, 366), (480, 410), (468, 440)], 6), ([(490, 326), (516, 350), (520, 388)], 4), ([(466, 366), (436, 380), (424, 396)], 4), ([(470, 292), (450, 310)], 4)): im = line(im, pts, w, PALE)
    return im
def feet(im):
    a = np.asarray(im).astype(int); y, x = np.mgrid[:im.height, :im.width]; boot = (a.max(-1) < 45) & (((y > 235) & (x < 345)) | ((y > 385) & (x > 480))); m = Image.fromarray((boot * 255).astype('uint8')); inner = np.asarray(m.filter(ImageFilter.MinFilter(9))) > 0; b = np.asarray(im).copy(); b[inner] = (200, 198, 202); return Image.fromarray(b)
def tall(im):
    im = on(im, [(196, 80), (330, 60), (300, 300), (214, 300)], K); im = on(im, [(556, 180), (722, 130), (718, 440), (610, 470)], K)
    for a, b, h in ((((204, 130), (316, 112)), 30, 0), (((212, 206), (304, 192)), 28, 0), (((566, 236), (724, 200)), 40, 1), (((592, 334), (722, 300)), 38, 1), (((606, 470), (742, 440)), 38, 1)): p = [a[0], a[1], (a[1][0] - 2, a[1][1] + b), (a[0][0] + 4, a[0][1] + b)]; im = edge(on(im, p, PALE), p, 5)
    return im
def shin(im):
    for p in ([(196, 70), (262, 40), (318, 70), (296, 244), (222, 262)], [(548, 150), (640, 104), (722, 142), (716, 400), (668, 470), (626, 440)]): im = edge(on(im, p, PALE), p, 8)
    im = line(im, [(204, 116), (262, 134), (312, 112)], 6); return line(im, [(566, 216), (650, 250), (720, 208)], 7)
HIP = [(630, 335), (690, 330), (745, 490), (705, 490)]   # a pale sliver in the base trousers
def panel(im):
    p = [(448, 312), (574, 312), (594, 560), (572, 772), (542, 716), (518, 794), (490, 722), (460, 764), (442, 560)]; im = edge(on(on(im, HIP, K), p, PALE), p, 7); im = line(im, [(490, 330), (486, 690)], 4); im = line(im, [(540, 330), (552, 690)], 4); b = [(412, 296), (668, 290), (666, 326), (414, 332)]; return edge(on(im, b, COAL), b, 5)
def straps(im):
    im = on(im, HIP, K)
    for p in ([(388, 0), (452, 0), (652, 236), (648, 306), (600, 268)], [(640, 0), (700, 20), (690, 60), (430, 300), (424, 226)]): im = edge(on(im, p, PALE), p, 7)
    d = ImageDraw.Draw(im); d.ellipse((498, 88, 582, 172), fill=PALE, outline=K, width=8); d.ellipse((522, 112, 558, 148), fill=K); return im
def belly(im):
    p = [(404, 150), (676, 140), (656, 220), (650, 314), (424, 320), (420, 226)]; im = edge(on(on(im, HIP, K), p, PALE), p, 7)
    for a, b in (((418, 196), (662, 176)), ((422, 224), (656, 232)), ((424, 268), (652, 250)), ((426, 286), (650, 296))): im = line(im, [a, b], 4)
    for p in ([(300, 0), (470, 0), (452, 130), (470, 250), (400, 216), (352, 120)], [(610, 0), (740, 0), (700, 120), (690, 250), (622, 236), (636, 120)]): im = edge(on(im, p, COAL), p, 6)
    return im
ROUGH = {'Waist 4': panel, 'Waist 5': straps, 'Waist 6': belly, 'Shoes 3': tall, 'Shoes 6': shin, 'Shoes 4': feet, 'Head 2': mask, 'Head 3': bandage, 'Head 4': scar, 'Head 5': jaw, 'Head 6': black, 'Hood 2': mask, 'Hood 3': lambda im: bandage(im, True), 'Hood 4': scar, 'Hood 5': jaw, 'Hood 6': black, 'Arm 3': glove, 'Arm 4': burned}
