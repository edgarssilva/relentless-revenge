"""Cloak 01: P47's banner cloak on the hooded, spiky-haired thief, in five moments. Same model as the other rounds.

Start Krea 2 first with ~/.local/share/sketch-model/serve.sh, then:
    uv run -q --with pillow python sketch_cloak_01.py out_dir seed[,seed] [K1 K2 ...]
"""
import sys, os, time
from sketch_round_03 import ask
from sketch_round_04 import LOOKS
import sketch_revenge_01 as revenge

CLOAK = "a long cloak made of six wide separate strips torn from the war banners of conquered kingdoms, some black and some gray, each strip with one big simple faded emblem such as a sun, a tower or a wave"
WHO = " The figure is a lean young thief, seven heads tall, small head, long legs, plain tight black clothes, wrapped forearms, a big wide dagger in each hand. "
HOOD = "Deep gray cloth hood up, wild spiky black hair poking out of the front. "
END = "One single full-body character, three-quarter view from slightly above, whole body and whole cloak in frame with space around, no text."

P = {
 'K1': ('Cloak', 'Standing', f"The main idea: {CLOAK}. He stands still and tired, and all the strips hang straight down, heavy, their torn ends lying on the ground around his feet. "),
 'K2': ('Cloak', 'Running', f"The main idea: {CLOAK}. He runs fast to the left, and all the strips stream out behind him to the right in long separate rolling waves, each one at a different height, much longer than his body. "),
 'K3': ('Cloak', 'Dash', f"The main idea: {CLOAK}. He dashes very low to the left like an arrow, and all the strips are pulled perfectly straight and flat behind him like speed lines, tight and sharp. "),
 'K4': ('Cloak', 'Spinning cut', f"The main idea: {CLOAK}. He spins in the middle of a circular slash, and all the strips fly out and wrap around him in one big open spiral, like the petals of a black flower. "),
 'K5': ('Cloak', 'Revenge', f"The main idea: {CLOAK}. All the strips rise up into the air around him by themselves like black flames, their torn edges burning with glowing white lightning. His hood has fallen off, his eyes are solid glowing white slits with lightning streaming from them, thin lightning wraps his arms and legs. Low stance, about to attack. "),
}

def prompt(n):
    if n == 'K5': return revenge.LOOK + P[n][2] + WHO + 'Wild spiky black hair. ' + END
    return LOOKS['B'][0] + P[n][2] + WHO + HOOD + END

if __name__ == '__main__':
    out, seeds = sys.argv[1], [int(s) for s in sys.argv[2].split(',')]; os.makedirs(out, exist_ok=True)
    for s in seeds:
        for n in sys.argv[3:] or P:
            f = os.path.join(out, f'{n}_{s}.png')
            if os.path.exists(f): continue
            t = time.time(); png = ask(prompt(n), s); open(f, 'wb').write(png); print(n, s, round(time.time() - t, 1), 's', flush=True)
