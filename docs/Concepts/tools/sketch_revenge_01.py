"""Revenge 01: the hood comes off and lightning takes over. Same model as rounds 03 and 04.

Start Krea 2 first with ~/.local/share/sketch-model/serve.sh, then:
    uv run -q --with pillow python sketch_revenge_01.py out_dir seed[,seed] [V1 V2 ...]
"""
import sys, os, time
from sketch_round_03 import ask

LOOK = ("Character sketch from a dark Korean action manhwa, black ink and gray wash, sleek, elegant, sharp angular shapes, long slender adult body, loose brush strokes, cold and dangerous mood. Plain empty very dark gray background with no scenery. Blazing, glowing white lightning is the only light and it traces a bright rim around the black figure. ")
WHO = ("The figure is a lean young thief with a wild mane of spiky black hair, a gray hood fallen down behind his neck, a short torn gray cape, plain tight black clothes and a big wide dagger in each hand. ")
END = "One single full-body character, small head, long legs, seen from slightly above, whole body in frame with space around it, no text."

P = {
 'V1': ('Revenge', 'Storm eyes', "A man whose eyes are two solid glowing white slits without pupils. Long bright streaks of white lightning pour out of both eyes like burning tears blown sideways by wind, far past his head. His face is black shadow except for the glowing eyes. A few thin sparks on his blades. Standing calm and threatening, head lowered. "),
 'V2': ('Revenge', 'Full burst', "A man bursting with electricity: thick glowing white lightning bolts wrap tightly around his arms, legs, chest and blades, touching his body everywhere and strike down from his feet. His eyes are solid glowing white with lightning streaming from them. His hair is blown straight up. Low wide stance, knees bent, about to launch. "),
 'V3': ('Revenge', 'Cracked skin', "A man cracking open with light: his black body is covered in a web of thick glowing white cracks, like broken black glass with lightning inside, over his face, neck, chest, arms and legs. His eyes are solid glowing white. Bright sparks rise from the cracks. Arms spread low, tense. "),
 'V4': ('Revenge', 'Shadow and storm', "Eight huge black tentacles of living shadow explode out of a man's back and whip through the air all around him, much longer than his body, with glowing white lightning crawling along each one. His eyes are solid glowing white with lightning streaming from them. Hunched forward like a predator. "),
 'V5': ('Revenge', 'Storm crown', "A huge crown made of glowing white lightning blazes above a man's head, its jagged bolts shooting high upward like spikes. His eyes are solid glowing white with lightning streaming from them. Lightning runs from the crown down over his shoulders and arms to his blades. Standing upright and proud. "),
 'V6': ('Revenge', 'Hood tears off', "A man dashing forward very low, as fast as lightning. His eyes are two long glowing white streaks, and a huge jagged trail of glowing white lightning follows his whole body across the picture. His hood is ripping backwards off his head in the wind, blades held behind him. "),
}

if __name__ == '__main__':
    out, seeds = sys.argv[1], [int(s) for s in sys.argv[2].split(',')]; os.makedirs(out, exist_ok=True)
    for s in seeds:
        for n in sys.argv[3:] or P:
            f = os.path.join(out, f'{n}_{s}.png')
            if os.path.exists(f): continue
            t = time.time(); png = ask(LOOK + P[n][2] + WHO + END, s); open(f, 'wb').write(png); print(n, s, round(time.time() - t, 1), 's', flush=True)
