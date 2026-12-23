"""Player 04: P39's hood on a serious adult body, one strange idea each. Same model as round 03.

Start Krea 2 first with ~/.local/share/sketch-model/serve.sh, then:
    uv run -q --with pillow python sketch_round_04.py out_dir seed[,seed] [P41 P42 ...] [look=A|B|C]
"""
import sys, os, time
from sketch_round_03 import ask

LOOKS = {
 'A': ("Rough early concept sketch for a serious, dark fantasy action game. Painted fast with a wide dry brush in black and a few grays on an empty light gray page. Loose edges and visible brush strokes, big simple dark masses, very little detail. Grim mood, not cute, not a cartoon. ",
       "One full-body adult man with realistic proportions, more than seven heads tall, small head, long legs, narrow waist, lean and athletic. "),
 'B': ("Character design sketch for a dark Korean action comic, black ink and gray wash on an empty light gray page. Sleek, sharp and angular shapes, large areas of solid black, a few quick brush strokes, very little detail. Cold and dangerous mood, not cute. ",
       "One full-body young man, a quick and dangerous thief, lean and wiry, seven heads tall, small head, long legs, light on his feet. No plate armour. "),
 'C': ("Loose silhouette study by a concept artist for a dark fantasy action game. Mostly one solid black shape with only a few mid-gray and light-gray brush strokes describing the light, on an empty light gray page. Sharp, elegant, slightly exaggerated shapes. Unfinished, almost no detail. Menacing mood, not cute. ",
       "One full-body adult man, lean, about six and a half heads tall, small head, long limbs. "),
}
HOOD = "He wears a deep heavy cloth hood with a soft folded peak, hanging low over his brow, and a short layered cape on the shoulders. "
HAIR = "Long uneven black hair falls out of the front of the hood. "
END = "In each hand he holds one big heavy dagger with a very wide blade, as long as his forearm and hand together. Dynamic pose, three-quarter view from slightly above. Strong unusual silhouette, empty background, no text."

P = {
 # P39's hood with P30's hair, four hairstyles, no mask
 'P41': ('Hood and hair', 'Long strands', "Loose dark tunic, bare forearms, wrapped shins. Two long straight strands of black hair fall out of the front of the hood past his chest, framing a narrow face, his eyes hidden in the shadow of the hood. Standing tired, shoulders dropped, blades hanging low."),
 'P42': ('Hood and hair', 'Wild mane', "Loose dark tunic, bare forearms, wrapped shins. A huge wild mane of thick black hair bursts out of the front and sides of the hood in long sharp spikes, pushing the hood back, one eye visible between the strands. Low wide fighting stance."),
 'P43': ('Hood and hair', 'One braid', "Loose dark tunic, bare forearms, wrapped shins. One very long thick black braid comes out of the hood at one side and whips around him like a tail, short cut strands over his forehead, sharp calm bare face. Turning on one foot."),
 'P44': ('Hood and hair', 'Pale sweep', "Loose dark tunic, bare forearms, wrapped shins. Long silver white hair sweeps out of one side of the dark hood across half of his face and flies sideways in the wind, one cold eye visible. Walking forward calmly."),
 # taken from the kings
 'P45': ('Stolen from kings', 'Crown thorns', "The main idea: a king's crown has exploded through his hood. Huge jagged black crown spikes, each one as long as his arm, stick out of the hood in every direction like broken antlers, making a wide spiky black shape around his head. Under the spikes, a gray cloth hood with uneven black hair falling out of the front, face in shadow. Long narrow dark coat split open at the front. Head bowed, two big wide daggers crossed low in front of him.", 'first'),
 'P46': ('Stolen from kings', "King's hand", 'The main idea: his right arm is buried in a gigantic iron gauntlet stolen from a giant king. The gauntlet is as big as his whole body, its huge metal fist rests on the ground beside him. The rest of him is a slim young man leaning against its weight, with a gray cloth hood with uneven black hair falling out of the front, face in shadow, sleeveless vest, wide sash and loose trousers. His other thin hand holds one big wide dagger.', 'first'),
 'P47': ('Stolen from kings', 'Banner cloak', HAIR + "Light wrapped cloth on the body, bare legs below the knee. His cloak is sewn together from the torn war banners of conquered kingdoms, very long ragged strips with big faded emblems stream far behind him. Face in shadow. Sprinting forward."),
 'P48': ('Stolen from kings', 'Fanged hood', 'The main idea: a human thief wearing a dead beast as a hood, like a hunter in a wolf pelt. His own pale human face, chin and mouth are clearly visible below, between the long white upper fangs of an empty beast head that rests on top of his head like a hat. The beast head has two pointed ears and empty eye holes. Uneven black hair falls out beside his face. The flat empty fur skin hangs from his shoulders like a short cape. Pale bare human arms and chest, loose dark trousers, bare feet. Low fighting stance, a big wide dagger in each hand.', 'first'),
 # what the Pit did to him
 'P49': ('What the Pit did', 'Black arms', 'The main idea: both of his arms are monstrous. They are solid black, far too long, hanging down to his ankles, with huge clawed hands, like the arms of a demon grown onto a pale slim man. Jagged black streaks climb from the arms over his white bare chest and neck. Everything else on him is pale: white skin, torn pale robe tied at the waist, pale gray cloth hood with uneven black hair falling out of the front, face in shadow. Hunched forward, a big wide dagger in each clawed hand.', 'first'),
 'P50': ('What the Pit did', 'Lightning face', 'The main idea: his hood is empty. There is no face inside, only solid black, split by one thick jagged pure white lightning bolt that runs from the top of the hood down through his neck and chest to his waist, like a glowing crack in black glass. Thin white cracks run down both arms into the daggers. Gray cloth hood with long black hair falling out of it, very long straight black robe like a priest. Standing still, head tilted, a big wide dagger in each hand.', 'first'),
 'P51': ('What the Pit did', 'Second shadow', HAIR + "Short light jacket, wide pleated trousers. A huge black shadow with its own horned head and two long arms rises out of his back and bends over him, copying his pose. He is small and pale in front of it. Face in shadow. Low fighting stance."),
 'P52': ('What the Pit did', 'Broken chains', 'The main idea: an escaped prisoner whirling his broken chains. Heavy black chains with big thick links, much longer than his body, fly out from both wrists and from a thick iron collar on his neck in wide curves all around him. A big wide dagger hangs at the end of each wrist chain. He is slim, with a scarred bare chest, torn trousers and bare feet, and a gray cloth hood with uneven black hair falling out of the front, face in shadow. Spinning on one foot.', 'first'),
}

def prompt(n, look):
    # the strangest ideas go first and skip the shared hood text, which otherwise drowns them out
    if P[n][3:]: return LOOKS[look][0] + 'One full-body character. ' + P[n][2] + ' Lean young man, seven heads tall, small head, long legs. Three-quarter view from slightly above, empty background, no text.'
    return LOOKS[look][0] + LOOKS[look][1] + HOOD + P[n][2] + ' ' + END

# the try that went on the sheet; everything else is seed 1
PICK = {'P45': 3, 'P46': 2, 'P48': 5, 'P49': 3, 'P50': 3, 'P52': 3}

if __name__ == '__main__':
    out, seeds = sys.argv[1], [int(s) for s in sys.argv[2].split(',')]; os.makedirs(out, exist_ok=True)
    look = next((a[5:] for a in sys.argv[3:] if a.startswith('look=')), 'B')
    for n in [a for a in sys.argv[3:] if not a.startswith('look=')] or P:
        for s in seeds:
            f = os.path.join(out, f'{n}{look}_{s}.png')
            if os.path.exists(f): continue
            t = time.time(); png = ask(prompt(n, look), s); open(f, 'wb').write(png); print(n, look, s, round(time.time() - t, 1), 's', flush=True)
