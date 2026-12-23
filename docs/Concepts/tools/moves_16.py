"""Moves 01: the key drawings for a half-animated placeholder. Build 3's own words, only the pose and the side we see change.

    ~/.local/share/sketch-model/serve.sh                       (in another terminal)
    PYTHONDONTWRITEBYTECODE=1 uv run -q python moves_16.py out_dir front|back seeds [poses]
"""
import os, sys, time
from builds_15 import B, CLOAK, CLOTHES, HOOD, LOOK
from sketch_round_03 import ask

SIDE = {
 'front': 'He faces the lower left corner of the picture, three-quarter front view from slightly above, face in shadow. ',
 'back': 'Seen from behind: he faces away from us toward the upper left corner of the picture, three-quarter back view from slightly above. We see the back of his hood and his back, his face is not visible. ',
}
BACK_HOOD = 'He wears a deep loose ripped gray cloth hood, seen from behind, and a short torn cape on the shoulders. Only a few black hair spikes stick out at the side of the hood. '
END = ' In each hand he holds one big heavy dagger with a wide curved pale steel blade, as long as his forearm and hand together. The whole body, both blades and the whole cloak are inside the picture with empty space around them. No motion lines, no effects, no shadow on the floor, empty background, no text.'
POSE = {
 'idle': 'Low wide stance, both knees deeply bent, thighs almost level, feet far apart. He is worn out after a long fight and gasps for air: back hunched far forward, shoulders heavy and raised, head hanging low, both arms hanging down loose between and beside his knees, the tips of the blades resting on the ground. The torn cloak hangs down his back and only its ends lift a little.',
 'ready': 'Striking a pose right before a sudden sprint: coiled extremely low like a sprinter at the start, chest almost on his front knee, back leg stretched far behind him, one blade held in front of his face, the other pulled far back, completely still and tense, the cloak just starting to lift.',
 'skid': 'He was running far too fast and trips over his own feet: his whole body is tipped forward to the left at a steep angle and about to fall on his face, all his weight on the toes of one bent leg, the other leg kicked high up in the air behind him, both arms thrown up and out wide like wings to catch his balance, the cloak flying forward over his head.',
 'run4': 'Running very fast to the left, body leaning far forward, a huge stride with the other leg: his left leg, the one closest to us, reaches far forward with the knee high, his right leg on the far side is stretched out far behind him, both feet off the ground. Both arms trail behind him.',
 'run1': 'Running very fast to the left, body leaning far forward, a huge stride: his front leg reaches far forward with the knee high, his back leg is stretched out far behind him, both feet off the ground. Both arms trail behind him.',
 'run2': 'Running very fast to the left, body leaning far forward, standing on one deeply bent leg under his body, the other foot tucked up behind him. Both arms trail behind him.',
 'run3': 'Running very fast to the left, body leaning far forward, a long stride with the heel of the front foot just touching the ground and the back foot pushing off its toes. Both arms trail behind him.',
 'dash': 'Dashing to the left like an arrow, very low, his body almost flat above the ground, one leg stretched far back, the other knee under his chest, both arms and blades swept straight back behind him, the cloak a long straight line behind him.',
 'wind1': 'Winding up for a cut: knees bent, body twisted away, one dagger pulled far back behind his shoulder, the other arm in front of his chest.',
 'hit1': 'At the end of a mighty cut: a very deep lunge to the left, front knee bent, back leg straight, one arm fully stretched out to the left with the dagger, the other arm far back, the cloak whipping around him.',
 'hit2': 'At the end of a wide backhand cut: a deep lunge to the left, body twisted open, one arm swung wide out and up to the side with the dagger, the other arm across his belly, the cloak whipping around him.',
 'wind3': 'Winding up for a double cut: crouched, both arms crossed high in front of his chest, both daggers pointing up beside his head.',
 'hit3': 'At the end of a double cut: a very deep lunge to the left, both arms stretched out wide and low to both sides, both daggers pointing out, chest forward, the cloak thrown back behind him.',
 'flip': 'In the middle of a front somersault high in the air, upside down: his head and hood point down to the ground, his back is round, both knees are pulled tight against his chest and both boots point up to the sky. Both blades stick out to the sides. The cloak whips around him in a big curve. Nothing touches the ground.',
 'land': 'Landing from a great jump: crouched extremely low, one knee on the ground, the other leg out to the side, both daggers struck into the ground in front of him, the cloak flying up behind him.',
 'kneel': 'Kneeling on one knee, head bowed, both hands pressing one dagger straight down into the ground in front of him, the cloak lying around him.',
}
FIRST = {'skid': 'The main idea: a man losing his balance, tipping over forward on one foot. ', 'idle': 'The main idea: an exhausted fighter, hunched over low on bent legs, catching his breath. ', 'flip': 'The main idea: a man tumbling upside down through the air, rolled up like a ball. '}
def prompt(side, pose): return FIRST.get(pose, '') + LOOK + B['Build 3'][1] + (HOOD if side == 'front' else BACK_HOOD) + CLOTHES.format('pale gray') + CLOAK + SIDE[side] + POSE[pose] + END

if __name__ == '__main__':
    out, side, seeds = sys.argv[1], sys.argv[2], sys.argv[3].split(','); os.makedirs(out, exist_ok=True)
    for s in seeds:
        for p in sys.argv[4:] or POSE: t = time.time(); png = ask(prompt(side, p), int(s), 1152, 1024); open(os.path.join(out, f'{side} {p} s{s}.png'), 'wb').write(png); print(side, p, s, round(time.time() - t, 1), 's', flush=True)
