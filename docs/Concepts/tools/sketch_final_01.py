"""Player 05: one base character, and sheets that each change one thing. Same model as the other rounds.

Start Krea 2 first with ~/.local/share/sketch-model/serve.sh, then:
    uv run -q --with pillow python sketch_final_01.py out_dir seed[,seed] [B1 C1 ...]
"""
import sys, os, time
from sketch_round_03 import ask

INK = "Character design sketch for a dark Korean action manhwa, black ink and gray wash on an empty light gray page. Sleek, sharp and angular shapes, a few quick brush strokes, little detail. Cold and dangerous mood. "
COLOR = "Character design sketch for a dark Korean action manhwa, black ink with flat muted color washes on an empty light gray page. Sleek, sharp and angular shapes, a few quick brush strokes, little detail, only three or four flat colors. Cold and dangerous mood. "
BODY = "The figure is a lean young thief, seven heads tall, small head, long legs. "
HEAD = "A deep cloth hood is up, with wild spiky black hair poking out of the front over his eyes. "
CLOAK = "From his shoulders hang four wide separate cloak strips torn from war banners, ragged at the ends, reaching only to his knees and lifting a little in the wind. "
CLOTHES = "Plain fitted dark clothes, wrapped forearms and wrapped shins. "
BLADES = "In each hand he holds one big heavy dagger with a very wide blade, as long as his forearm and hand together, clearly visible and away from the cloak. "
POSE = "He stands ready in a wide relaxed stance, knees a little bent. One single full-body character, three-quarter front view from slightly above, whole body in frame with space around, no text."

P = {}
def prompt(n): return P[n][2]
def add(code, group, name, look=INK, body=BODY, head=HEAD, cloak=CLOAK, clothes=CLOTHES):
    P[code] = (group, name, look + body + head + cloak + clothes + BLADES + POSE)

# body: same outfit, different build
add('B1', 'Body', 'Tall')
# the model draws people taller than asked, so the names give the measured height and the text asks for less
add('B2', 'Body', 'Middle', body="The figure is a short young thief with chunky game proportions, only three and a half heads tall: big head and hood, short legs, short body, large hands and feet, oversized daggers. Serious and dangerous, not cute. ")
add('B3', 'Body', 'Compact', body="The figure is a tiny young thief with super deformed proportions, only two and a half heads tall: huge hood and head, very small body, stubby legs, huge daggers. Grim and serious. ")
add('B4', 'Body', 'Short', body="The figure is a chibi game character, only two heads tall: the hooded head is enormous and takes up almost half of his whole height, with a tiny short body, very short stubby legs, small feet and huge oversized daggers. Grim, angry and serious. ")
add('B5', 'Body', 'Broad', body="The figure is a powerful young fighter, six heads tall, very broad shoulders, thick neck, strong arms, narrow waist, short legs. ")
add('B6', 'Body', 'Broad and compact', body="The figure is a squat powerful fighter with super deformed proportions, only two and a half heads tall: huge hood and head, very wide shoulders and chest, thick strong arms, big fists, very short legs, huge daggers. Grim and serious. ")

# color: same drawing, different colors
def color(code, name, hood, cloak, clothes, hair='black'):
    add(code, 'Color', name, COLOR, head=f"A deep {hood} cloth hood is up, with wild spiky {hair} hair poking out of the front over his eyes. ",
        cloak=CLOAK.replace('four wide separate cloak strips', 'four wide separate cloak strips').replace(', ragged at the ends', f', {cloak}, ragged at the ends'), clothes=clothes)
def fit(c): return f"Plain fitted {c} clothes, wrapped pale forearms and shins. "
P['C1'] = ('Color', 'Blood banner', COLOR + BODY + HEAD.replace('A deep cloth hood', 'A deep gray cloth hood') + CLOAK.replace('four wide separate cloak strips', 'four wide separate dark red cloak strips') + fit('charcoal') + BLADES + POSE)
color('C2', 'Storm blue', 'midnight navy blue', 'all of them light cold steel blue', fit('midnight navy blue'))
color('C3', 'Cold white', 'cold icy white', 'all of them cold icy white like snow with pale blue gray shadows', fit('black'))
color('C4', 'Stolen royal', 'dark gray', 'all of them deep royal violet with a thin silver border', fit('black'))
color('C5', 'Seven flags', 'charcoal gray', 'each strip a different faded color: one dusty blue, one dark teal, one rust orange, one violet', fit('charcoal'))
color('C6', 'Deep sea', 'very dark teal', 'all of them dark teal green', fit('black'))
color('C7', 'All black, white hair', 'black', 'all of them black with a thin pale ice blue edge', fit('black'), hair='snow white')
color('C8', 'Two halves', 'charcoal gray', 'the two strips on his left side dark crimson red and the two strips on his right side pale ice blue', fit('charcoal'))

# cloak: same person, different cut
add('L2', 'Cloak', 'Four, to the knee')
add('L1', 'Cloak', 'Three, to the hip', cloak="From his shoulders hang three wide separate cloak strips torn from war banners, short, ragged at the ends, reaching only to his hips. ")
add('L3', 'Cloak', 'Three, to the ankle', cloak="From his shoulders hang three very wide separate cloak strips torn from war banners, long and heavy, ragged at the ends, reaching down to his ankles behind him. ")
add('L4', 'Cloak', 'One side only', cloak="All of his cloak hangs from one shoulder only: three wide ragged strips torn from war banners cover his left arm and left side down to the knee. His right arm and right side are completely free and uncovered. ")
add('L5', 'Cloak', 'Two long tails', cloak="Only two long pointed cloak strips torn from war banners come out from under the hood at his back, narrow at the top and wide at the ends, floating behind him like the tail of a swallow. ")

# clothes under the cloak
add('O1', 'Clothes', 'Wrapped jacket')
add('O2', 'Clothes', 'Loose fighter', clothes="Sleeveless wrapped top, bare arms with wrapped forearms, wide sash and very wide loose gray trousers tied at the ankle. ")
add('O3', 'Clothes', 'Stolen armour', clothes="Fitted dark clothes with only a few pieces of stolen gray knight armour that do not match: one big shoulder plate, one steel glove, one knee plate. ")
add('O4', 'Clothes', 'Bandaged', clothes="Bare arms and bare shoulders, chest and stomach wrapped tightly in pale bandages, baggy dark trousers, bare feet. ")
add('O5', 'Clothes', 'Long coat', clothes="A long narrow dark coat closed at the chest with a high collar, split at the front from the waist down to the shins, tall gray boots. ")
add('O6', 'Clothes', 'Escaped prisoner', clothes="Torn pale gray prison clothes with ragged short sleeves and ragged short trousers, a rope belt, a broken iron cuff on each wrist and ankle, bare feet. ")

# example mixes of the sheets above, in color
SHORT = "The figure is a tiny young thief with super deformed proportions, only two and a half heads tall: huge hood and head, very small body, stubby legs, huge daggers. Grim and serious. "
def hood(c, hair='black'): return f"A deep {c} cloth hood is up, with wild spiky {hair} hair poking out of the front over his eyes. "
add('M1', 'Mix', 'B3 C8 L2 O2', COLOR, SHORT, hood('charcoal gray'), CLOAK.replace(', ragged at the ends', ', the two strips on his left side dark crimson red and the two strips on his right side pale ice blue, ragged at the ends'),
    "Sleeveless charcoal wrapped top, bare arms with pale wrapped forearms, wide sash and very wide loose light gray trousers tied at the ankle. ")
add('M2', 'Mix', 'B3 C3 L4 O3', COLOR, SHORT, hood('cold icy white'), "All of his cloak hangs from one shoulder only: three wide ragged strips of cold icy white cloth with pale blue gray shadows cover his left arm and left side down to the knee. His right arm and right side are completely free and uncovered. ",
    "Fitted black clothes with only a few pieces of stolen steel gray knight armour that do not match: one big shoulder plate on his right shoulder, one steel glove, one knee plate. ")
add('M3', 'Mix', 'B3 C7 L3 O5', COLOR, SHORT, hood('black', 'snow white'), "From his shoulders hang three very wide separate cloak strips, black outside and pale ice blue inside, long and heavy, ragged at the ends, reaching down to his ankles behind him. ",
    "A long narrow black coat closed at the chest with a high collar, split at the front from the waist down to the shins, tall gray boots. ")

# picked: M2's sturdier body with M3's design
STURDY = "The figure is a sturdy young fighter with stylised game proportions, only three heads tall: big hooded head, wide solid shoulders and chest, thick arms and legs, big hands, big boots, huge daggers. Heavy and strong but quick. Grim and serious. "
COAT = "A long black coat closed at the chest with a high collar, split at the front from the waist down to the shins, thick gray forearm guards, tall sturdy gray boots. "
LINED = "Over the coat a short black shoulder cape, and from his shoulders hang three very wide separate cloak strips, black outside and pale ice blue inside, long and heavy, ragged at the ends, reaching down to his ankles behind him. "
LOW = "Low wide fighting stance, one knee bent forward, leaning in, weight on the front foot. One single full-body character, three-quarter front view from slightly above, whole body in frame with space around, no text."
add('N1', 'New base', 'Sturdy, standing', COLOR, STURDY, hood('black', 'snow white'), LINED, COAT)
P['N2'] = ('New base', 'Sturdy, ready to fight', COLOR + STURDY + hood('black', 'snow white') + LINED + COAT + BLADES + LOW)

# N1 and N2 came out thick enough, but with a small grown-up head. These ask for a bigger one.
BIGHEAD = "The figure is a sturdy young fighter with super deformed proportions, only two and a half heads tall: huge hood and big head with a sharp young face, wide shoulders and chest, thick strong arms, big hands, short thick legs, big boots, huge daggers. Grim and serious. "
def dressed(hood_color, hair, cape, outside, inside, coat, metal):
    return hood(hood_color, hair) + f"Over the coat a short {cape} shoulder cape, and from his shoulders hang three very wide separate cloak strips, {outside} outside and {inside} inside, long and heavy, ragged at the ends, reaching down to his shins behind him. A long {coat} coat closed at the chest with a high collar, split at the front from the waist down to the shins, thick {metal} forearm guards, tall sturdy {metal} boots. "
M3LIKE = dressed('black', 'snow white', 'black', 'black', 'pale ice blue', 'black', 'gray')
add('N3', 'New base', 'Bigger head, standing', COLOR, BIGHEAD, M3LIKE, '', '')
P['N4'] = ('New base', 'Bigger head, ready to fight', COLOR + BIGHEAD + M3LIKE + BLADES + LOW)

# Color key: the same man with one loud color per part, so recolor_06.py can swap every part to exact game colors.
KEY = COLOR.replace('flat muted color washes', 'flat bright color fills, every fill with one darker shade for the shadow side').replace('only three or four flat colors', 'every garment has its own different color')
KEYED = dressed('bright red', 'pure white', 'bright red', 'bright red', 'bright yellow', 'bright blue', 'bright green')
P['X1'] = ('Color key', 'Standing', KEY + BIGHEAD + KEYED + BLADES.replace('dagger with', 'purple dagger with') + POSE)
P['X2'] = ('Color key', 'Ready to fight', KEY + BIGHEAD + KEYED + BLADES.replace('dagger with', 'purple dagger with') + LOW)

# "Don't like the heavier cloak": same man, shoulder cape gone, five lighter ideas.
def light(cloak, hood_color='black', hair='snow white', coat='black', metal='gray'):
    return hood(hood_color, hair) + cloak + f"A long {coat} coat closed at the chest with a high collar, bare shoulders of the coat clearly visible, split at the front from the waist down to the shins, thick {metal} forearm guards, tall sturdy {metal} boots. "
def lighter(o='black', i='pale ice blue'): return {
    'T1': ('Three thin strips', f"There is no cape. Only three narrow light cloth strips, {o} outside and {i} inside, hang from the back of his shoulders, thin and airy with wide gaps between them, ragged at the ends, blowing out to one side behind him. "),
    'T2': ('Two long tails', f"There is no cape and no cloak. Only two long narrow ribbons of cloth, {o} outside and {i} inside, fly from the back of his hood like scarf tails, light and thin, streaming sideways in the wind. "),
    'T3': ('Short cape', f"A very short light cape, {o} outside and {i} inside, covers only his upper back and ends at the waist, thin cloth torn into ragged points, lifting in the wind. His legs and hips are completely uncovered by it. "),
    'T4': ('One side only', f"There is no cape. A single narrow strip of thin cloth, {o} outside and {i} inside, hangs from his left shoulder only, down to the knee, light and lifting in the wind. His right side is completely free. "),
    'T5': ('Coat tails only', f"There is no cape, no cloak and nothing on his shoulders. Below the belt the back of his coat is cut into four narrow loose tails, {o} outside and {i} inside, light and flaring out behind his legs. "),
}
for c, (name, cloak) in lighter().items(): P[c] = ('Lighter cloak', name, COLOR + BIGHEAD + light(cloak) + BLADES + LOW)
for c, (name, cloak) in lighter('bright red', 'bright yellow').items():
    P['K' + c] = ('Color key', name, KEY + BIGHEAD + light(cloak, 'bright red', 'pure white', 'bright blue', 'bright green') + BLADES.replace('dagger with', 'purple dagger with') + LOW)

SAME = {'L2': 'B1', 'O1': 'B1'}   # these are the base drawing again

def main():
    out, seeds = sys.argv[1], [int(s) for s in sys.argv[2].split(',')]; os.makedirs(out, exist_ok=True)
    for s in seeds:
        for n in sys.argv[3:] or [p for p in P if p not in SAME]:
            f = os.path.join(out, f'{n}_{s}.png')
            if os.path.exists(f): continue
            t = time.time(); png = ask(prompt(n), s); open(f, 'wb').write(png); print(n, s, round(time.time() - t, 1), 's', flush=True)

if __name__ == '__main__': main()
