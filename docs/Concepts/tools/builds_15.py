"""Build 01: P47's own prompt with only the clothes and the body type changed. Every figure is drawn whole, nothing is pasted or squashed.

    ~/.local/share/sketch-model/serve.sh                       (in another terminal)
    PYTHONDONTWRITEBYTECODE=1 uv run -q python builds_15.py out_dir seeds [names]      (HOOD=down draws them with the hood fallen back)
"""
import os, sys, time
from sketch_round_03 import ask

LOOK = 'Character design sketch for a dark Korean action comic, black ink and gray wash on an empty light gray page. Sleek, sharp and angular shapes, large areas of solid black, loose fast rough brush strokes, very little detail. Cold and dangerous mood, not cute. '
HOOD = 'He wears a deep loose ripped gray cloth hood hanging low over his brow, and a short torn cape on the shoulders. Thick spiky black hair sticks out of the front of the hood. '
DOWN = 'His head is bare, the hood is down. The ripped gray cloth hood lies fallen back in loose folds around his neck and shoulders, with a short torn cape. Thick messy spiky black hair stands up from his head, sharp angry eyes, strong jaw. '
CLOTHES = 'Under it only a tight plain black short-sleeved shirt over a strong chest, bare muscular arms, baggy {} trousers with two clearly separate legs, tied tight at the shins, and closed solid black ankle boots. No belts, no straps, no bandages, no armour. '
CLOAK = 'His cloak is made of torn plain gray cloth with nothing on it, very long ragged strips stream far behind him. '
END = ' In each hand he holds one big heavy dagger with a wide curved pale steel blade, as long as his forearm and hand together. Dynamic pose, three-quarter view from slightly above. Whole body in frame, strong unusual silhouette, empty background, no text.'
B = {   # name, body, pose
 'Build 1': ('Tall and lean', 'One full-body young man, a quick and dangerous thief, lean and wiry, seven heads tall, small head, long legs, light on his feet. ', 'Face in shadow. Sprinting forward.'),
 'Build 2': ('Tall and strong', 'One full-body adult man, a dangerous fighter, seven heads tall, small head, very broad shoulders, thick neck, big arms and back, narrow waist, long legs. ', 'Face in shadow. Walking forward slowly and relaxed, shoulders loose, both blades hanging low.'),
 'Build 3': ('Compact and strong', 'One full-body adult man, a dangerous fighter, compact and heavy, five heads tall, broad shoulders, thick arms and thighs, big hands. ', 'Face in shadow. Low wide fighting stance, leaning forward, one knee bent.'),
 'Build 4': ('Small and thick', 'One full-body young man, a quick and dangerous thief with a sturdy strong build, super deformed proportions, three heads tall, huge hood and big head, short thick legs, broad shoulders, thick arms and thighs, big hands and feet, light on his feet. ', 'Face in shadow. Low wide fighting stance, leaning forward, one knee bent.'),
}
def prompt(n, trousers='pale gray', hood=HOOD): _, body, pose = B[n]; return LOOK + body + hood + CLOTHES.format(trousers) + CLOAK + pose + END

if __name__ == '__main__':
    out, seeds = sys.argv[1], sys.argv[2].split(','); os.makedirs(out, exist_ok=True)
    for s in seeds:
        for n in sys.argv[3:] or B: t = time.time(); open(os.path.join(out, f'{n} s{s}.png'), 'wb').write(ask(prompt(n, os.environ.get('TROUSERS', 'pale gray'), DOWN if os.environ.get('HOOD') == 'down' else HOOD), int(s))); print(n, s, round(time.time() - t, 1), 's', flush=True)
