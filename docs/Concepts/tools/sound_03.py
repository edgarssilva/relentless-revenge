"""Sound 03: the layered attack of Sound 02 again, four ways to sound like pixel art.

python3 sound_03.py <folder with frames and events.txt>
Rules measured from real pixel roguelike sounds: short, bright in the middle, little deep bass.
"""
import sys
from pathlib import Path

import numpy as np

import sound_01 as s
import sound_02 as layers
from sound_01 import RATE, curve, fixed, grains, hump, level, mix, noise, span, sweep_filter, thump

OUT = s.DOCS / "Media/Sound 03"
FRAME = int(RATE / 60)


# --- building blocks ----------------------------------------------------------

def steps(x, size=FRAME):
    """Holds a curve for one game frame at a time, like the frames of an animation."""
    return np.repeat(x[::size], size)[:len(x)]


def held(clock):
    """Noise with big square samples. A slower clock is lower and grainier."""
    at = np.floor(np.cumsum(clock) / RATE).astype(int)
    return s.rng.uniform(-1, 1, at[-1] + 1)[at]


def tone(freq, soft=0.0):
    phase = np.cumsum(freq) / RATE % 1
    tri = 4 * np.abs(phase - 0.5) - 1
    return (1 - soft) * tri + soft * np.sin(2 * np.pi * phase)


def tidy(x, floor=80):
    """Takes the deep bass away."""
    return fixed(fixed(x, floor, 0.7, "high"), floor * 0.7, 0.7, "high")


# --- layers from air and cracks, only shorter and brighter --------------------

def air(hand):
    secs, low, high = {"0": (0.20, 1100, 3600), "1": (0.21, 650, 2100), "2": (0.26, 800, 3300)}[hand]
    n = int(secs * RATE)
    path = curve(n, (0, low), (0.35, high), (1, low * 0.8))
    x = level(sweep_filter(noise(n), path, 1.5)) * hump(n, 0.32, 2.2)
    if hand != "0":
        x = level(np.tanh(3 * level(x))) * hump(n, 0.32, 1.6) + 0.35 * level(grains(secs, 420, lambda a: 1 - a, 0.0006))
    return level(x)


def crack(shell):
    n = int(0.10 * RATE)
    click = level(noise(int(0.005 * RATE)))
    snap = level(fixed(grains(0.10, 3200, lambda a: (1 - a) ** 3, 0.0008), 2900 if shell else 1300, 0.9, "band"))
    knock = level(tone(curve(n, (0, 880 if shell else 520), (0.4, 330 if shell else 210), (1, 200)), 0.7)
                  * np.exp(-span(0.10) * 42))
    return level(mix((0, 0.7 * click), (0, snap), (0, 0.75 * knock), (0, 0.5 * thump(0.10, 210, 105, 50))))


def bits(shell):
    if not shell:
        n = int(0.20 * RATE)
        return level(sweep_filter(noise(n), curve(n, (0, 3200), (1, 1500)), 1.0) * hump(n, 0.15, 2))
    pitch = s.rng.uniform(2300, 3600, 5)
    ticks = [(at, loud * np.sin(2 * np.pi * p * span(0.022)) * np.exp(-span(0.022) * 210))
             for at, loud, p in zip((0, 0.05, 0.085, 0.13, 0.155), (1, 0.7, 0.8, 0.45, 0.3), pitch)]
    return level(mix(*ticks))


def end(shell):
    n = int(0.26 * RATE)
    fall = level(sweep_filter(noise(n), curve(n, (0, 4200), (0.5, 1200), (1, 500)), 1.1) * hump(n, 0.03, 2.4))
    drop = level(tone(curve(n, (0, 420), (1, 120)), 0.6) * np.exp(-span(0.26) * 13))
    return level(mix((0, fall), (0, 0.7 * drop), (0, 0.6 * thump(0.2, 180, 80, 30)), (0.02, 0.6 * bits(shell))))


# --- the same layers as pitched little events ----------------------------------

def blip_air(hand):
    secs, low, high = {"0": (0.17, 4000, 14000), "1": (0.18, 2200, 7500), "2": (0.23, 2600, 13000)}[hand]
    n = int(secs * RATE)
    x = held(steps(curve(n, (0, low), (0.35, high), (1, low * 0.7)))) * steps(hump(n, 0.32, 2.0))
    return level(fixed(x, 700, 0.7, "high"))


NOTES = (0, 3, 7, 12)        # each hit of the combo is a step higher


def blip_crack(shell, step=0):
    n = int(0.12 * RATE)
    up = 2 ** (NOTES[min(step, 3)] / 12)
    drop = tone(steps(curve(n, (0, 990 * up), (0.35, 392 * up), (1, 262 * up))), 0.35) * steps(np.exp(-span(0.12) * 26))
    dust = held(steps(curve(n, (0, 15000 if shell else 7000), (1, 3000)))) * steps(np.exp(-span(0.12) * 38))
    return level(mix((0, level(drop)), (0, 0.8 * level(dust)), (0, 0.45 * steps(thump(0.10, 200, 110, 50), 60))))


def blip_bits(shell):
    notes = (1568, 2093, 1760) if shell else (523, 440, 392)
    return level(mix(*((i * 0.05, (1, 0.6, 0.35)[i] * tone(np.full(int(0.035 * RATE), float(f)), 0.6)
                        * np.exp(-span(0.035) * 90)) for i, f in enumerate(notes))))


def blip_end(shell):
    n = int(0.24 * RATE)
    dust = held(steps(curve(n, (0, 11000), (1, 900)))) * steps(hump(n, 0.03, 1.8))
    drop = tone(steps(curve(n, (0, 659), (1, 110))), 0.3) * steps(np.exp(-span(0.24) * 11))
    return level(mix((0, level(dust)), (0, 0.8 * level(drop)), (0, 0.5 * steps(thump(0.2, 170, 82, 30), 60))))


# --- the whole picture gets one treatment ---------------------------------------

def smooth_down(x, rate, top):
    """To a low sample rate and back with soft edges, as an old console plays samples."""
    x = fixed(fixed(x, top), top)
    at = np.arange(0, len(x), RATE / rate)
    small = np.interp(at, np.arange(len(x)), x)
    size = np.maximum(np.abs(np.convolve(np.abs(small), np.ones(16) / 16, "same")), 1e-4) / 3
    small = np.round(small / size) * size          # rough steps that follow the loudness
    return fixed(np.interp(np.arange(len(x)), at, small), top)


def crush(x, rate=11025, bits_=6):
    """Hard square samples: bright, dirty edges."""
    x = np.tanh(2.6 * level(x))
    at = np.floor(np.arange(len(x)) * rate / RATE) * RATE / rate
    half = 2 ** (bits_ - 1)
    return np.round(x[at.astype(int)] * half) / half


def echo(x, gap=0.085, loud=0.22, times=2):
    n = int(gap * RATE)
    out = np.pad(x, (0, n * times)).copy()
    for i in range(1, times + 1):
        out[n * i:n * i + len(x)] += loud ** i * x
    return out


def stereo(x):
    return np.stack([x, x], 1)


STYLES = {
    "Pixel 1": (False, lambda x: tidy(x)),
    "Pixel 2": (False, lambda x: echo(tidy(smooth_down(x, 16000, 5200)))),
    "Pixel 3": (False, lambda x: tidy(crush(x))),
    "Pixel 4": (True, lambda x: tidy(x)),
}


def play(events, secs, pitched):
    out, landed = [(secs - 0.001, np.zeros(10))], []
    swing, count, step = [(secs - 0.001, np.zeros(10))], {}, 0
    dead = {at for at, what, _ in events if what == "kill"}
    for at, what, detail in events:
        if what == "state" and detail == "Attacking(3)":
            for i, hand in enumerate("010"):
                swing.append((at + 0.10 + 0.12 * i, (0.35 + 0.1 * i) * (blip_air if pitched else air)(hand)))
        elif what in ("cut", "ring"):
            step = int(detail) if what == "cut" else 3
            hand = detail if what == "cut" else "2"
            swing.append((max(at - 0.07, 0), 0.62 * (blip_air if pitched else air)(hand)))
            if what == "ring":
                out.append((at, 0.75 * (blip_end if pitched else end)(True)))
        elif what == "hit":
            n = count[at] = count.get(at, -1) + 1
            shell, loud = detail.startswith("Maw"), (1, 0.5, 0.3)[min(n, 2)]
            late = at + n * 0.03
            out.append((late, 0.95 * loud * (blip_crack(shell, step) if pitched else crack(shell))))
            out.append((late + 0.055, 0.40 * loud * (blip_bits if pitched else bits)(shell)))
            if at in dead:
                out.append((late + 0.02, 0.85 * loud * (blip_end if pitched else end)(shell)))
            landed.append(at)
    return mix((0, layers.duck(mix(*swing), landed)), (0, mix(*out)))


def main():
    folder = Path(sys.argv[1])
    OUT.mkdir(parents=True, exist_ok=True)
    layers.OUT = OUT
    secs = (layers.UNTIL - layers.FROM) / layers.FPS
    one = [(0.10, "cut", "0"), (0.117, "hit", "Maw Crawler"), (0.70, "cut", "1"), (0.717, "hit", "Maw Crawler"),
           (1.30, "cut", "2"), (1.317, "hit", "Maw Crawler"), (1.317, "kill", "")]
    for name, (pitched, finish) in STYLES.items():
        s.rng = np.random.default_rng(4)
        x = stereo(finish(play(layers.read(folder), secs, pitched)))
        layers.save(name, x, layers.loud_gain(x), folder, secs)
        s.rng = np.random.default_rng(4)
        x = stereo(finish(play(one, 1.9, pitched)))
        layers.save(f"{name}, three hits", x, layers.loud_gain(x))
        # Single dry hits, only to measure them against real game sounds.
        s.rng = np.random.default_rng(4)
        parts = {"swing": (blip_air if pitched else air)("0"), "hit": (blip_crack if pitched else crack)(True),
                 "kill": (blip_end if pitched else end)(True)}
        for part, x in parts.items():
            s.write(folder / f"{name}, {part}.wav", stereo(0.8 * level(finish(np.pad(x, (480, 9600))))))


if __name__ == "__main__":
    main()
