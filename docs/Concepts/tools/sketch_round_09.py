"""Hood 01 and Revenge 02: the liked U1 drawing with a ripped, looser hood, and Revenge drawn with its effects.

    uv run -q --with pillow python sketch_round_09.py out_dir seed[,seed] [Q1 W1 ...]
"""
import os, sys, time
from sketch_round_03 import ask
from sketch_round_07 import R, UPS, LOOKS

U1, FIRST, SOFT = R['U1'][2], UPS['U1'][1], 'He wears a deep heavy cloth hood with a soft folded peak, and a short layered cape on the shoulders.'
assert FIRST in U1 and SOFT in U1
SPIKES = "Long sharp spikes of his black hair rise out of the front of the hood and stand up taller than it."
def hood(idea, wears): return U1.replace(FIRST, idea + ' ' + SPIKES).replace(SOFT, wears)

P = {
 'Q1': ('Ripped hood', 'Frayed edge', hood("the whole front edge of his gray hood is ripped and frayed into small ragged points and loose hanging threads.", "He wears a loose soft old cloth hood with a ragged frayed edge, and a short torn cape on the shoulders.")),
 'Q2': ('Ripped hood', 'Long strips', hood("the edge of his gray hood is ripped into long loose ragged strips of cloth that hang around his face and flutter backward in the wind.", "He wears a loose soft cloth hood torn into long strips at the edge, and a short torn cape on the shoulders.")),
 'Q3': ('Ripped hood', 'Too big, sliding back', hood("his gray hood is much too big for him, a loose baggy sagging old cloth with many soft folds, sliding back off his head, with a torn uneven edge.", "He wears a loose baggy oversized cloth hood with a torn uneven edge, and a short torn cape on the shoulders.")),
 'Q4': ('Ripped hood', 'Hair through the rips', hood("his gray hood is full of long rips and holes, and sharp spikes of his black hair stick out through the rips on top of the hood.", "He wears a loose soft cloth hood with long open rips on the top and a torn ragged edge, and a short torn cape on the shoulders.")),
 'Q5': ('Ripped hood', 'Torn tail', hood("the back of his loose gray hood ends in a very long ragged torn tail of cloth that streams far behind his head in the wind, ripped into points.", "He wears a loose soft cloth hood with a torn ragged edge and a long torn tail, and a short torn cape on the shoulders.")),
 'Q6': ('Ripped hood', 'Loose layers', hood("his gray hood is wrapped from many loose ragged layers of torn cloth, open wide at the front and hanging low around his neck, every edge ripped.", "He wears a loose wide cowl of torn ragged layers as a hood, and a short torn cape on the shoulders.")),
}
# Revenge. Same person and words; lightning replaces the banner's place as the first idea.
GLOW = "Glowing pale ice blue lightning is the only color in the drawing."
def storm(idea, wears, page='an empty very dark gray page'):
    t = U1.replace(FIRST, idea).replace(SOFT, wears).replace('an empty light gray page', page).replace('Face in shadow. The only color in the drawing is pale ice blue on the inside of the torn strips.', GLOW)
    return t
DOWN = "His ripped gray hood has fallen down behind his neck, and he wears a short torn cape on the shoulders. Short messy spiky black hair."
P |= {
 'W1': ('Revenge', 'Same spikes, hood blown off', storm("lightning bursts out of him. Both eyes are solid glowing pale blue and long streaks of lightning pour out of them sideways. Lightning bolts wrap around his arms, legs and blades. The same short spiky black hair stands straight up in sharp spikes.", DOWN)),
 'W2': ('Revenge', 'Hair turns to lightning', storm("his hair turns into lightning. Black spiky hair at the roots becomes long glowing pale blue jagged lightning bolts at the tips, shooting straight up into the air. His eyes are solid glowing pale blue with streaks of light.", DOWN)),
 'W3': ('Revenge', 'Hood burns off', storm("his ripped gray hood is tearing apart into flying burning scraps of cloth with glowing pale blue edges, blown backward off his head by lightning. His eyes are solid glowing pale blue with long streaks of light, sharp black hair spikes underneath.", "The ragged remains of a hood fly behind his neck, and he wears a short torn cape on the shoulders.")),
 'W4': ('Revenge', 'Hood stays, rips glow', storm("lightning breaks out through every rip in his torn gray hood. Glowing pale blue light and jagged lightning bolts shoot up out of the holes in the hood like a crown, and his two eyes glow pale blue in the black shadow under it with long streaks of light.", "He wears a loose soft cloth hood with long open rips and a torn ragged edge, and a short torn cape on the shoulders. Sharp spikes of black hair stick out of the front of the hood.")),
}

if __name__ == '__main__':
    out, seeds = sys.argv[1], [int(s) for s in sys.argv[2].split(',')]; os.makedirs(out, exist_ok=True)
    for s in seeds:
        for n in sys.argv[3:] or P:
            f = os.path.join(out, f'{n}_{s}.png')
            if os.path.exists(f): continue
            t = time.time(); png = ask(P[n][2], s); open(f, 'wb').write(png); print(n, s, round(time.time() - t, 1), 's', flush=True)
