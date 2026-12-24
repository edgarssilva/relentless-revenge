"""Weapon 04: the whole blade is the color, like the demon daggers. One black and red, one white and ice blue. Krea 2 draws each pair whole.

    ~/.local/share/sketch-model/serve.sh                       (in another terminal)
    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow python weapons_demon_26.py out_dir seed[,seed] ["Demon 2" ...]
"""
import os, sys, time
from sketch_round_03 import ask

START = ('A pair of twin long curved fantasy demon daggers, side by side, both upright with the points up, each seen flat from the side, both whole weapons in frame, plain light gray background, no hands, no people, no text. '
         'Both have the same shape: {shape}. ')
COLOR = 'The left dagger is black and red: its whole blade is bright blood red, {black}, and its grip is black. The right dagger is white and light blue: its whole blade is bright light ice blue, {white}, and its grip is white. '
LOOK = ('Korean manhwa action comic style, cel shading, bold black ink outlines, flat saturated colors in two or three hard-edged tones, crisp angular shadow shapes, a soft glow around the edge of each blade. '
        'The blades look like solid glowing crystal and demon horn.')
CURVE = 'a very wide long blade that curves outward to a sharp point, '
D = {   # name, shape, the black part of the red one, the white part of the blue one
 'Demon 1': ('Full blade', CURVE + 'a few hooked thorns low on its back edge, a small horned guard, a scaled grip, a claw-shaped pommel', 'only the small horned guard is black', 'only the small horned guard is white'),
 'Demon 2': ('Claw shell', CURVE + 'a jagged spiky shell that grows up from the guard and grips the lower half of the blade like a claw, two long horns pointing down beside the scaled grip, a claw-shaped pommel', 'the jagged shell and horns are pure black with thin glowing red veins', 'the jagged shell and horns are pure white with thin glowing ice blue veins'),
 'Demon 3': ('Dark back', CURVE + 'a thick thorny spine that runs along the whole back edge from the guard to the point, a horned guard, a scaled grip, a claw-shaped pommel', 'the thick thorny spine and the guard are pure black', 'the thick thorny spine and the guard are pure white'),
 'Demon 4': ('Bone plates', CURVE + 'layered pointed plates like dragon scales that overlap over the lower third of the blade, two big swept wing-like horns as a guard, a scaled grip, a claw-shaped pommel', 'the layered plates and horns are pure black', 'the layered plates and horns are pure white'),
 'Demon 5': ('Eaten by the dark', CURVE + 'hooked thorns on its back edge, a horned guard from which flame-shaped streaks lick far up over the blade, a scaled grip, a claw-shaped pommel', 'the flame-shaped streaks and the guard are pure black', 'the flame-shaped streaks and the guard are pure white'),
 'Demon 6': ('Broken shell', CURVE + 'a cracked outer shell that has broken off in big jagged shards so most of the glowing blade shows through, a horned guard, a scaled grip, a claw-shaped pommel', 'the broken shell shards and the guard are pure black', 'the broken shell shards and the guard are pure white'),
}
def prompt(n): _, shape, black, white = D[n]; return START.format(shape=shape) + COLOR.format(black=black, white=white) + LOOK

if __name__ == '__main__':
    out, seeds = sys.argv[1], sys.argv[2].split(','); os.makedirs(out, exist_ok=True)
    for s in seeds:
        for n in sys.argv[3:] or D:
            f = os.path.join(out, f'{n} s{s}.png')
            if os.path.exists(f): continue
            t = time.time(); png = ask(prompt(n), int(s), 1024, 1216); open(f, 'wb').write(png); print(n, s, round(time.time() - t, 1), 's', flush=True)
