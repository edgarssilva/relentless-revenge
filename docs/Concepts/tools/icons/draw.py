"""Icons 01: Krea 2 draws every item and power big, pixels.py makes game pixels from it.
    ~/.local/share/sketch-model/serve.sh        (in another terminal)
    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow python draw.py out_dir seed[,seed] [name ...]"""
import os, sys, time
sys.path.insert(0, '/home/edgarssilva/repos/relentless-revenge/docs/Concepts/tools')
from sketch_round_03 import ask
LOOK = ('Korean manhwa action comic style, cel shading, thick bold black ink outline all around the object, flat colors in two or three hard-edged tones, strong light from the upper left, dark fantasy. '
        'One single object, alone, big and centered, chunky with a very clear silhouette, seen slightly from above, on a plain flat light gray background, no shadow on the ground, no hands, no people, no text, no frame.')
RED = ' Only black and blood red, with thick curling black smoke.'
BLUE = ' Only white and light ice blue, with sharp comic book lightning.'
BOTH = ' Only black, violet and white, black smoke with violet and white lightning inside.'
RED2 = ' Only black, blood red and one white highlight.'
BLUE2 = ' Only black, light ice blue, blue and white.'
W = {
 # items, real things from the prison
 'second shadow': 'A small hooded rag doll sewn from torn black cloth, with two glowing white eyes and one white thread stitched across its chest, arms hanging.',
 'cracked crown': 'A small heavy royal crown of dull old gold seen exactly from the front at eye level, a tall band with five thick spikes, the spike on the right snapped off short, one jagged black crack running down through the front.',
 'black candle': 'A short thick candle of pure black wax with black wax dripping down its sides, standing in a small bone white dish, with a tall pale white flame.',
 'long night': 'A chunky hourglass seen exactly from the front with two thick dark iron plates, no side posts, the top bulb pure black, the bottom bulb full of bright glowing violet sand.',
 'storm jar': 'A simple square glass jar seen exactly from the front with a flat brown cork lid, dark navy inside, one very big thick white zigzag lightning bolt filling the jar.',
 'greedy coin': 'One big thick old gold coin seen from the front, with a wide grinning mouth full of sharp teeth carved in the middle and one closed eye.',
 # powers
 'backblast': 'A round star shaped blast seen from the front, eight thick bright blood red flame spikes pointing outward from a white hot middle, a few black smoke curls between them.' + RED,
 'ambush': 'One single huge wide open demon eye seen from the front, blood red iris filling most of it with a tall black slit pupil, thick black lids with sharp corners. Only the eye, no smoke, no skin.' + RED2,
 'blood price': 'One huge drop of blood, bright blood red, with a black dagger point inside it and black smoke curling off its tip.' + RED,
 'split bell': 'One big church bell seen exactly from the front, classic wide bell shape with a flared rim and a clapper, solid light ice blue with darker blue shading, broken into a left half and a right half with a wide jagged black gap down its middle, both halves tilting apart.' + BLUE2,
 'loose spring': 'A thick coiled spring stretched tall with wide open gaps between only four coils, light ice blue metal, a small lightning bolt jumping off the top.' + BLUE,
 'live smoke': 'One big jagged white lightning bolt striking down in front of a round dark blue storm cloud, the cloud has clear light ice blue edges.' + BLUE,
 # evolutions
 'bell choir': 'One big violet church bell seen from the front with a black clapper, two thick curved sound rings on its left and two on its right, white lightning crack down its middle.' + BOTH,
 'needle dance': 'Two long slim daggers crossed like an X, points up, the left one bright violet, the right one white, a thin violet circle slash behind them.' + BOTH,
 'thundercloud': 'One huge thick white and violet zigzag lightning bolt striking down out of a flat wide violet and black storm cloud at the top.' + BOTH,
}
if __name__ == '__main__':
    out, seeds = sys.argv[1], sys.argv[2].split(','); os.makedirs(out, exist_ok=True)
    for s in seeds:
        for n in sys.argv[3:] or W:
            f = os.path.join(out, f'{n} s{s}.png')
            if os.path.exists(f): continue
            t = time.time(); open(f, 'wb').write(ask(W[n] + ' ' + LOOK, int(s), 768, 768)); print(n, s, round(time.time() - t, 1), 's', flush=True)
