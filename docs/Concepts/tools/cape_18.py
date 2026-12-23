"""Moves 03: a shorter cape. The drawings of Moves 02 stay as they are, the model repaints only the marked area where the old cloak hung.
Seed 1 everywhere, seed 2 for the flip, seed 4 for the end pose from behind (its back boot was then finished with one more small repaint).

    ~/.local/share/sketch-model/serve.sh                       (in another terminal)
    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow python cape_18.py "../../Media/Moves 02/Drawings" out_dir seeds ["front run3" ...]
"""
import base64, io, json, os, re, sys, time, urllib.request
from PIL import Image, ImageDraw, ImageFilter
import moves_16, moves_17
from builds_15 import B, CLOTHES, HOOD, LOOK

SHORT = 'His cloak is only a short torn cape of plain gray cloth with nothing on it, it ends at his waist. '
FLY = SHORT + 'It flutters out behind him in the wind, ragged at the end. '
FLAG = SHORT + 'The wind lifts it off his back, it flies out behind him to the right like a flag, ragged at the end. Below it we see his black shirt, his hips and both legs. '
HANG = SHORT + 'It hangs down his back, ragged at the end. It never reaches his knees and never touches the ground. Both legs are free and clearly visible. '
KNEE = SHORT + 'The wind still lifts it off his back, it flies out behind him to the right like a flag, ragged at the end. Below it we clearly see his black shirt, his belt, his pale gray trousers and his folded back leg with its black boot on the ground. '
E, L = 1152, 1024   # right and lower edge of the page
CAPE = {   # drawing: how the cape moves, then the outlines the model may repaint
 'front run3': (FLY, [(690, 240), (760, 180), (1130, 180), (1140, 860), (800, 860), (800, 700), (720, 640), (700, 560), (840, 560), (870, 400), (800, 330)], [(535, 600), (470, 680), (470, 735), (640, 735), (670, 700)]),
 'front run2': (FLY, [(590, 240), (700, 150), (E, 150), (E, 760), (780, 880), (690, 880), (650, 720), (700, 620), (724, 510), (700, 520), (640, 590), (606, 600), (604, 400)], [(455, 605), (395, 690), (420, 745), (490, 740), (530, 690), (525, 660)]),
 'front run4': (FLY, [(600, 170), (640, 110), (760, 80), (E, 80), (E, 860), (920, 860), (905, 690), (840, 640), (760, 600), (715, 500), (710, 420), (690, 370), (640, 260)], [(500, 630), (440, 680), (540, 730), (620, 700), (640, 650), (600, 630)]),
 'back run3': (FLAG, [(480, 330), (560, 230), (620, 160), (760, 60), (E, 60), (E, 830), (880, 810), (780, 740), (745, 830), (735, 985), (690, 980), (640, 840), (560, 690), (555, 600), (505, 440)]),
 'back run1': (FLAG, [(440, 330), (520, 230), (590, 160), (760, 60), (E, 60), (E, L), (700, L), (600, 900), (540, 760), (520, 650), (515, 620), (500, 580), (470, 430)]),
 'back run4': (FLAG, [(500, 330), (560, 230), (600, 170), (760, 60), (E, 60), (E, 775), (1060, 775), (850, 700), (740, 600), (700, 520), (650, 430)], [(800, 790), (850, 780), (980, 800), (940, 860), (830, 900)]),
 'front idle': (HANG, [(700, 440), (745, 420), (830, 640), (800, 700), (700, 690), (712, 610), (700, 560)], [(480, 615), (395, 690), (430, 765), (560, 745), (595, 700)]),
 'front kneel': (HANG, [(570, 560), (640, 540), (700, 680), (720, 740), (690, 745), (560, 800), (565, 700)]),
 'front ready': (HANG, [(800, 440), (860, 440), (E, 600), (E, 800), (910, 780), (900, 640), (830, 610), (780, 560), (740, 450), (780, 430)], [(250, 520), (330, 520), (290, 640), (285, 790), (245, 790)], [(560, 580), (460, 680), (480, 740), (650, 720), (640, 660), (600, 590)]),
 'front through': (HANG, [(690, 570), (780, 540), (915, 500), (920, 640), (830, 690), (780, 690), (700, 655)], [(400, 725), (410, 770), (520, 770), (530, 735), (450, 715)]),
 'front wind3': (HANG, [(775, 560), (900, 440), (960, 560), (990, 720), (860, 760), (810, 720), (780, 640)], [(485, 620), (495, 695), (610, 730), (625, 690), (580, 615)]),
 'front wind2': (HANG, [(835, 470), (930, 470), (940, 600), (900, 690), (870, 700), (800, 650), (740, 740), (690, 740), (760, 600), (830, 530)], [(355, 540), (400, 540), (400, 620), (355, 620)], [(490, 600), (525, 600), (520, 640), (540, 740), (480, 790), (478, 640)]),
 'front wind1': (HANG, [(250, 520), (287, 520), (290, 640), (250, 640)], [(360, 640), (385, 640), (420, 760), (480, 790), (470, 815), (370, 850), (355, 780)], [(555, 655), (660, 555), (725, 600), (770, 720), (560, 740)]),
 'front hit1': (HANG, [(1035, 600), (1070, 560), (1095, 640), (1095, 720), (1045, 720)], [(700, 690), (770, 650), (850, 720), (850, 770), (640, 760)]),
 'front dash': (FLY, [(520, 230), (880, 230), (880, 540), (600, 540), (600, 470), (520, 400)]),
 'front flip': (FLY, [(170, 440), (185, 260), (330, 140), (600, 140), (760, 270), (740, 420), (600, 500), (520, 510), (430, 400), (330, 400), (280, 430)]),
 'back idle': (HANG, [(583, 520), (735, 500), (790, 610), (855, 735), (745, 850), (700, 810), (640, 740), (580, 730), (583, 640)]),
 'back kneel': (HANG, [(470, 560), (760, 540), (815, 670), (830, 720), (830, 870), (700, 870), (560, 840), (500, 760), (480, 690)]),
 'back through': (KNEE, [(545, 330), (640, 380), (740, 385), (770, 315), (850, 330), (E, 330), (E, 900), (520, 900), (530, 690), (550, 660), (548, 500)]),
 'back dash': (FLY, [(700, 280), (E, 280), (E, 780), (950, 780), (700, 590), (640, 460)]),
 'back wind1': (HANG, [(770, 560), (840, 560), (880, 660), (850, 740), (820, 690)]),
}
WIPE = {   # painted over with bare page first: what is left of the old cloak below the new edge
 'front idle': [[(700, 580), (765, 545), (E, 650), (E, 900), (700, 880), (692, 735), (712, 640)], [(480, 640), (420, 700), (440, 755), (545, 735), (570, 705)]],
 'front kneel': [[(660, 660), (740, 630), (E, 640), (E, 960), (700, 960), (650, 840), (695, 760), (690, 745)]],
 'front flip': [[(150, 440), (150, 40), (1110, 40), (1110, 640), (830, 640), (800, 440), (700, 440), (600, 500), (520, 510), (430, 400), (330, 400), (280, 430)]],
 'front dash': [[(860, 220), (E, 220), (E, 540), (860, 540)]],
 'front ready': [[(245, 600), (275, 600), (270, 660), (275, 800), (240, 800)]],
 'front through': [[(822, 700), (822, 650), (925, 620), (E, 640), (E, 880), (828, 880)]],
 'front wind3': [[(800, 690), (970, 660), (E, 700), (E, 1000), (855, 1000), (850, 800), (830, 730)], [(495, 640), (505, 685), (600, 715), (605, 680), (575, 630)]],
 'front wind2': [[(900, 690), (940, 600), (925, 480), (1000, 480), (1000, 850), (905, 835), (885, 740)], [(360, 600), (393, 600), (400, 720), (405, 790), (390, 870), (360, 880)]],
 'front wind1': [[(250, 600), (283, 600), (288, 700), (300, 790), (290, 860), (270, 935), (250, 935)], [(570, 690), (720, 680), (760, 730), (730, 870), (560, 790)]],
 'front hit1': [[(1045, 700), (1110, 650), (1110, 900), (1060, 900), (1045, 800)]],
 'back idle': [[(583, 730), (640, 740), (700, 810), (745, 860), (725, 930), (580, 930)]],
 'back kneel': [[(500, 780), (560, 840), (700, 870), (830, 870), (830, 730), (E, 730), (E, L), (480, L)]],
 'back through': [[(520, 840), (880, 870), (872, 690), (E, 660), (E, 1010), (520, 1010)]],
 'back wind1': [[(830, 640), (880, 600), (930, 880), (880, 880), (850, 760)]],
}
OLD = {'back run1': 'run2', 'back run3': 'run1'}   # the file was drawn with another pose's words

def prompt(name, cape):
    """The drawing's own words, minus every sentence about the old cloak."""
    side, pose = name.split(' '); pose = OLD.get(name, pose); hood = HOOD if side == 'front' else moves_16.BACK_HOOD; bare = lambda s: ' '.join(p for p in re.split(r'(?<=[.])\s+', s) if 'cloak' not in p)
    if pose in moves_17.POSE: first, rest = moves_17.BACK.get(pose, moves_17.POSE[pose]) if side == 'back' else moves_17.POSE[pose]; head = f'The main idea: {first}. ' + moves_17.MOOD + moves_17.BODY
    else: rest = re.sub(r', the cloak[^.,]*', '', moves_16.POSE[pose]); head = moves_16.FIRST.get(pose, '') + LOOK + B['Build 3'][1]
    return head + hood + CLOTHES.format('pale gray') + cape + moves_16.SIDE[side] + bare(rest) + moves_16.END

def b64(im): b = io.BytesIO(); im.save(b, 'PNG'); return base64.b64encode(b.getvalue()).decode()
def repaint(im, mask, words, seed):
    body = dict(prompt=words, width=im.width, height=im.height, steps=8, cfg_scale=1.0, seed=seed, batch_size=1, sampler_name='euler', init_images=[b64(im)], mask=b64(mask), denoising_strength=1.0)
    r = urllib.request.Request('http://127.0.0.1:7861/sdapi/v1/img2img', json.dumps(body).encode(), {'Content-Type': 'application/json'})
    new = Image.open(io.BytesIO(base64.b64decode(json.load(urllib.request.urlopen(r, timeout=400))['images'][0].split(',')[-1]))).convert('RGB')
    return Image.composite(new, im, mask.filter(ImageFilter.MaxFilter(9)).filter(ImageFilter.GaussianBlur(3)))   # his body keeps its own lines

if __name__ == '__main__':
    src, out, seeds = sys.argv[1:4]; os.makedirs(out, exist_ok=True)
    for s in seeds.split(','):
        for n in sys.argv[4:] or CAPE:
            f = os.path.join(out, f'{n} s{s}.png')
            if os.path.exists(f): continue
            im = Image.open(os.path.join(src, n + '.png')).convert('RGB'); page = im.getpixel((12, 12)); [ImageDraw.Draw(im).polygon(p, fill=page) for p in WIPE.get(n, ())]; mask = Image.new('L', im.size, 0); [ImageDraw.Draw(mask).polygon(p, fill=255) for p in CAPE[n][1:]]
            t = time.time(); repaint(im, mask, prompt(n, CAPE[n][0]), int(s)).save(f); print(n, s, round(time.time() - t, 1), 's', flush=True)
