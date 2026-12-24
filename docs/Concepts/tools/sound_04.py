"""Sound 04: the layered attack from real recordings, made rough by overdriving them.

python3 sound_04.py <folder with frames and events.txt>
Uses the short cuts in docs/Media/Sound 04/Recordings (all CC0, free for everyone).
python3 sound_04.py --cut <folder with the downloaded packs> makes those cuts again.
"""
import subprocess
import sys
from pathlib import Path

import numpy as np

import sound_01 as s
import sound_02 as layers
from sound_01 import RATE, level, mix

OUT = s.DOCS / "Media/Sound 04"
TAKES = OUT / "Recordings"
OGA = "https://opengameart.org/content/"
FREE = "https://freesound.org/s/"

# name: (file in the packs, start, length, page)
CUTS = {
    "stick 1": ("bamboo/swosh-22.flac", 0, 0.32, OGA + "swish-bamboo-stick-weapon-swhoshes"),
    "stick 2": ("bamboo/swosh-26.flac", 0, 0.40, OGA + "swish-bamboo-stick-weapon-swhoshes"),
    "stick 3": ("bamboo/swosh-15.flac", 0, 0.40, OGA + "swish-bamboo-stick-weapon-swhoshes"),
    "flannel 1": ("freesound/719004.mp3", 1.22, 0.24, FREE + "719004"),
    "flannel 2": ("freesound/719004.mp3", 1.72, 0.28, FREE + "719004"),
    "flannel 3": ("freesound/719004.mp3", 0.70, 0.22, FREE + "719004"),
    "cloth 1": ("freesound/133440.mp3", 2.26, 0.58, FREE + "133440"),
    "cloth 2": ("freesound/591526.mp3", 1.86, 0.28, FREE + "591526"),
    "scrape 1": ("vehicle/sfx/sword-table-leg-scrape-02.wav", 0.04, 0.60, OGA + "fantasy-weapons-and-apparel-sfx-library"),
    "scrape 2": ("vehicle/sfx/sword-table-leg-scrape-03.wav", 0.04, 0.60, OGA + "fantasy-weapons-and-apparel-sfx-library"),
    "scrape 3": ("vehicle/sfx/sword-table-leg-scrape-04.wav", 0.04, 0.60, OGA + "fantasy-weapons-and-apparel-sfx-library"),
    "leather": ("vehicle/sfx/quiver-leather-squeeze-05.wav", 0.10, 0.32, OGA + "fantasy-weapons-and-apparel-sfx-library"),
    "clash": ("vehicle/sfx/sword-knife-clash-15.wav", 0, 0.30, OGA + "fantasy-weapons-and-apparel-sfx-library"),
    "celery 1": ("freesound/574752.mp3", 3.90, 0.24, FREE + "574752"),
    "celery 2": ("freesound/574752.mp3", 7.04, 0.24, FREE + "574752"),
    "celery 3": ("freesound/574752.mp3", 7.72, 0.24, FREE + "574752"),
    "celery 4": ("freesound/574752.mp3", 0.34, 0.24, FREE + "574752"),
    "wood 1": ("wood/wood_impact/crack05.mp3.flac", 0.48, 0.45, OGA + "35-wooden-crackshitsdestructions"),
    "wood 2": ("wood/wood_impact/crack02.mp3.flac", 0.58, 0.32, OGA + "35-wooden-crackshitsdestructions"),
    "wood 3": ("wood/wood_impact/impactwood13.mp3.flac", 0.09, 0.80, OGA + "35-wooden-crackshitsdestructions"),
    "splat 1": ("splatter/extreme_splatter/crack12.mp3.flac", 0.16, 0.50, OGA + "2-wooden-squish-splatter-sequences"),
    "splat 2": ("splatter/extreme_splatter/crack12.mp3.flac", 0.88, 0.45, OGA + "2-wooden-squish-splatter-sequences"),
    "splat 3": ("splatter/extreme_splatter/crack12.mp3.flac", 4.42, 0.75, OGA + "2-wooden-squish-splatter-sequences"),
    "wet": ("wet/impsplat/impactsplat01.mp3.flac", 0.05, 0.85, OGA + "8-wet-squish-slurp-impacts"),
    "punch 1": ("punches/hits/hit12.mp3.flac", 0.12, 0.40, OGA + "37-hitspunches"),
    "punch 2": ("punches/hits/hit18.mp3.flac", 0.20, 0.45, OGA + "37-hitspunches"),
    "rock 1": ("breaking/bfh1_rock_breaking_01.ogg", 0, 0.60, OGA + "75-cc0-breaking-falling-hit-sfx"),
    "rock 2": ("breaking/bfh1_rock_falling_03.ogg", 0.05, 0.70, OGA + "75-cc0-breaking-falling-hit-sfx"),
    "stones": ("rpg80/stones_02.ogg", 0.10, 0.60, OGA + "80-cc0-rpg-sfx"),
    "fire 1": ("rpg80/spell_fire_06.ogg", 0, 0.90, OGA + "80-cc0-rpg-sfx"),
    "fire 2": ("rpg80/spell_fire_05.ogg", 0.05, 1.10, OGA + "80-cc0-rpg-sfx"),
}


def decode(path, *more):
    raw = subprocess.run(["ffmpeg", "-nostdin", "-v", "error", *more, "-i", path, "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"],
                         capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.float32).astype(float)


def cut(packs):
    TAKES.mkdir(parents=True, exist_ok=True)
    for name, (file, start, length, _) in CUTS.items():
        x = decode(packs / file)[int(start * RATE):int((start + length) * RATE)]
        fade = int(0.03 * RATE)
        x[-fade:] *= np.linspace(1, 0, fade)
        x[:96] *= np.linspace(0, 1, 96)
        raw = (level(x, 0.9) * 32767).astype("<i2").tobytes()
        subprocess.run(["ffmpeg", "-nostdin", "-v", "error", "-y", "-f", "s16le", "-ar", str(RATE), "-ac", "1", "-i", "-",
                        TAKES / f"{name}.flac"], input=raw, check=True)


# --- making a recording rough ---------------------------------------------------

def tone(x, low=0, high=20000, lift=0.0, steep=2):
    """Cuts below `low` and above `high`. `lift` tips the balance to the bright side, in dB per octave."""
    n = len(x) + 4800
    f = np.maximum(np.fft.rfftfreq(n, 1 / RATE), 1.0)
    gain = 10 ** (lift * np.log2(np.clip(f, 60, 12000) / 700) / 20) / np.sqrt(1 + (f / high) ** (2 * steep))
    if low:
        gain = gain / np.sqrt(1 + (low / f) ** (2 * steep))
    return np.fft.irfft(np.fft.rfft(x, n) * gain, n)[:len(x)]


def drive(x, much, lean=0.25):
    """An amplifier turned up too far. The edges tear, the quiet parts come forward."""
    y = np.tanh(much * level(x) + lean) - np.tanh(lean)
    return level(tone(y, 45, 11000))


def take(name, speed=1.0, secs=None, hold=0.0, **shape):
    """One recording, slower is lower and bigger. `secs` lets it fade away earlier."""
    x = decode(TAKES / f"{name}.flac")
    x = np.interp(np.arange(0, len(x) - 1, speed), np.arange(len(x)), x)
    if shape:
        x = tone(x, **shape)
    if secs:
        t = np.arange(len(x)) / RATE
        x = (x * np.exp(-np.maximum(t - hold, 0) * 5 / secs))[:int((hold + secs) * RATE)]
        x[-240:] *= np.linspace(1, 0, 240)
    return level(x)


def snap(x, punch=1.5):
    """Starts a hit right where it cracks, and makes that first moment stronger."""
    size = np.convolve(np.abs(x), np.ones(96) / 96, "same")
    x = x[max(int(np.argmax(size > 0.6 * size.max())) - 72, 0):]
    t = np.arange(len(x)) / RATE
    return level(x * (1 + punch * np.exp(-t / 0.012)) * np.minimum(1, t / 0.0007))


def arc(x, peak=0.09, secs=0.24):
    """Gives a long tearing sound the shape of a swing: it grows, passes by and fades."""
    n = min(int(secs * RATE), len(x))
    t = np.arange(n) / RATE
    return level(x[:n] * np.where(t < peak, (t / peak) ** 1.6, np.exp(-(t - peak) * 4 / (secs - peak)))
                 * np.minimum(1, (n - np.arange(n)) / 480))


def at_peak(x):
    size = np.convolve(np.abs(x), np.ones(480) / 480, "same")
    return size.argmax() / RATE


# --- three kinds of rough --------------------------------------------------------
# Each gives: swing(hand), hit(shell, count), after(shell, count), kill(shell)

STICK = {"0": "stick 1", "1": "stick 2", "2": "stick 3"}
LOW = {"0": 1.0, "1": 0.86, "2": 0.78}


class Torn:
    """Cloth ripping, dry cracks, small stones."""
    push = 1.6      # how far the last amplifier is turned up
    air = 1.0       # how loud the swings are next to the hits

    def swing(self, hand):
        rip = {"0": "flannel 1", "1": "flannel 2", "2": "cloth 1"}[hand]
        air = tone(take(STICK[hand], LOW[hand]), 480, lift=4, steep=3)
        return level(mix((0, 0.5 * drive(air, 2.5)), (0.01, arc(take(rip, LOW[hand], low=250), 0.07, 0.26 if hand == "2" else 0.2))))

    def hit(self, shell, n):
        crack = take(("celery 1", "celery 2", "celery 3")[n % 3], 0.9) if shell else take("splat 2", 1.0, 0.22)
        return level(mix((0, snap(drive(crack, 3))), (0, 0.7 * snap(drive(take("punch 1", 1.15, 0.16, low=110), 2.5))),
                         (0, 0.45 * take(("flannel 3", "cloth 2")[n % 2], 1.0, 0.14, low=500))))

    def after(self, shell, n):
        return take(("stones", "rock 2")[n % 2], 1.0, 0.5, low=300) if shell else take("wet", 1.0, 0.4, low=200)

    def kill(self, shell):
        body = take("wood 1" if shell else "splat 3", 0.85, 0.5)
        return level(mix((0, snap(drive(body, 3))), (0.03, 0.7 * arc(take("cloth 1", 0.8, low=200), 0.05, 0.45)),
                         (0, 0.7 * snap(drive(take("punch 2", 0.9, 0.25, low=70), 2.5)))))


class Rusty:
    """A dirty blade dragged over something hard."""
    push = 1.7
    air = 0.62

    def swing(self, hand):
        edge = {"0": "scrape 1", "1": "scrape 2", "2": "scrape 3"}[hand]
        air = tone(take(STICK[hand], LOW[hand]), 480, lift=4, steep=3)
        rasp = arc(take(edge, LOW[hand] * 0.95, low=350, high=6500), 0.08, 0.28 if hand == "2" else 0.21)
        return level(mix((0, 0.5 * drive(air, 3)), (0, drive(rasp, 3))))

    def hit(self, shell, n):
        body = take(("wood 2", "celery 4", "wood 1")[n % 3], 0.95, 0.2) if shell else take("splat 1", 1.0, 0.25)
        return level(mix((0, snap(drive(body, 4))), (0, 0.7 * snap(drive(take("punch 2", 1.1, 0.18, low=100), 3))),
                         (0, 0.35 * snap(drive(take("clash", 0.55, 0.12, high=5000), 3)))))

    def after(self, shell, n):
        drag = take(("scrape 3", "scrape 1")[n % 2], 0.7, 0.3, low=300, high=5000)
        return level(mix((0, 0.7 * drag), (0.02, take("rock 2" if shell else "wet", 0.95, 0.45, low=250))))

    def kill(self, shell):
        body = take("wood 3" if shell else "splat 3", 0.85, 0.5)
        return level(mix((0, snap(drive(body, 4))), (0, 0.8 * snap(drive(take("rock 1", 0.7, 0.5), 3))),
                         (0.02, 0.5 * drive(take("scrape 2", 0.6, 0.4, high=5000), 3))))


class Burnt:
    """The heaviest: everything pushed until it burns."""
    push = 1.8
    air = 0.72

    def swing(self, hand):
        fire = take("fire 1", LOW[hand] * 0.8, low=150)
        air = tone(take(STICK[hand], LOW[hand] * 0.85), 380, lift=4, steep=3)
        rip = arc(take("cloth 1", LOW[hand] * 0.75, low=200), 0.09, 0.3 if hand == "2" else 0.24)
        return level(mix((0, 0.5 * drive(air, 4)), (0, drive(rip, 4)), (0.03, 0.5 * drive(arc(fire, 0.08, 0.38), 3))))

    def hit(self, shell, n):
        body = take(("celery 2", "wood 2", "celery 1")[n % 3], 0.75, 0.22) if shell else take("splat 1", 0.85, 0.3)
        return level(mix((0, snap(drive(body, 6))), (0, 0.9 * snap(drive(take("punch 1", 0.85, 0.26, low=60), 4))),
                         (0, 0.6 * snap(drive(take("rock 1", 0.8, 0.2), 4)))))

    def after(self, shell, n):
        burn = take(("fire 1", "fire 2")[n % 2], 0.8, 0.35, low=200)
        return level(mix((0, 0.5 * drive(burn, 2)), (0.02, 0.8 * take("stones" if shell else "wet", 0.8, 0.5, low=200))))

    def kill(self, shell):
        body = take("splat 1" if shell else "splat 3", 0.75, 0.4)
        return level(mix((0, snap(drive(body, 6))), (0, 0.8 * snap(drive(take("wood 3", 0.7, 0.35), 4))),
                         (0.04, 0.4 * drive(take("fire 2", 0.75, 0.5, low=120), 3))))


STYLES = {"Rough 1": Torn(), "Rough 2": Rusty(), "Rough 3": Burnt()}


# --- on the events of the game ----------------------------------------------------

def play(events, secs, kit):
    quiet = [(secs - 0.001, np.zeros(10))]
    swings, hits, landed, count, n = quiet[:], quiet[:], [], {}, 0
    dead = {at for at, what, _ in events if what == "kill"}

    def swing(at, hand, loud):
        x = kit.swing(hand)
        swings.append((max(at - 0.025 - at_peak(x), 0), kit.air * loud * x))

    for at, what, detail in events:
        if what == "state" and detail.startswith("Attacking"):
            swings.append((at, 0.16 * take("leather", 1.0, low=150)))
            if detail == "Attacking(3)":
                for i, hand in enumerate("010"):
                    swing(at + 0.17 + 0.12 * i, hand, 0.2 + 0.05 * i)
        elif what == "cut":
            swing(at, detail, 0.42)
        elif what == "ring":
            swing(at, "2", 0.55)
        elif what == "hit":
            i = count[at] = count.get(at, -1) + 1
            shell, loud = detail.startswith("Maw"), (1, 0.45, 0.25)[min(i, 2)]
            late = at + i * 0.035
            hits.append((late, 0.95 * loud * kit.hit(shell, n)))
            hits.append((late + 0.06, 0.28 * loud * kit.after(shell, n)))
            if at in dead:
                hits.append((late + 0.015, 0.95 * loud * kit.kill(shell)))
            landed.append(at)
            n += 1
    x = mix((0, layers.duck(mix(*swings), landed)), (0, mix(*hits)))
    # Everything goes through the same overdriven amplifier, so the layers become one sound.
    x = np.tanh(kit.push * x / np.abs(x).max()) / np.tanh(kit.push)
    return stereo(tone(x, 55, 10500))


def stereo(x, wet=0.10):
    """A small stone room around it, a little different left and right."""
    n = int(0.28 * RATE)
    t = np.arange(n) / RATE
    size = len(x) + n
    out = []
    for seed in (1, 2):
        tail = np.random.default_rng(seed).normal(size=n) * np.exp(-t * 20)
        tail[:int(0.008 * RATE)] = 0
        tail = tone(tail, 250, 4500)
        tail /= np.sqrt((tail ** 2).sum())
        out.append(x + wet * 3 * np.fft.irfft(np.fft.rfft(x, size) * np.fft.rfft(tail, size), size)[:len(x)])
    return np.stack(out, 1)


def main():
    if sys.argv[1] == "--cut":
        return cut(Path(sys.argv[2]).expanduser())
    folder = Path(sys.argv[1]).expanduser()
    layers.OUT = OUT
    secs = (layers.UNTIL - layers.FROM) / layers.FPS
    maw = "Maw Crawler"
    one = [(0.20, "cut", "0"), (0.217, "hit", maw), (0.85, "cut", "1"), (0.867, "hit", maw),
           (1.50, "cut", "2"), (1.517, "hit", maw), (1.517, "kill", "")]
    for name, kit in STYLES.items():
        x = play(layers.read(folder), secs, kit)
        layers.save(name, x, layers.loud_gain(x), folder, secs)
        x = play(one, 2.5, kit)
        layers.save(f"{name}, three hits", x, layers.loud_gain(x))
        for part, x in {"swing": kit.swing("0"), "hit": kit.hit(True, 0), "after": kit.after(True, 0), "kill": kit.kill(True)}.items():
            s.write(folder / f"{name}, {part}.wav", stereo(0.8 * np.pad(x, (480, 9600)), 0))


if __name__ == "__main__":
    main()
