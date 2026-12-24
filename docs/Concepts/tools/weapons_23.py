"""Weapon 01: twelve pairs of opposites, one dark blade with red and one pale blade, each pair drawn alone by Krea 2. Same page, same ink, only the idea changes.

    ~/.local/share/sketch-model/serve.sh                       (in another terminal)
    PYTHONDONTWRITEBYTECODE=1 uv run -q python weapons_23.py out_dir seed[,seed] ["Weapon 3" ...]
"""
import os, sys, time
from sketch_round_03 import ask

LOOK = ('Weapon concept sketch for a dark Korean action comic, black ink and gray wash on an empty light gray page. Sleek, sharp and angular shapes, large areas of solid black, loose fast rough dry brush strokes, broken uneven lines, very little detail. '
        'Old and battered, chips in the edges. Cold and dangerous mood. No engraving, no symbols, no letters, no gems. The only color on the page is one deep blood red, and only on the black weapon. ')
VIEW = 'Exactly two weapons, side by side with a wide gap between them, both upright with the points up, seen flat from the side, both whole weapons in frame with empty space around them. The black one is on the left, the pale one is on the right. No hands, no people.'
W = {   # name, the main idea
 'Weapon 1': ('Thorn and ash', 'a pair of long curved daggers that are opposites. The left dagger is solid black with a red channel running down the middle of the blade, its back edge carries a row of a few big thorns, the tip hooks forward. The right dagger is pale bright steel with one dark groove, the same row of thorns on the back, the tip points up. Black wrapped handles, short hooked guards.'),
 'Weapon 2': ('Black and white twins', 'twin short swords with exactly the same simple shape and swapped colors, drawn small so the whole sword fits from the tip to the end of the handle. Each is a long curved single-edged blade that gets wider towards the tip and then ends in a sharp slanted point, with a long wrapped handle and a small square guard. The left one is solid black with a broad blood red cutting edge. The right one is plain white with a black cutting edge.'),
 'Weapon 3': ('Demon blades', 'two savage demon daggers with long hooked blades and big curved horns as guards. The left one is slim, solid black at the bottom, and its long blade turns completely deep red. The right one is wider, pale like bone, with overlapping bone plates around the guard and a broad hooked pale blade.'),
 'Weapon 4': ('His knife, the king\'s tooth', 'two weapons that do not belong together. The right one is a plain long thief\'s knife of pale steel, slim, simple and worn, with a black wrapped handle. The left one is one long jagged black iron spike broken off a giant king\'s crown, crooked and faceted like black glass, with glowing red cracks in it, a piece of the curved crown band still hangs on the bottom, and dirty cloth is wrapped around it as a handle.'),
 'Weapon 5': ('One sword, split in half', 'one single wide straight royal longsword, standing upright in the middle of the page. A straight crack runs down the exact middle of the whole sword from the tip through the guard and the handle to the pommel. The left half of the sword is solid black, the right half of the sword is pale steel. The blade is very wide and plain, the cross guard is short and heavy, the handle is long.'),
 'Weapon 6': ('Claw and fang', 'one giant claw and one giant tooth torn from a dead beast, used as daggers. No metal, no blade, no guard. The left one is a long black hooked bird claw, thick and round, glossy, deep red at the root. The right one is a very long pale ivory saber tooth, thick and round like a tusk, smooth, slightly curved, with a dark cracked root. Rough dark rags are wrapped around the bottom of each one as a grip.'),
 'Weapon 7': ('Forked blades', 'two two-pronged daggers with exactly the same shape and swapped colors. Both weapons are forks: each blade splits near the guard into two long sharp parallel prongs like a tuning fork or the open jaws of a snake, with a deep empty gap between the prongs that is open at the top. The left one is solid black and the inner edges of its gap are blood red. The right one is pale white steel and the inner edges of its gap are black. Long black wrapped handles.'),
 'Weapon 8': ('Snapped banner spear', 'one war banner spear that was snapped in the middle, now used as two short spears. Each has a long slim leaf-shaped blade on a short thick black wooden pole, the bottom of the pole ends in jagged broken splinters. The left blade is solid black and a torn red rag is tied below it. The right blade is pale steel and a torn gray rag is tied below it.'),
 'Weapon 9': ('Heavy and light', 'two swords with opposite weight, drawn small so both are visible from the tip to the end of the handle. The left one is a huge wide heavy solid black slab of iron with one thick blood red cutting edge, cut off at a steep slant at the top so it ends in one sharp corner, with a short black wrapped handle at the bottom. The right one is an extremely thin straight pale needle sword of the same length with a tiny round guard and a black wrapped handle.'),
 'Weapon 10': ('Two half moons', 'two big crescent moon blades that would make one full circle together. Each is one large slim crescent with two sharp points, held in the middle by a short black wrapped grip bar on the inner side. The left crescent is solid black with a red inner edge and its back bulges to the left. The right crescent is pale steel and its back bulges to the right.'),
 'Weapon 11': ('Chained together', 'two long slim curved daggers with an iron ring at the very bottom of each handle. Points up, handles down. The left dagger is solid black with a broad blood red cutting edge. The right dagger is plain pale steel. Black wrapped handles, tiny guards.'),
 'Weapon 12': ('A knife and a stolen blade', 'one real knife and one lightning bolt with a handle. The right one is a plain long slim thief knife of pale steel with gray shading and a black wrapped handle. The left one is an old black wrapped sword handle with a black guard, and instead of a blade a long wild zigzag bolt of blood red lightning grows out of it, wide at the bottom, crooked, with sharp corners, small side branches and a forked tip, painted with thick rough black ink edges.'),
}
ONE = 'Exactly one sword, upright with the point up, seen flat from the side, the whole sword in frame with empty space around it. No hands, no people.'
def prompt(n): return 'The main idea: ' + W[n][1] + ' ' + LOOK + (ONE if n == 'Weapon 5' else VIEW)

if __name__ == '__main__':
    out, seeds = sys.argv[1], sys.argv[2].split(','); os.makedirs(out, exist_ok=True)
    for s in seeds:
        for n in sys.argv[3:] or W:
            f = os.path.join(out, f'{n} s{s}.png')
            if os.path.exists(f): continue
            t = time.time(); png = ask(prompt(n), int(s), 832, 832); open(f, 'wb').write(png); print(n, s, round(time.time() - t, 1), 's', flush=True)
