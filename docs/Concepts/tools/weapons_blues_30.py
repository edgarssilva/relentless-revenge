"""Weapon 06: new blue blades to go with Red 6. Other shapes than Blue 1 to 6 (weapons_twins_27.py), same drawing style. Krea 2 draws every blade alone.

    ~/.local/share/sketch-model/serve.sh                       (in another terminal)
    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow python weapons_blues_30.py out_dir seed[,seed] ["Blue 8" ...]
"""
import os, sys, time
from sketch_round_03 import ask
from weapons_demon_26 import LOOK

START = ('One single huge wild fantasy demon dagger, alone, upright with the point up, seen flat from the side, the whole weapon in frame from point to pommel, plain light gray background, no hands, no people, no text. '
         'Its blade: {blade}. At its base: {guard}. {grip}. ')
COLOR = 'The dagger is only white and light blue: the whole blade is bright saturated light ice blue with darker blue shadows, everything at its base and the grip are pure white with pale blue shadows. Dramatic dangerous silhouette, rich drawn detail, jagged and broken, not a clean new sword. '
CLAW, CLOTH = 'A curved white scaled grip with a claw-shaped pommel', 'An old worn grip wrapped in torn white cloth strips with loose ends that hang down'
B = {   # name, blade, what holds it, grip
 'Blue 7': ('Trapped bolt', 'a very wide rough chunk of clear ice blue crystal sharpened into a curved blade, with one thick bright white lightning bolt trapped inside it from bottom to top', 'five long white dragon claws that clutch the crystal from below like a hand', CLAW),
 'Blue 8': ('Held together', 'a wide heavy curved blade shattered into six big jagged ice blue shards that float apart from each other with clear gaps between them, thick white zigzag lightning runs through every gap and holds the shards in the shape of a blade', 'a cracked jagged white shell with thorns', CLAW),
 'Blue 9': ('Jaws', 'two separate long curved ice blue horns that grow up side by side and bend toward each other at the points like the open jaws of a dragon, a wide empty gap between them, one thick white zigzag lightning bolt jumps across the gap', 'a white dragon skull with its mouth open', CLAW),
 'Blue 10': ('Crystal', 'a cluster of four huge sharp ice blue crystal spikes of different lengths fused together side by side, the tallest one is the point, broken facets', 'more short white crystals growing out in all directions', CLOTH),
 'Blue 11': ('Wave', 'a very wide wavy blade that snakes left and right like a burning flame, big deep curves, ending in a curled sharp point', 'white flame-shaped spikes that lick up over the blade', CLAW),
 'Blue 12': ('Shark', 'a very wide heavy curved blade with four huge hooked teeth like shark fins along its back edge, each tooth as wide as the blade', 'a jagged white shell like a broken jaw with teeth', CLAW),
 'Blue 13': ('Hook', 'a sickle sword blade like a khopesh, first a short straight part and then a huge very wide half-moon curve that ends in a long hooked point', 'a jagged white shell with thorns that climbs along the back of the curve', CLAW),
 'Blue 14': ('Plain knife', 'made only of raw lightning, a huge wide jagged ice blue flame of electricity in the shape of a curved blade, with a white hot heart and sharp zigzag edges', 'a small plain broken knife guard, cracked and old, with the lightning bursting out of it', CLOTH),
 'Blue 15': ('Fang', 'one gigantic curved fang torn from a beast, very thick at the root, see-through ice blue with cracks of white light inside', 'the torn white jaw bone the fang still sits in, with two smaller fangs', CLOTH),
}
def prompt(n): _, blade, guard, grip = B[n]; return START.format(blade=blade, guard=guard, grip=grip) + COLOR + LOOK.replace('each blade', 'the blade').replace('The blades look', 'The blade looks')

if __name__ == '__main__':
    out, seeds = sys.argv[1], sys.argv[2].split(','); os.makedirs(out, exist_ok=True)
    for s in seeds:
        for n in sys.argv[3:] or B:
            f = os.path.join(out, f'{n} s{s}.png')
            if os.path.exists(f): continue
            t = time.time(); png = ask(prompt(n), int(s), 640, 1216); open(f, 'wb').write(png); print(n, s, round(time.time() - t, 1), 's', flush=True)
