"""Weapon 04: the look of Demon 2 (weapons_demon_26.py), but the red and the blue one are two different weapons. Krea 2 draws every blade alone, so any red can go with any blue.

    ~/.local/share/sketch-model/serve.sh                       (in another terminal)
    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow python weapons_twins_27.py out_dir seed[,seed] ["Red 2" ...]
Red 1 and Blue 1 are the two blades of Demon 2.
"""
import os, sys, time
from sketch_round_03 import ask
from weapons_demon_26 import LOOK

START = ('One single long fantasy demon dagger, alone, upright with the point up, seen flat from the side, the whole weapon in frame from point to pommel, plain light gray background, no hands, no people, no text. '
         'Its blade: {blade}. A jagged spiky shell grows up from the guard and grips the lower part of the blade, {shell}. A scaled grip, a claw-shaped pommel. ')
RED = 'The dagger is black and red: the whole blade is bright blood red, the jagged shell, guard and grip are pure black with thin glowing red veins. '
BLUE = 'The dagger is white and light blue: the whole blade is bright light ice blue, the jagged shell, guard and grip are pure white with thin glowing ice blue veins. '
SMOKE = 'The dagger is only black and blood red: the solid part of the blade is bright blood red, the smoke, shell, guard and grip are pure black with a thin red rim. '
STORM = 'The dagger is only white and light blue: the blade is bright light ice blue with a white hot core, the shell, guard and grip are pure white. '
W = {   # name, blade, shell, colors
 'Red 1': ('The one you like', None, None, RED),
 'Red 2': ('Cleaver', 'a heavy broad chopping blade that gets wider toward the top and ends in a hooked point, with one big bite taken out of its back', 'like a clenched black claw with two thick horns pointing down', RED),
 'Red 3': ('Talon', 'a thick blade that sweeps up and then bends far over to one side into a huge hooked talon like a sickle', 'like the scaled leg of a beast with long back spikes', RED),
 'Red 4': ('Smoke', 'a wide curved blade, solid red along its cutting edge, while its whole back edge dissolves into thick curling black smoke that streams away to the side in big bold swirls', 'made of thick black smoke that has turned hard', SMOKE),
 'Red 5': ('Shadow', 'a huge wide crescent blade like the claw of a beast, wrapped from guard to point in black flame-shaped shadow with the red blade glowing through the gaps', 'made of black shadow flames that lick upward', SMOKE),
 'Red 6': ('Ash', 'a wide heavy curved blade whose upper half is breaking apart into big jagged black and red pieces that float upward in black smoke', 'like cracked black rock', SMOKE),
 'Blue 1': ('The one you like', None, None, BLUE),
 'Blue 2': ('Bolt', 'a long narrow blade with the sharp zigzag outline of a lightning bolt, with hard angular corners, ending in a needle point', 'like small sharp broken ice shards', BLUE),
 'Blue 3': ('Needle', 'a very long slim straight blade, sharp on both edges, thin like a needle for stabbing', 'like two slim folded wings that sweep upward', BLUE),
 'Blue 4': ('Wing', 'a slender smooth curved blade whose back edge is cut into long swept feathers like the wing of a bird', 'like layered white feathers', BLUE),
 'Blue 5': ('Spark', 'a wide long blade, solid ice blue along its cutting edge, while its whole back edge dissolves into thick jagged electricity that streams away to the side in big bold white zigzags, like comic book lightning bolts with a light blue glow', 'made of sharp white crystal spikes', STORM),
 'Blue 6': ('Storm', 'a slim straight blade of ice blue crystal with three huge zigzag lightning bolts shooting out sideways from its back edge into the air, bright white with light blue glow, comic book electricity crackling all around the blade', 'made of sharp white crystal spikes', STORM),
}
def prompt(n): _, blade, shell, color = W[n]; return START.format(blade=blade, shell=shell) + color + LOOK.replace('each blade', 'the blade').replace('The blades look', 'The blade looks')

if __name__ == '__main__':
    out, seeds = sys.argv[1], sys.argv[2].split(','); os.makedirs(out, exist_ok=True)
    for s in seeds:
        for n in sys.argv[3:] or [n for n in W if W[n][1]]:
            f = os.path.join(out, f'{n} s{s}.png')
            if os.path.exists(f): continue
            t = time.time(); png = ask(prompt(n), int(s), 640, 1216); open(f, 'wb').write(png); print(n, s, round(time.time() - t, 1), 's', flush=True)
