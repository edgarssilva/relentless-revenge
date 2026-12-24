"""Weapon 03: him with the points up. He grips two short black sticks, so the detailed blades can take their place later.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy --with scipy python weapons_poses_25.py out_dir seeds [poses]          (needs serve.sh)
"""
import os, sys, time
from builds_15 import CLOTHES, HOOD
from moves_16 import SIDE
from moves_17 import BODY, MOOD
from sketch_round_03 import ask

CAPE = 'A short torn plain gray cape hangs from his shoulders and ends at his hips. '
END = ' In each closed fist he holds one short thin straight black stick, and both sticks point up at the sky, never down. No blades, no swords. The whole body is inside the picture with a lot of empty space around him. No motion lines, no effects, no shadow on the floor, empty background, no text.'
POSE = {
 'guard': ('a worn out fighter who still keeps both fists up', 'Low wide stance, both knees deeply bent, feet far apart. His back is bent and his head hangs low, he is out of breath. Both elbows are bent, one fist is held in front of him to the left at the height of his belt, the other fist is held out to the right side at the height of his belt, both fists far away from his body.'),
 'low': ('a tired fighter with his arms hanging wide open, both fists turned up', 'Low wide stance, both knees deeply bent, feet far apart, back bent, head hanging low. Both arms hang down and out to the sides, away from his body, elbows a little bent, fists at the height of his thighs with the palms turned forward.'),
}
def prompt(p): first, rest = POSE[p]; return f'The main idea: {first}. ' + MOOD + BODY + HOOD + CLOTHES.format('pale gray') + CAPE + SIDE['front'] + rest + END

if __name__ == '__main__':
    out, seeds = sys.argv[1], sys.argv[2].split(','); os.makedirs(out, exist_ok=True)
    for s in seeds:
        for p in sys.argv[3:] or POSE:
            f = os.path.join(out, f'{p} s{s}.png')
            if os.path.exists(f): continue
            t = time.time(); open(f, 'wb').write(ask(prompt(p), int(s), 1152, 1024)); print(p, s, round(time.time() - t, 1), 's', flush=True)
