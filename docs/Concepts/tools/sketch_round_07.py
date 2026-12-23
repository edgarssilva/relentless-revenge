"""Player 07: back to the ink look, with layers and a sharp outline. The sturdier body stays.

    uv run -q --with pillow python sketch_round_07.py out_dir seed[,seed] [S1 S2 ...]
"""
import os, sys, time
from sketch_round_03 import ask
from sketch_round_04 import LOOKS, HOOD, HAIR
from sketch_round_04 import P as ROUND4

INK = LOOKS['B'][0].replace('very little detail', 'rough torn edges, layered cloth')
ICE = "Only black, white and grays, plus one single accent of pale ice blue on the inside of the cloth. "
MAN = "He is a young man but a heavy, dangerous fighter: broad shoulders, thick strong arms and thighs, big hands, about five heads tall. A deep pointed cloth hood with a soft folded peak hangs low over his brow, messy white hair falls out of the front of it, his face is in shadow with only one cold eye visible. "
END = "In each hand he holds one big heavy dagger with a very wide blade, as long as his forearm and hand together. Dynamic low fighting pose, three-quarter view from slightly above, whole body in frame, strong unusual silhouette, empty background, no text."

P = {
 'S1': ('Back to the ink', 'Torn mantle', "The main idea: a short ragged gray cloth mantle is wrapped around his neck and swept over one shoulder, torn into long sharp points that trail away to one side. Under it a long black coat split open at the front, wrapped forearms, a wide sash with long loose ends and tall boots. "),
 'S2': ('Back to the ink', 'War banners', "The main idea: over one shoulder he wears three long ragged strips torn from the war banners of conquered kingdoms, each with one big faded emblem painted on it, streaming out behind him. The other shoulder is bare black cloth. Black wrapped jacket, wide sash with loose ends, loose trousers tucked into wrapped shins. "),
 'S3': ('Back to the ink', 'Stolen armour', "The main idea: he wears one stolen piece from every king he killed: one huge jagged black steel shoulder plate on his left shoulder, one clawed iron gauntlet on his right hand and a cracked iron crown hanging from his belt. A thin torn half cloak hangs from the other shoulder only. Long black coat split at the front, tall boots. "),
 'S4': ('Back to the ink', 'Crow coat', "The main idea: the back of his long black coat is torn into many long sharp ragged tails that fan out behind him like the feathers of a crow. A very tall stiff collar hides his mouth and nose. Short pointed cloth layers on the shoulders, wrapped forearms, wide sash, tall boots. "),
 'S5': ('Back to the ink', 'Lightning cracks', "The main idea: jagged thin glowing pale blue lightning cracks run through his black clothes, up both arms and into both blades, like cracks in black glass. A ragged gray cloth mantle with sharp torn points covers one shoulder. Long black coat split at the front, wide sash with loose ends, tall boots. "),
 'S6': ('Back to the ink', 'Rags of seven kingdoms', "The main idea: torn strips of cloth from seven different kingdoms are knotted tightly around his upper arms, chest, waist and thighs, some plain, some striped, some with a faded emblem, and all their long loose ends fly out behind him. No cloak. Under the strips fitted black clothes, bare strong forearms, wrapped shins. "),
}
# "I like the middle one" = P47. Same words as P47, only the body gets thicker and the pose changes.
def man(heads): return f"One full-body young man, a quick and dangerous thief with a sturdy strong build, {heads} heads tall, big hood and head, broad shoulders, thick arms and thighs, big hands and feet, light on his feet. No plate armour. "
CLOTH = ROUND4['P47'][2].replace(HAIR, '').replace(' Sprinting forward.', '').replace('stream far behind him', 'stream out behind him to one side')
HANDS = "In each hand he holds one big heavy dagger with a very wide blade, as long as his forearm and hand together. "
VIEW = " Three-quarter view from slightly above, whole body in frame, strong unusual silhouette, empty background, no text."
FIGHT, RUN, STAND = 'Low wide fighting stance, leaning forward, one knee bent.', 'Sprinting forward.', 'Standing still and calm, blades hanging low, the strips lifting a little in the wind.'
ICEIN = " The only color in the drawing is pale ice blue on the inside of the torn strips."
def p47(heads, pose, hair=HAIR, extra=''): return LOOKS['B'][0] + man(heads) + HOOD + hair + CLOTH + extra + ' ' + HANDS + pose + VIEW
WHITE = HAIR.replace('black hair', 'snow white hair')
R = {
 'R1': ('P47, thicker', 'Running', p47('four', RUN)),
 'R2': ('P47, thicker', 'Ready to fight', p47('four', FIGHT)),
 'R3': ('P47, thicker', 'Standing', p47('four', STAND)),
 'R4': ('P47, thicker', 'Shorter and thicker', p47('three', FIGHT)),
 'R5': ('P47, thicker', 'Ice blue inside', p47('four', FIGHT, extra=ICEIN)),
 'R6': ('P47, thicker', 'Ice blue, white hair', p47('four', FIGHT, WHITE, ICEIN)),
}
CHUNKY = man('two and a half').replace('a sturdy strong build', 'super deformed proportions and a sturdy strong build').replace('big hood and head', 'huge hood and big head, short thick legs')
R['R7'] = ('P47, thicker', 'Ice blue, running', p47('four', RUN, extra=ICEIN))
R['R8'] = ('P47, thicker', 'Ice blue, standing', p47('four', STAND, extra=ICEIN))
R['R9'] = ('P47, thicker', 'Ice blue, chunkier', p47('four', FIGHT, extra=ICEIN).replace(man('four'), CHUNKY))
# "The hair should somewhat poke out of the hood": R9 again, only the hair changes. Blades are pale now, black ones vanish in the game.
def hair(words): return R['R9'][2].replace(HAIR, words + ' ').replace('very wide blade', 'very wide pale steel blade').replace('with big faded emblems', 'one of them with a big faded picture of a simple broken crown,')   # left alone, it invents maze-like symbols
HAIRS = {
 'E1': ('Spiky fringe', "Short messy spikes of black hair poke out of the front of the hood, over his forehead and one eye."),
 'E2': ('Blown to one side', "A thick tuft of messy black hair pokes out of one side of the hood and blows sideways in the wind, a few strands across his face."),
 'E3': ('Wild on both sides', "Wild thick black hair bursts out of both sides of the hood in long sharp spikes, framing his face."),
 'E4': ('Spikes and long strands', "Messy black hair pokes out of the front of the hood in sharp spikes over his eyes, with longer uneven strands at both sides reaching his collar."),
 'E5': ('White spiky fringe', "Short messy spikes of snow white hair poke out of the front of the hood, over his forehead and one eye."),
}
for c, (name, words) in HAIRS.items(): R[c] = ('Hair poking out', name, hair(words))
# "Pointing up could be better": the hair rises above the hood. It has to come first in the words, or the model keeps combing it forward.
def up(idea):
    t = hair('').replace(LOOKS['B'][0], '').replace(' hanging low over his brow,', '')
    return LOOKS['B'][0] + 'The main idea: ' + idea + ' ' + t.replace('forearm and hand together.', 'forearm and hand together. Both blades are bright pale steel.')
UPS = {
 'U1': ('Hood up, spikes in front', "his spiky black hair shoots straight up. A row of long sharp black hair spikes rises from his forehead in front of the hood and stands up taller than the top of the hood, pointing at the sky."),
 'U2': ('Hood down, like a flame', "his black hair is swept up and back like a big black flame. It rises high from his forehead, over the front edge of his lowered hood, and its long sharp tips point up and backward into the wind, taller than the hood."),
 'U3': ('Hood half back', "his hood has slipped back and only covers the back half of his head, and his wild spiky black hair stands straight up on top, tall sharp spikes pointing at the sky like black flames, two short strands over his eyes."),
 'U4': ('Hood down, tall spikes', "the top of his hood is missing, ripped off, so the hood is only a tall ragged gray collar around the sides and back of his head. His long spiky black hair stands straight up out of the open top like a black flame, tall sharp spikes pointing at the sky."),
}
for c, (name, idea) in UPS.items(): R[c] = ('Hair pointing up', name, up(idea))

# color key: one loud color per part, for recolor_06.py
KEYED = (LOOKS['B'][0].replace('black ink and gray wash', 'black ink with flat bright color fills, every garment in its own different color').replace('large areas of solid black, ', '')
    + man('four') + "He wears a deep heavy bright red cloth hood with a soft folded peak, hanging low over his brow, and a short layered bright red cape on the shoulders. Long uneven pure white hair falls out of the front of the hood. "
    + "Bright blue wrapped jacket and bright blue loose trousers, a bright green sash with long loose ends, bright green wrappings on his forearms and on his shins, bright blue shoes. His cloak is sewn together from torn war banners, very long ragged strips, bright red outside and bright yellow inside, stream out behind him to one side. Pale face. "
    + HANDS.replace('dagger with', 'purple dagger with'))
R['RK1'] = ('Color key', 'Ready to fight', KEYED + FIGHT + VIEW)
R['RK2'] = ('Color key', 'Running', KEYED + RUN + VIEW)
def prompt(n):
    if n in R: return R[n][2]
    return INK + ICE + 'One single full-body character. ' + P[n][2] + MAN + END
PICK = {}

if __name__ == '__main__':
    out, seeds = sys.argv[1], [int(s) for s in sys.argv[2].split(',')]; os.makedirs(out, exist_ok=True)
    for s in seeds:
        for n in sys.argv[3:] or [*P, *(n for n in R if n[1] != 'K')]:
            f = os.path.join(out, f'{n}_{s}.png')
            if os.path.exists(f): continue
            t = time.time(); png = ask(prompt(n), s); open(f, 'wb').write(png); print(n, s, round(time.time() - t, 1), 's', flush=True)
