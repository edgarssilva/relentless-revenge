"""Weapon 03: the pair you picked, in fine ink, with a wider center. Krea 2 draws each pair whole, nothing is roughed in with code.
Asked for red and ice blue in one picture it drops one of them, so only the red is asked for. weapons_up_sheet_25.py mirrors that light onto the pale blade in ice blue.

    ~/.local/share/sketch-model/serve.sh                       (in another terminal)
    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow python weapons_fine_25.py out_dir seed[,seed] ["Center 2" ...]
"""
import os, sys, time
from sketch_round_03 import ask

START = ('A pair of matching long curved fantasy daggers, side by side, both upright with the points up, each seen flat from the side, both whole weapons in frame, plain light gray background, no hands, no people, no text. '
         'Both have the same design: a long wide curved blade built from layered plates of forged steel, sharp faceted bevels along the cutting edge, a row of hooked thorns along the back, {center}, a horned guard with four curved spikes, a grip tightly wrapped in worn leather strips, a spiked pommel. Chips and scratches on the edges. '
         'The left dagger is black steel, and {red}. The right dagger is pale silver steel with {pale}. ')
LOOK = 'Highly detailed ink and gray wash drawing by a master comic artist, fine hatching, rich metal reflections, sharp white highlights, deep black shadows. Only the red is in color.'
C = {   # name, the center, the red in it, the pale one
 'Center 0': ('Picked', 'a deep channel in the middle of the blade', 'glowing blood red cracks like lightning run through its channel', 'a dark channel'),
 'Center 1': ('Wider', 'a deep and very wide channel in the middle of the blade that takes up half of its width', 'many thick glowing blood red cracks like lightning fill its wide channel', 'a very wide dark channel'),
 'Center 2': ('Embers and lightning', 'a deep and very wide channel in the middle of the blade that takes up half of its width', 'its wide channel is completely filled with glowing molten blood red lava with black cracked crust floating on it', 'a very wide dark channel'),
 'Center 3': ('Solid light', 'a very wide open center that takes up half of the width of the blade', 'its center is one broad band of bright blood red glass, half as wide as the blade, from the guard to the tip, glowing brightest along its middle and dark red at its edges, with fine ink hatching, small chips and hairline cracks in it', 'a broad band of plain bright white steel in its center'),
 'Center 4': ('One bolt', 'a deep and very wide channel in the middle of the blade that takes up half of its width', 'one very thick jagged glowing blood red lightning bolt fills its wide channel from the guard to the tip', 'a very wide dark channel with one thick jagged white lightning bolt in it'),
 'Center 5': ('Whole middle wider', None, None, None),      # Center 1 with the blade itself made wider, by weapons_up_sheet_25.py
}
def prompt(n): _, center, red, pale = C[n]; return START.format(center=center, red=red, pale=pale) + LOOK

if __name__ == '__main__':
    out, seeds = sys.argv[1], sys.argv[2].split(','); os.makedirs(out, exist_ok=True)
    for s in seeds:
        for n in sys.argv[3:] or list(C)[1:-1]:
            f = os.path.join(out, f'{n} s{s}.png')
            if os.path.exists(f): continue
            t = time.time(); open(f, 'wb').write(ask(prompt(n), int(s), 1024, 1216)); print(n, s, round(time.time() - t, 1), 's', flush=True)
