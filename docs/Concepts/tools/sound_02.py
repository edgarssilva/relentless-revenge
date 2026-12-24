"""Sound 02: one attack built from overlapping layers, placed on real game events.

python3 sound_02.py <folder with frames and events.txt>
Uses the building blocks of sound_01.py. Writes docs/Media/Sound 02.
"""
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np

import sound_01 as s
from sound_01 import RATE, curve, fixed, grains, hump, level, mix, noise, span, sweep_filter, thump

OUT = s.DOCS / "Media/Sound 02"
FPS = 60          # game frames, as written in events.txt
FROM, UNTIL = 40, 260
# A hit lands one frame after the cut begins. The woosh has to start while the arm
# is still coming forward, or the hit covers it.
EARLY = 0.09


# --- 1 · before: cloth and breath as the arm goes back ---------------------

def pull():
    n = int(0.14 * RATE)
    cloth = sweep_filter(noise(n), curve(n, (0, 500), (1, 1100)), 1.0) * hump(n, 0.6, 1.5)
    return level(cloth)


# --- 3 · contact: the blade meets the body ---------------------------------

def bite():
    """The first instant. Very short and bright, this is what cuts through a busy fight."""
    return level(noise(int(0.008 * RATE)) * np.exp(-span(0.008) * 600))


def shell():
    crack = level(fixed(grains(0.09, 2600, lambda x: (1 - x) ** 2, 0.001), 1900, 1.1, "band"))
    knock = level(sum(np.sin(2 * np.pi * f * span(0.08)) * np.exp(-span(0.08) * d)
                      for f, d in ((410, 60), (735, 75), (1180, 95))))
    return mix((0, crack), (0, 0.6 * knock))


def soft():
    """A mushroom body: a dull slap and a puff."""
    n = int(0.15 * RATE)
    slap = level(sweep_filter(noise(n), curve(n, (0, 1100), (1, 260)), 1.5) * hump(n, 0.05, 2.8))
    n = int(0.22 * RATE)
    puff = level(sweep_filter(noise(n), curve(n, (0, 2600), (1, 1300)), 0.8) * hump(n, 0.2, 2.2))
    return mix((0, slap), (0.015, 0.3 * puff))


def weight():
    return thump(0.16, 230, 66, 42)


# --- 4 · aftermath: what the hit leaves behind ------------------------------

def draw_out():
    """The blade leaves the body: a scrape that rises."""
    n = int(0.17 * RATE)
    rough = 0.35 + 0.65 * np.clip(fixed(noise(n), 90) * 14, 0, 1)
    return level(sweep_filter(noise(n), curve(n, (0, 900), (1, 3400)), 2.2) * rough * hump(n, 0.45, 1.6))


def chips(count=7, secs=0.55):
    """Bits of shell falling on stone, each one bouncing faster and quieter."""
    layers = []
    for _ in range(count):
        at, gap, loud = s.rng.uniform(0.02, 0.2), s.rng.uniform(0.05, 0.11), s.rng.uniform(0.3, 1)
        pitch = s.rng.uniform(1500, 4200)
        while loud > 0.06 and at < secs:
            t = span(0.03)
            tick = np.sin(2 * np.pi * pitch * t) + 0.6 * np.sin(2 * np.pi * pitch * 1.72 * t)
            layers.append((at, loud * tick * np.exp(-t * 170)))
            at, gap, loud = at + gap, gap * 0.68, loud * 0.55
    return level(mix(*layers))


def spores():
    n = int(0.5 * RATE)
    return level(sweep_filter(noise(n), curve(n, (0, 1900), (1, 900)), 0.8) * hump(n, 0.12, 2))


def rumble():
    n = int(0.4 * RATE)
    return level(fixed(noise(n), 170, 1.0) * np.exp(-span(0.4) * 9))


# --- 5 · kill: only when something dies --------------------------------------

def burst():
    n = int(0.3 * RATE)
    gust = level(sweep_filter(noise(n), curve(n, (0, 2400), (0.3, 700), (1, 200)), 0.9) * hump(n, 0.03, 2.6))
    return mix((0, thump(0.34, 190, 44, 22)), (0, 0.7 * gust), (0, 0.6 * level(shell())))


def collapse():
    """The body drops on the stone a moment later."""
    return mix((0, thump(0.18, 120, 52, 30)), (0, 0.5 * level(fixed(noise(int(0.12 * RATE)), 500)
                                                          * np.exp(-span(0.12) * 32))))


# --- one attack ----------------------------------------------------------------

LAYERS = ("before", "swing", "contact", "aftermath", "kill")


def swing_of(kind):
    if kind == "ring":
        return s.landing(), 0.0
    first, second, both = s.SLASHES["Slash 4"]()
    return {"0": first, "1": second, "2": both}[kind], EARLY


def contact_of(name):
    maw = name.startswith("Maw")
    return mix((0, 0.45 * bite()), (0, 0.8 * (shell() if maw else soft())), (0, 0.9 * weight()))


def aftermath_of(name):
    if name.startswith("Maw"):
        return mix((0.07, 0.42 * draw_out()), (0.05, 0.30 * chips()), (0.02, 0.45 * rumble()))
    return mix((0.06, 0.30 * draw_out()), (0.05, 0.40 * spores()), (0.02, 0.35 * rumble()))


def kill_of(name):
    return mix((0.02, burst()), (0.30, 0.55 * collapse()), (0.10, 0.35 * (chips(12, 0.8) if name.startswith("Maw") else spores())))


def duck(x, times):
    """The swing steps back for a moment when the blade lands, so the hit is clear."""
    gain = np.ones(len(x))
    for at in times:
        i, hold, back = int(at * RATE), int(0.07 * RATE), int(0.12 * RATE)
        shape = np.concatenate([np.full(hold, 0.5), np.linspace(0.5, 1, back)])
        part = gain[i:i + len(shape)]
        part[:] = np.minimum(part, shape[:len(part)])
    smooth = np.hanning(int(0.006 * RATE))
    return x * np.convolve(np.pad(gain, (len(smooth) // 2, (len(smooth) - 1) // 2), "edge"), smooth / smooth.sum(), "valid")


def tracks(events, secs):
    """One track per layer, from the game's own list of what happened."""
    out = {name: [(secs - 0.001, np.zeros(10))] for name in LAYERS}
    landed, together, victims = [], {}, []
    for at, what, detail in events:
        if what == "state" and detail.startswith("Attacking"):
            step = int(detail.split("(")[1][0])
            out["before"].append((at + 0.01, 0.30 * pull()))
            if step == 3:
                out["swing"].append((at + 0.06, 0.6 * s.flip()))
        elif what in ("cut", "ring"):
            sound, early = swing_of(detail if what == "cut" else "ring")
            out["swing"].append((max(at - early, 0), (0.62 if what == "cut" else 0.7) * sound))
        elif what == "hit":
            # A crowd is not a wall of noise: the first is full, the next ones short, late and quiet.
            n = together[at] = together.get(at, -1) + 1
            if n > 3:
                continue
            late, loud = at + n * 0.022, (1, 0.5, 0.35, 0.25)[n]
            out["contact"].append((late, loud * contact_of(detail)))
            out["aftermath"].append((late, loud * aftermath_of(detail)))
            landed.append(at)
            victims.append((at, detail))
        elif what == "kill":
            n = together[("kill", at)] = together.get(("kill", at), -1) + 1
            if n > 2:
                continue
            name = victims[-1][1] if victims else "Maw"
            out["kill"].append((at + n * 0.045, (0.9, 0.45, 0.3)[n] * kill_of(name)))
    made = {name: mix(*layers) for name, layers in out.items()}
    made["swing"] = duck(made["swing"], landed)
    return made


def read(folder):
    events = []
    for line in (folder / "events.txt").read_text().splitlines():
        _, frame, what, *detail = line.split(maxsplit=3)
        if FROM <= int(frame) < UNTIL:
            events.append(((int(frame) - FROM) / FPS, what, detail[0] if detail else ""))
    return events


def loud_gain(x):
    with tempfile.TemporaryDirectory() as tmp:
        wav = Path(tmp) / "a.wav"
        s.write(wav, x * 0.5 / np.abs(x).max())
        return 10 ** ((-19 - s.loudness(wav)) / 20) * 0.5 / np.abs(x).max()


def save(name, x, gain, folder=None, secs=None):
    x = x * gain
    x = np.where(np.abs(x) > 0.7, np.sign(x) * (0.7 + 0.2 * np.tanh((np.abs(x) - 0.7) / 0.2)), x)
    with tempfile.TemporaryDirectory() as tmp:
        wav = Path(tmp) / "a.wav"
        s.write(wav, x)
        if folder:
            args = ["-framerate", "30", "-start_number", "0", "-i", folder / "film/%04d.jpg", "-i", wav, "-map", "0:v",
                    "-map", "1:a", "-c:v", "libx264", "-crf", "19", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "192k",
                    "-t", str(secs), "-movflags", "+faststart", OUT / f"{name}.mp4"]
        else:
            args = ["-i", wav, "-c:a", "libvorbis", "-q:a", "6", OUT / f"{name}.ogg"]
        subprocess.run(["ffmpeg", "-nostdin", "-v", "error", "-y", *args], check=True)
    print(f"{name:26} {len(x) / RATE:5.2f} s  peak {np.abs(x).max():.2f}")


def picture(parts, secs):
    """Every layer of one killing hit under each other, so the overlap is visible."""
    colors = {"before": "#8b93a5", "swing": "#dfe6ee", "contact": "#e4515b", "aftermath": "#7fc4ff", "kill": "#e8b75a"}
    names = {"before": "Before", "swing": "Swing", "contact": "Contact", "aftermath": "Aftermath", "kill": "Kill"}
    wide, row, left = 1100, 92, 130
    svg = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {wide} {row * 5 + 50}" font-family="sans-serif">',
           f'<rect width="{wide}" height="{row * 5 + 50}" fill="#14121c"/>']
    scale = (wide - left - 20) / secs
    for tick in np.arange(0, secs + 0.01, 0.1):
        x = left + tick * scale
        svg.append(f'<path d="M{x:.1f} 10V{row * 5 + 15}" stroke="#2b2838"/><text x="{x:.1f}" y="{row * 5 + 36}" '
                   f'fill="#8b93a5" font-size="14" text-anchor="middle">{tick:.1f} s</text>')
    for i, name in enumerate(LAYERS):
        y = i * row + row / 2 + 10
        x = parts[name][:int(secs * RATE)]
        cells = np.array_split(x, 480)
        tall = [np.abs(c).max() if len(c) else 0 for c in cells]
        top = max(tall) or 1
        size = (row / 2 - 8) * min(1, 0.35 + 0.65 * top)
        at = [left + (j + 0.5) / 480 * len(x) / RATE * scale for j in range(480)]
        up = [f"{a:.1f} {y - t / top * size:.1f}" for a, t in zip(at, tall)]
        down = [f"{a:.1f} {y + t / top * size:.1f}" for a, t in zip(at, tall)]
        svg.append(f'<path d="M{" L".join(up + down[::-1])}Z" fill="{colors[name]}"/>')
        svg.append(f'<text x="16" y="{y + 6}" fill="{colors[name]}" font-size="19">{names[name]}</text>')
    svg.append("</svg>")
    (OUT / "Layers.svg").write_text("\n".join(svg))


def main():
    folder = Path(sys.argv[1])
    OUT.mkdir(parents=True, exist_ok=True)
    s.rng = np.random.default_rng(3)
    secs = (UNTIL - FROM) / FPS
    parts = tracks(read(folder), secs)
    full = max(map(len, parts.values()))
    parts = {name: np.pad(x, (0, full - len(x))) for name, x in parts.items()}
    # All versions share one volume: here the point is what each layer adds.
    gain = loud_gain(s.room(sum(parts.values())))
    stack = {"1 Swing": ("before", "swing"), "2 Swing and hit": ("before", "swing", "contact"),
             "3 Everything": LAYERS}
    for name, used in stack.items():
        save(name, s.room(sum(parts[p] for p in used)), gain, folder, secs)

    # One killing hit, taken apart.
    s.rng = np.random.default_rng(5)
    one = tracks([(0.02, "state", "Attacking(2)"), (0.20, "cut", "2"), (0.217, "hit", "Maw Crawler"),
                  (0.217, "kill", "")], 1.4)
    full = max(map(len, one.values()))
    one = {name: np.pad(x, (0, full - len(x))) for name, x in one.items()}
    picture(one, 1.2)
    gain = loud_gain(s.room(sum(one.values())))
    for name in LAYERS:
        save(f"Layer, {name}", s.room(one[name]), gain)
    save("Layer, all", s.room(sum(one.values())), gain)


if __name__ == "__main__":
    main()
