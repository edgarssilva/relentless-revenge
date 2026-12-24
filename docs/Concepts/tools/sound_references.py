"""Sound references: fetches short clips on this machine only and builds the board and its note.

python3 sound_references.py           board and note
python3 sound_references.py --fetch   also downloads the clips again (needs yt-dlp and ffmpeg)

Clips are 7 seconds of the official Steam trailers. Shattered Pixel Dungeon's sounds come from its open
source repository (GPL-3.0). Both go into Media/References, which git ignores.
"""
import json
import subprocess
import sys
import tempfile
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

DOCS = Path(__file__).resolve().parents[2]
MEDIA = DOCS / "Media/References/Sound"
RAW = "https://raw.githubusercontent.com/00-Evan/shattered-pixel-dungeon/master/core/src/main/assets/sounds/"
SOUNDS = {"hit": "Hit", "hit_slash": "Slash", "hit_stab": "Stab", "hit_strong": "Strong hit", "miss": "Miss",
          "bones": "Bones", "item": "Pick up", "levelup": "Level up"}
EXTRA = ("hit_crush", "dewdrop", "gold", "lightning")

TURNER = "[Joonas Turner on his sources](https://steamcommunity.com/app/242680/discussions/0/615086038680148561)"
NONE = "No interview about its sound effects found."

# group, color, [(game, steam app, trailer, second, what is known, listen for, take)]
GROUPS = [
    ("Real things, made rough", "1", [
        ("Nuclear Throne", 242680, 256658760, 9,
         "Mostly recorded objects and the maker's own voice. A cymbal shaken by a hair trimmer, a gurgling sink, a stapler. "
         "Then a lo-fi effect on top. " + TURNER,
         "Every gun is loud, short and dirty, and still easy to name.",
         "Start from a real thing, then make it rough. Never start from a clean computer sound."),
        ("Hyper Light Drifter", 257850, 256661723, 69,
         "\"Every single sound is made of multiple things playing at the same time\", up to 20. Recorded on a 1950s wire "
         "recorder, some of it bit-crushed. \"Grounded a little bit in reality and then stylised out from there.\" "
         "[Talk summary](https://www.thumbsticks.com/gdc-17-creating-disturbing-soundscapes-of-hyper-light-drifter/)",
         "Closest to us: a cloaked man, a blade and a dash, seen from above.",
         "Layers, like you asked. Then one rough treatment over all of them, so they sound like one world."),
        ("Enter the Gungeon", 311690, 256747259, 36,
         "One person, Erica Hampson, made all the effects. Nothing on how. [Interview](https://gameranx.com/?p=48447)",
         "How his own shots stay clear while the room is full of bullets.",
         "One hand over all sounds. Ours all go through the same last step."),
        ("Bleed 2", None, None, 0,
         "The jump shouts HU, the sword YAH, a hit NAH, so a combo becomes HUYAHNAH. Most sounds get quieter for a split "
         "second when something big happens. Different steps on carpet, metal and brick. "
         "[Part 1](https://bootdiskrevolution.com/NEW_BLOG/?p=1353) · [Part 2](https://bootdiskrevolution.com/NEW_BLOG/?p=1363)",
         "", "A combo is one small rhythm, not three separate sounds. Tired breath could play that part for him."),
    ]),
    ("Blades", "2", [
        ("Dead Cells", 588650, 256755089, 44,
         "The composer also made the effects, and names Diablo 2 as a big inspiration. "
         "[Interview](https://daily.bandcamp.com/high-scores-yoann-laulan-interview)",
         "Whether you can tell weapons apart with your eyes closed.",
         "Each weapon has its own voice. Our two blades should too."),
        ("Katana ZERO", 460950, 256748374, 53, NONE,
         "Is the slash a woosh, a ring, or both? How long does it last after the cut?",
         "Try: keep the cut dry and let the kill be the long part."),
        ("Blasphemous", 774361, 256761817, 57,
         "Its makers call the second game's sound atmospheric, next to a purely arcade-like Ragebound. "
         "[Their blog](https://www.audiokinetic.com/en/blog/ninja-gaiden-ragebound)",
         "How much echo the big rooms put on the sword.",
         "The heavy, serious end of pixel art. Good for bosses, too slow for a crowd."),
        ("Ninja Gaiden Ragebound", None, None, 0,
         "Blade hits got the most care. Sounds start on exact animation frames. Own recordings mixed with sound libraries. "
         "Moves away from 8-bit on purpose. [Their blog](https://www.audiokinetic.com/en/blog/ninja-gaiden-ragebound), "
         "read only in search results",
         "", "Same goal as ours: arcade feeling, not 8-bit. Tie every sound to a drawing frame."),
        ("Skul", 1147560, 256818846, 72, NONE,
         "Does his sound change completely when he swaps heads?",
         "Try: a stolen power brings its own sound, so you hear what he took."),
        ("Children of Morta", 330020, 256878941, 23, NONE,
         "How soft the hits are under the music when many enemies are close.",
         "Your art reference. Compare it with Hyper Light: warm against cold."),
    ]),
    ("Few sounds, very clear", "4", [
        ("Downwell", 360740, 256657199, 50, NONE,
         "Three colors on screen. Is the sound just as limited?",
         "Limits make a style. Pick a small set of sounds and use them everywhere."),
        ("Celeste", 504230, 256706951, 56,
         "Voices started as simple synth sounds shaped to the character's mood. The makers published the whole sound "
         "project with notes. [Voices](https://threadreaderapp.com/thread/1416483583053602816.html) · "
         "[Sound project](https://fmod.com/docs/studio/appendix-a-celeste.html)",
         "The dash: a crack at the start, then air.",
         "Simple computer sounds can carry feeling. Good for pickups and menus."),
        ("Crypt of the NecroDancer", 247080, 256659755, 15,
         "Effects by Power Up Audio, the same studio as Celeste. Everything happens on the beat.",
         "How hits and music never fight each other.",
         "When there is music, tune hits to its notes."),
        ("Sea of Stars", None, None, 0,
         "\"Retro aesthetics with modern design\", for sound too. They choose limits because it focuses the game, not because "
         "an old console had them. [Their blog](https://www.audiokinetic.com/fr/blog/sea-of-stars-modern-tools-for-retro-aesthetics), "
         "read only in search results",
         "", "Choose two or three limits and never break them."),
        ("Super Nintendo", None, None, 0,
         "Played small recordings, not beeps. The chip rounds off the high tones and hides the noise of its compressed samples. "
         "[How it works](https://snes.nesdev.org/wiki/BRR_samples)",
         "", "This is \"pixel arty but not 8 bitty\" as a machine: real sounds, made small. Pixel 2 copies it."),
    ]),
    ("Crowds", "5", [
        ("Vampire Survivors", 1794680, 256911886, 47,
         "The chest opening was built around one catchy sound. A player noticed that only a few effects play at once. "
         "[On the chest](https://www.thexboxhub.com/the-treasure-chest-trick-behind-vampire-survivors/) · [Player comment](https://itch.io/post/6856787)",
         "With hundreds of enemies, which sound still gets through?",
         "Limit how many play at once. Save the big sound for the reward."),
        ("Brotato", 1942280, 256954513, 14, NONE,
         "Tiny hits, very often. Do they get tiring?",
         "The more often a sound plays, the smaller it should be."),
        ("Risk of Rain Returns", 1337520, 256980660, 75,
         NONE + " In the second game, a flying enemy is a cymbal pulled with a viola bow. "
         "[Interview](https://thenerdstash.com/thunder-in-the-rain-nick-kallman-on-the-sound-design-in-risk-of-rain-2/), read only in search results",
         "How the fight sounds at the start of a run and at the end.",
         "Sounds may grow during a run, with every stolen power."),
    ]),
    ("The world answers", "6", [
        ("Dome Keeper", 1637320, 256907984, 54,
         "Many small recordings from the maker's home, stacked and changed a little every time. For monsters \"each sound "
         "doesn't matter as much as how many, how often, and how far away\". "
         "[Interview](https://www.gamedeveloper.com/business/how-dome-keeper-focuses-on-systems-that-feed-into-one-another)",
         "The quiet before a wave.",
         "Small everyday sounds, never twice the same. Danger is heard before it is seen."),
        ("Noita", 881100, 256804553, 60, NONE,
         "Can you hear what something is made of?",
         "The aftermath belongs to the material: shell, spores, stone, water."),
        ("Loop Hero", 1282730, 256821038, 26,
         "A reviewer describes \"scraping slashes\" and a skeleton that sounds like it needs oil. "
         "[Review](https://www.pcgamer.com/uk/loop-hero-review)",
         "How much a tiny fight on screen gets from its sound.",
         "Sound can draw what the pixels leave out."),
        ("Wizard of Legend", 445980, 256716903, 5,
         "The first rule for every spell was that it feels good to use. "
         "[On the spells](https://gamedeveloper.com/design/designing-i-wizard-of-legend-i-s-fighting-game-inspired-spell-combos)",
         "Your other art reference. Fast combos of dash and spell.",
         "The dash is heard all the time. It has to be the nicest small sound in the game."),
    ]),
]

TAKE = """# Take from this

1. **Short.** The hits in S1 are over in 0.15 to 0.4 s
2. **In the middle.** They sit around 1000 Hz. Ours sat around 170, like a film
3. **A little bass, not a lot**
4. **Real first, rough after.** Not clean computer beeps
5. **One treatment over everything**, like one palette
6. **Layers**, but small ones
7. **Often heard means small.** Big sounds only for kills, bosses and Revenge
8. **Pickups are notes, hits are noise**
9. **The combo is a rhythm**

Not a rule for our game yet. You decide in [[Sound 03]]."""


def fetch(job):
    game, app, trailer, second = job
    with urllib.request.urlopen(f"https://store.steampowered.com/api/appdetails?appids={app}&l=english", timeout=20) as page:
        movies = json.load(page)[str(app)]["data"]["movies"]
    link = next(m for m in movies if m["id"] == trailer)["hls_h264"]
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run(["yt-dlp", "-q", "--no-warnings", "-f", "bv*[height<=720]+ba/b[height<=720]/b", "--merge-output-format",
                        "mp4", "-o", f"{tmp}/a.%(ext)s", link], check=True, timeout=110)
        subprocess.run(["ffmpeg", "-nostdin", "-v", "error", "-y", "-ss", str(second), "-t", "7", "-i", f"{tmp}/a.mp4", "-vf",
                        "scale=-2:480", "-c:v", "libx264", "-preset", "veryfast", "-crf", "23", "-c:a", "aac", "-b:a", "160k",
                        "-movflags", "+faststart", MEDIA / f"{game}.mp4"], check=True, timeout=60)


def fetch_all():
    (MEDIA / "Shattered").mkdir(parents=True, exist_ok=True)
    for name in (*SOUNDS, *EXTRA):
        urllib.request.urlretrieve(f"{RAW}{name}.mp3", MEDIA / f"Shattered/{name}.mp3")
    jobs = [(g, app, trailer, second) for _, _, games in GROUPS for g, app, trailer, second, *_ in games if app]
    with ThreadPoolExecutor(5) as pool:
        list(pool.map(fetch, jobs))


WIDE, FILM, WORDS, GAP = 520, 300, 400, 30


def board():
    nodes = []

    def add(kind, x, y, w, h, **more):
        nodes.append({"id": f"5000{len(nodes):012x}", "type": kind, "x": x, "y": y, "width": w, "height": h, **more})

    add("text", 0, -330, 1070, 270, text="# How pixel games sound\n\n22 games and one old console. **Clips are trailers, so music plays "
        "over the effects.** The clean sounds are in the first row.\n\nHow to answer: name a code and a part, for example "
        "*\"the hit from S5\"* or *\"not S9\"*.\n\n[[00 Start here|Home]] · [[Sound references|The same as a list]] · [[Sound 03|Our four tries]]")
    y, code = 0, 1
    # Shattered Pixel Dungeon: real, clean sounds, first.
    width = 6 * (WIDE + GAP) + GAP
    add("group", 0, y, width, 480, color="3", label="Clean sounds from a real pixel roguelike")
    add("text", GAP, y + 50, WIDE, 400, text="## S1 · Shattered Pixel Dungeon\n\nOpen source, so its sounds are here without music.\n\n"
        "**Known** · slash, stab and crush each have their own hit, plus an extra one for surprise attacks. "
        "[Maker's post](https://shatteredpixel.com/blog/coming-soon-to-shattered-new-sights-and-sounds.html), read only in search results\n\n"
        "**Measured** · hits last 0.15 to 0.4 s. A pickup is one clean note.\n\n**Take** · how short it all is.")
    for i, (file, label) in enumerate(SOUNDS.items()):
        x = GAP + (WIDE + GAP) * (1 + i % 4)
        top = y + 50 + (i // 4) * 200
        add("text", x, top, WIDE, 60, text=f"**{label}**")
        add("file", x, top + 65, WIDE, 100, file=f"Media/References/Sound/Shattered/{file}.mp3")
    y += 540
    # Ours next to it.
    add("group", 0, y, width, 640, color="4", label="Our attack, before and four tries")
    ours = [("Before", "Media/Sound 02/3 Everything.mp4", "Sound 02. Long and deep, like a film"),
            ("Pixel 1", "Media/Sound 03/Pixel 1.mp4", "Short and bright. No other treatment"),
            ("Pixel 2", "Media/Sound 03/Pixel 2.mp4", "Small samples and a short echo, like a Super Nintendo"),
            ("Pixel 3", "Media/Sound 03/Pixel 3.mp4", "Pushed and crushed, like Nuclear Throne"),
            ("Pixel 4", "Media/Sound 03/Pixel 4.mp4", "Little notes and grainy noise. Each combo hit is higher")]
    for i, (name, file, words) in enumerate(ours):
        x = GAP + (WIDE + GAP) * i
        add("file", x, y + 50, WIDE, 370, file=file)
        add("text", x, y + 435, WIDE, 160, text=f"## {name}\n\n{words}")
    y += 700
    for title, color, games in GROUPS:
        height = FILM + WORDS + 110
        add("group", 0, y, len(games) * (WIDE + GAP) + GAP, height, color=color, label=title)
        for i, (game, app, _, _, known, listen, take) in enumerate(games):
            code += 1
            x = GAP + (WIDE + GAP) * i
            words = f"## S{code} · {game}\n\n**Known** · {known}\n\n"
            words += f"**Listen for** · {listen}\n\n" if listen else ""
            words += f"**Take** · {take}"
            if app:
                add("file", x, y + 50, WIDE, FILM, file=f"Media/References/Sound/{game}.mp4")
                add("text", x, y + FILM + 65, WIDE, WORDS, text=words)
            else:
                add("text", x, y + 50, WIDE, FILM + WORDS + 15, text=words)
        y += height + 60
    add("text", width + 80, 0, 640, 1180, color="4", text=TAKE)
    (DOCS / "Boards/Sound references.canvas").write_text(json.dumps({"nodes": nodes, "edges": []}, indent=1, ensure_ascii=False) + "\n")
    print(len(nodes), "cards,", code, "references")


def note():
    rows = ["| **S1** Shattered Pixel Dungeon | Clean sounds. Hits last 0.15 to 0.4 s, a pickup is one clean note | How short it all is |"]
    code, parts = 1, []
    for title, _, games in GROUPS:
        parts.append(f"## {title}\n\n| | Known | Take |\n| --- | --- | --- |")
        for game, _, _, _, known, _, take in games:
            code += 1
            parts[-1] += f"\n| **S{code}** {game} | {known} | {take} |"
    (DOCS / "Concepts/Sound references.md").write_text(f"""[[00 Start here|Home]]  /  [[Sound references.canvas|Board]]  /  [[Sound 03|Open round]]  /  [[Sound direction]]    #reference

# Sound references

**23 December 2026** · {code} references for how pixel games sound. The [[Sound references.canvas|board]] has the same list with clips you can play.

**How to use it** · Name a code and a part, for example *"the hit from S5"*.

**Good to know**

- The clips are 7 seconds from official trailers, so music plays over the effects. Only S1 has clean sounds.
- I can't hear them. **Known** comes from the makers or from reviews, with a link. Where nobody has written about a game's effects, it says so, and the board asks you what to listen for.
- The clips belong to their makers. They stay on this computer and git ignores them. They are to learn from, never to use in the game.

## Clean sounds

| | Known | Take |
| --- | --- | --- |
{rows[0]}

""" + "\n\n".join(parts) + "\n\n[[Making sounds]] · [[Sound list]] · `sound_references.py` in `Concepts/tools` fetches the clips again\n")


if __name__ == "__main__":
    if "--fetch" in sys.argv:
        fetch_all()
    board()
    note()
