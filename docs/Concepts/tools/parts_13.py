"""Parts 01: close-ups of what he wears, one body part per sheet. Every option of a part is the same drawing with other clothes.

    ~/.local/share/sketch-model/serve.sh                       (in another terminal)
    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy python parts_13.py out_dir [names]
"""
import base64, io, json, os, sys, time, urllib.request
from PIL import Image
from parts_rough_13 import ROUGH

SIZE = 832
INK = ('Character design sheet close-up for a dark Korean action comic, thick rough uneven black brush ink lines and flat gray wash on an empty plain medium gray page. Sleek, sharp and angular shapes, large areas of solid black next to large plain light areas, '
       'very little detail, no thin lines. Black, white and gray only. ')
END = ' Empty background, no text, no letters, nothing else on the page.'
MAN = 'Head and shoulders of a serious young man with a sharp narrow face, pale skin, cold narrow pale ice blue eyes, thick black eyebrows and thick spiky black hair that points up, turned slightly to the left. '
OFF = 'His loose ripped gray cloth hood has fallen down behind his neck. '
ON = 'He wears a loose deep gray cloth hood with ripped edges over his head, black hair spikes poke out of the front of it, the upper face is in black shadow. '
ARM = 'One strong male right arm alone, the forearm hangs down, black sleeve pushed up above the elbow. The fist holds the handle of one big wide curved pale steel machete that points down to the left, the whole blade is one plain flat pale color. '
LEG = 'Two male lower legs alone, from the knees down, standing wide apart, seen from the side and slightly above, loose black trousers end below the knee. '
BODY = 'Only the torso and hips of a strong young man in a fighting stance, from the shoulders to the knees, no head, both arms held away from the body, turned slightly to the left, a plain tight black shirt and wide loose black trousers. '
P = {   # part, name, the main idea
 'Head 1': ('Bare face', MAN, 'a bare face with nothing on it, tired and cold.'),
 'Head 2': ('Black cloth mask', MAN, 'a tight plain black cloth mask covers his nose, mouth, chin and neck, only the eyes stay free.'),
 'Head 3': ('Bandaged eyes', MAN, 'one wide pale cloth bandage is tied across both eyes, the eyes are completely covered, the loose ends hang down behind.'),
 'Head 4': ('Lightning scar', MAN, 'one big black branching scar in the shape of lightning runs from his left eye down over the cheek and down the neck.'),
 'Head 5': ('Beast jaw', MAN, 'the pale lower jaw bone of a wolf with big teeth is tied over his mouth and chin like half a mask.'),
 'Head 6': ('Half turned black', MAN, 'the whole left half of his face has turned solid black like wet ink with a hard ragged edge down the middle, and one glowing pale ice blue eye shines out of the black.'),
 'Arm 1': ('Bare, wrapped fist', ARM, 'a bare forearm, only the palm and the wrist are wrapped in a few bands of pale cloth.'),
 'Arm 2': ('Wrapped to the elbow', ARM, 'the whole forearm is wrapped in wide bands of pale cloth from the elbow to the knuckles, one loose end hangs down.'),
 'Arm 3': ('Long black glove', ARM, 'a long tight solid black fingerless glove covers the whole forearm, with one pale strap below the elbow, bare pale fingers.'),
 'Arm 4': ('Burned black', ARM, 'the bare arm has turned solid black like ink from the fingers to the elbow, with a ragged edge where the pale skin begins, and thin pale branching lightning lines across the black.'),
 'Arm 5': ('One stolen gauntlet', ARM, 'one big dented pale steel forearm guard of a dead knight, too large for him, tied on with black rope, black glove under it.'),
 'Arm 6': ('One band per boss', ARM, 'a bare forearm with four wide cloth bands tied around it one above the other, each band a different gray, black, white, dark gray and light gray, every band has a short knot.'),
 'Shoes 1': ('Soft black boots', LEG, 'soft flat solid black leather ankle boots with a folded top, quiet shoes of a thief, bare shins.'),
 'Shoes 2': ('Split toe and wraps', LEG, 'solid black Japanese split-toe tabi shoes, the shins are wrapped in wide bands of pale cloth up to the knee.'),
 'Shoes 3': ('Tall strapped boots', LEG, 'tall solid black leather boots up to the knee with three wide pale straps and buckles.'),
 'Shoes 4': ('Barefoot, wrapped', LEG, 'both feet are bare with free toes, pale cloth is wrapped around the middle of both feet and both ankles.'),
 'Shoes 5': ('Rope sandals', LEG, 'flat woven straw rope sandals tied with black cord that crosses up the bare shins.'),
 'Shoes 6': ('Pale shin guards', LEG, 'steel armor plates on the shins, one plain long pale steel shin guard and one pointed knee plate on each leg, over solid black boots.'),
 'Waist 1': ('Knotted sash', BODY, 'one very wide pale cloth sash around the waist with a big knot at the side and two long hanging ends.'),
 'Waist 2': ('Two crossed belts', BODY, 'two wide plain pale leather belts cross low on the hips in a big X, one big buckle, nothing hangs from them, no weapons.'),
 'Waist 3': ('Rope with shards', BODY, 'a thick pale rope is tied around the waist, five big sharp black crystal shards hang from it.'),
 'Waist 4': ('Long front cloth', BODY, 'one long plain pale cloth panel with a ragged end hangs from a black belt down the front between the legs.'),
 'Waist 5': ('Chest straps', BODY, 'two wide plain pale leather straps cross over the chest in a big X with one plain round metal ring in the middle, nothing hangs from them, no weapons.'),
 'Waist 6': ('Wrapped belly', BODY, 'the whole belly and ribs are wrapped in wide bands of pale cloth, over it an open short black jacket.'),
}

OUTFIT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'Media', 'Outfit 01')
START = {'Head': ('J1', (120, 190, 560, 630)), 'Hood': ('J2', (120, 200, 560, 640)), 'Arm': ('J1', (330, 590, 760, 1020))}   # crops of the finished drawing, so he stays the same man
def crop(k):
    f, box = START[k]; return Image.open(os.path.join(OUTFIT, f + '.png')).convert('RGB').crop(box).resize((SIZE, SIZE), Image.LANCZOS)

def ask(text, seed, start=None, strength=.6):
    body = dict(prompt=text, width=SIZE, height=SIZE, steps=8, cfg_scale=1.0, seed=seed, batch_size=1, sampler_name='euler'); png = lambda im: (lambda b: (im.save(b, 'PNG'), base64.b64encode(b.getvalue()).decode())[1])(io.BytesIO())
    if start: body.update(init_images=[png(start)], mask=png(Image.new('L', start.size, 255)), denoising_strength=strength)
    r = urllib.request.Request('http://127.0.0.1:7861/sdapi/v1/' + ('img2img' if start else 'txt2img'), json.dumps(body).encode(), {'Content-Type': 'application/json'})
    return Image.open(io.BytesIO(base64.b64decode(json.load(urllib.request.urlopen(r, timeout=300))['images'][0].split(',')[-1]))).convert('RGB')

def text(n, hood=False):
    _, base, idea = P[n]; return INK + 'The main idea: ' + idea + ' ' + base + ((ON if hood else OFF) if base is MAN else '') + END

BASES = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'Media', 'Parts 01', 'Base'); HOW = {'Head': .62, 'Hood': .62, 'Arm': .68, 'Shoes': .86, 'Waist': .86}   # how far an option may move away from its base
if __name__ == '__main__':
    out = sys.argv[1]; os.makedirs(out, exist_ok=True); seed = int(os.environ.get('SEED', 4))
    for n in sys.argv[2:] or [n for part in ('Arm', 'Head', 'Shoes', 'Waist') for n in P if n.startswith(part)]:
        part = n.split()[0]
        for k in ((part, 'Hood') if part == 'Head' else (part,)):
            t = time.time(); name = n.replace('Head', k); base = Image.open(os.path.join(BASES, k + '.png')).convert('RGB'); how = float(os.environ.get('HOW', HOW[k]))
            if name in ROUGH: base, how = ROUGH[name](base), .3 if name in ('Head 5', 'Hood 5', 'Shoes 6') else .46 if k in ('Head', 'Hood', 'Arm') else .5 if name in ('Shoes 3', 'Waist 4', 'Waist 5', 'Waist 6') else HOW[k]
            ask(text(n, k == 'Hood'), seed, base, how).save(os.path.join(out, name + '.png')); print(n, k, round(time.time() - t, 1), 's', flush=True)
