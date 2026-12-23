"""Player 03: loose gray sketches from a local image model, one figure per picture, then one sheet.

Start Krea 2 first with ~/.local/share/sketch-model/serve.sh, then:
    uv run -q --with pillow python sketch_round_03.py out_dir seed[,seed] [P25 P26 ...]
"""
import sys, os, json, time, base64, io, urllib.request

LOOK = ("A rough five-minute thumbnail sketch by a video game concept artist. One single full-body character, small in the middle of an empty plain light gray page. "
        "Painted with a big flat digital brush in only three flat gray tones: light gray, mid gray and near-black. Large simple shapes, one clean shadow side, a little contact shadow under the feet. "
        "Unfinished and loose, almost no detail, no outlines, no texture, no patterns, no ornaments, no belts or pouches. Black and white only. ")
BODY = ("The character is a lean, quick dagger fighter with slightly stylised compact proportions, about four heads tall, big hands and feet, seen in three-quarter view from slightly above. "
        "He holds two big daggers, one near-black and one pale. ")
END = "Strong clear silhouette, lively pose with a curved line of action, empty background, no text."

P = {
 # nothing over the face
 'P25': ('No mask', 'Messy hair', "Bare face, messy medium-length black hair falling over one eye. Plain short open dark jacket with the sleeves pushed up, simple dark trousers. He slouches, tired, head lowered, both blades hanging low at his sides."),
 'P26': ('No mask', 'Tied hair', "Bare face, long black hair tied high and whipping behind him. Bare wrapped arms, sleeveless top, very wide baggy trousers narrow at the ankle. Wide low fighting stance, one dagger forward, one behind."),
 'P27': ('No mask', 'High collar', "The standing collar of his coat is huge and stiff and reaches right up to his eyes, so his nose, mouth and chin are completely hidden behind it. Only two sharp eyes and swept-back black hair show above the collar. The long dark coat splits into two tails behind him. He walks forward calmly, daggers pointing down."),
 'P28': ('No mask', 'White hair', "Bare face in deep shadow, short spiky white hair that stands out against dark clothes. Tight dark clothes, bare feet, one single long pale sash tied at the waist flying behind. Leaping through the air with both daggers spread."),
 # hoods
 'P29': ('Hood', 'Empty hood', "A big pointed hood with nothing but black shadow inside, and in that shadow one single round glowing white eye, clearly visible. Short cape to the elbows, small stocky body, thick boots. Running fast, leaning forward."),
 'P30': ('Hood', 'Hair poking out', "Hood up with a lot of messy black hair poking out of the front over his eyes, only nose and mouth visible. Short hooded jacket, bare forearms, loose trousers. Crouched and ready, one knee deep."),
 'P31': ('Hood', 'Torn cloak', "A deep hood and one long wide torn cloak wrapped closed around him, one single big dark cone shape from the hood down to the ankles, with a ragged bottom edge. The cloak hides his arms, chest and legs. Only his pale chin, two hands and exactly two blades come out from the gap at the front. Standing still, head tilted down."),
 'P32': ('Hood', 'Hood down', "Hood down, bunched thick around his neck and shoulders, wild messy black hair, bare face with a tired look. Sleeveless hooded vest, bare arms, simple dark trousers. Resting one dagger on his shoulder."),
 # masks
 'P33': ('Mask', 'Blank mask', "A smooth blank white mask covers the whole face, only two thin dark eye slits. Short black hair around it. Slim, all in black, narrow clothes. Standing eerily still with arms slightly out."),
 'P34': ('Mask', 'Horned mask', "A pale demon mask with two horns covers the whole face, long loose black hair falls behind it. Bare chest, one wide sash, very wide dark trousers. Raising one dagger over his head, twisting."),
 'P35': ('Mask', 'Crow mask', "A pale crow mask covers only the top half of his face, with two black eye holes and a short pointed beak for a nose. His bare mouth and chin are visible below it, spiky black hair stands up above it. Short cropped jacket, cloth wrapped around his waist, dark trousers. Lunging far forward, one arm stretched out with a dagger, the other arm back."),
 'P36': ('Mask', 'Mouth cloth', "A dark cloth covers his mouth and nose, short messy hair, sharp eyes. Broad shoulders, sleeveless, strong bare arms. Crouched low to the ground like an animal, one hand on the floor."),
 # mixes
 'P37': ('Mixed', 'Mask on the head', "A pale mask is pushed up on the side of his head, showing his bare face, wild black hair poking out all around it. Loose open robe over dark trousers, one bare shoulder. Relaxed, weight on one leg, daggers low."),
 'P38': ('Mixed', 'Broken mask', "A broken white mask covers only half of his face, the other half is bare, black hair pokes out through the gap. One arm bare, the other in a long wide sleeve. Twisting in the middle of a slash."),
 'P39': ('Mixed', 'Hood and mask', "A dark hood with a plain white mask inside it, long black hair spilling out of the hood at both sides. Short cape, slim legs. Dropping down from above, knees bent, both daggers pointing down."),
 'P40': ('Mixed', 'Beast skull', "He wears a big pale beast skull like a hood, his own face in the shadow under its upper jaw, black hair poking out behind it. Rough fur over the shoulders, thin legs. Prowling forward, hunched."),
}

# the try that went on the sheet; everything else is seed 1
PICK = {'P27': 3, 'P29': 2, 'P30': 2, 'P31': 3, 'P35': 3}

def ask(prompt, seed, w=896, h=1152, steps=8):
    body = dict(prompt=prompt, width=w, height=h, steps=steps, cfg_scale=1.0, seed=seed, batch_size=1, sampler_name='euler')
    r = urllib.request.Request('http://127.0.0.1:7861/sdapi/v1/txt2img', json.dumps(body).encode(), {'Content-Type': 'application/json'})
    return base64.b64decode(json.load(urllib.request.urlopen(r, timeout=300))['images'][0].split(',')[-1])

if __name__ == '__main__':
    out, seeds = sys.argv[1], [int(s) for s in sys.argv[2].split(',')]; os.makedirs(out, exist_ok=True)
    for n in sys.argv[3:] or P:
        for s in seeds:
            f = os.path.join(out, f'{n}_{s}.png')
            if os.path.exists(f): continue
            t = time.time(); png = ask(LOOK + BODY + P[n][2] + ' ' + END, s); open(f, 'wb').write(png); print(n, s, round(time.time() - t, 1), 's', flush=True)
