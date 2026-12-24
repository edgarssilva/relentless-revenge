"""Sound 01: first sound effects, made only from math. No samples, no AI model.

python3 sound_01.py     needs numpy and ffmpeg, writes docs/Media/Sound 01
"""
import json
import re
import subprocess
import tempfile
import wave
from pathlib import Path

import numpy as np

RATE = 48000
DOCS = Path(__file__).resolve().parents[2]
OUT = DOCS / "Media/Sound 01"
CLIP = DOCS / "Media/Moves 03/Moves.mp4"
# When things happen in the clip, in seconds, read off its frames.
START, END = 6.4, 12.0
CROUCH, BLINK, POSE = 7.0, 7.15, 7.267
CUTS = (8.80, 9.30, 9.80)
LEAP, LAND = 10.22, 10.63

rng = np.random.default_rng(1)


# --- building blocks -------------------------------------------------------

def span(secs):
    return np.arange(int(secs * RATE)) / RATE


def noise(n):
    return rng.standard_normal(n)


def curve(n, *points):
    """A line through (position 0 to 1, value) points."""
    at, value = zip(*points)
    return np.interp(np.linspace(0, 1, n), at, value)


def sweep_filter(x, freq, q, kind="band"):
    """A filter whose frequency moves while the sound plays."""
    g = np.tan(np.pi * np.clip(freq, 20, RATE * 0.45) / RATE)
    k = 1 / q
    a1 = 1 / (1 + g * (g + k))
    a2 = g * a1
    a3 = g * a2
    s1 = s2 = 0.0
    out = np.empty(len(x))
    for i, (v, b1, b2, b3) in enumerate(zip(x.tolist(), a1.tolist(), a2.tolist(), a3.tolist())):
        v3 = v - s2
        v1 = b1 * s1 + b2 * v3
        v2 = s2 + b2 * s1 + b3 * v3
        s1 = 2 * v1 - s1
        s2 = 2 * v2 - s2
        out[i] = v1 * k if kind == "band" else v2 if kind == "low" else v - k * v1 - v2
    return out


def fixed(x, freq, q=0.7, kind="low"):
    return sweep_filter(x, np.full(len(x), float(freq)), q, kind)


def level(x, peak=1.0):
    return x * peak / max(np.abs(x).max(), 1e-9)


def hump(n, rise, power=2.0):
    """Quick swell, then a fade that dies early."""
    at = np.linspace(0, 1, n)
    up = np.sin(np.clip(at / rise, 0, 1) * np.pi / 2) ** 2
    down = np.clip((1 - at) / (1 - rise), 0, 1) ** power
    return np.where(at < rise, up, down)


def mix(*layers):
    """Adds (time, sound) layers into one."""
    out = np.zeros(max(int(at * RATE) + len(x) for at, x in layers))
    for at, x in layers:
        i = int(at * RATE)
        out[i:i + len(x)] += x
    return out


def thump(secs, high, low, drop=30.0):
    t = span(secs)
    freq = low + (high - low) * np.exp(-t * drop)
    return np.sin(2 * np.pi * np.cumsum(freq) / RATE) * np.exp(-t * 4 / secs)


def grains(secs, rate, shape, short=0.0015):
    """Many tiny clicks. `shape` says how dense they are over time."""
    n = int(secs * RATE)
    hits = rng.random(n) < rate / RATE * shape(np.linspace(0, 1, n))
    clicks = hits * rng.uniform(0.2, 1, n) * rng.choice([-1, 1], n)
    tail = noise(int(short * 6 * RATE)) * np.exp(-span(short * 6) / short)
    return np.convolve(clicks, tail)[:n]


# --- the four ideas for a slash -------------------------------------------

def wind(secs=0.36, low=420, high=1500, weight=1.0):
    n = int(secs * RATE)
    path = curve(n, (0, low), (0.22, high), (1, low * 0.7))
    air = sweep_filter(noise(n), path, 1.3) * hump(n, 0.2, 2.4)
    whistle = sweep_filter(noise(n), path * 2.1, 14) * hump(n, 0.24, 3.5)
    body = sweep_filter(noise(n), path * 0.35, 1.0) * hump(n, 0.16, 3)
    return level(level(air) + 0.22 * level(whistle) + 0.6 * weight * level(body))


def steel(secs=0.42, pitch=1750):
    """A thin blade ringing: the overtones of a metal bar, in close pairs."""
    t = span(secs)
    out = np.zeros(len(t))
    for ratio, loud, fade in ((1, 1, 9), (2.756, 0.6, 13), (5.404, 0.3, 21)):
        for off in (1.0, 1.0037):
            slide = pitch * ratio * off * (1 + 0.025 * np.exp(-t * 25))
            phase = rng.uniform(0, 6.28)
            out += loud * np.exp(-t * fade) * np.sin(2 * np.pi * np.cumsum(slide) / RATE + phase)
    return level(out * np.clip(t / 0.018, 0, 1))


def torn(secs=0.30, weight=1.0):
    n = int(secs * RATE)
    rip = grains(secs, 3200, lambda x: np.sin(np.pi * np.clip(x * 1.25, 0, 1)) ** 0.7)
    rip = sweep_filter(rip, curve(n, (0, 1200), (0.5, 3600), (1, 2400)), 0.9)
    cloth = sweep_filter(noise(n), curve(n, (0, 300), (0.3, 700), (1, 250)), 0.9) * hump(n, 0.18, 2.5)
    return level(level(rip) * hump(n, 0.3, 1.4) + 0.7 * weight * level(cloth))


def red(secs=0.40, weight=1.0):
    """Hot and heavy: a low gust pushed too loud, with sparks in it."""
    n = int(secs * RATE)
    t = span(secs)
    path = curve(n, (0, 180), (0.2, 780), (1, 160))
    gust = sweep_filter(noise(n), path, 1.6) * hump(n, 0.18, 2.2)
    gust = np.tanh(level(gust) * 4)
    buzz = np.sign(np.sin(2 * np.pi * np.cumsum(92 + 25 * fixed(noise(n), 60)) / RATE))
    buzz = sweep_filter(buzz * (0.4 + 0.6 * rng.random(n)), path * 2.6, 1.8) * hump(n, 0.2, 3)
    sparks = fixed(grains(secs, 260, lambda x: np.clip(1 - x, 0, 1), 0.0008), 2500, kind="high")
    hot = level(gust) + 0.45 * level(buzz) + 0.35 * level(sparks) * np.exp(-t * 5)
    return level(mix((0, hot), (0.02, 0.6 * weight * thump(0.2, 150, 62))))


SLASHES = {
    # right hand, left hand, both hands
    "Slash 1": lambda: (wind(), wind(low=360, high=1300),
                        mix((0, wind(0.46, 300, 1250, 1.5)), (0.045, 0.7 * wind(0.4, 500, 1900)))),
    "Slash 2": lambda: (mix((0, wind()), (0.03, 0.26 * steel(pitch=1900))),
                        mix((0, wind(low=360, high=1300)), (0.03, 0.26 * steel(pitch=1600))),
                        mix((0, wind(0.46, 300, 1250, 1.5)), (0.03, 0.24 * steel(0.6, 1900)),
                            (0.065, 0.24 * steel(0.6, 1420)))),
    "Slash 3": lambda: (torn(), torn(0.27), mix((0, torn(0.4, 1.5)), (0.05, 0.8 * torn(0.34)))),
    "Slash 4": lambda: (wind(), 0.72 * red(), mix((0, 0.75 * red(0.5, 1.3)), (0.04, 0.8 * wind(0.42, 480, 1900)))),
}


# --- everything else -------------------------------------------------------

def dash():
    """Gather, crack, gone. Starts on the crouch."""
    n = int(0.15 * RATE)
    gather = level(sweep_filter(noise(n), curve(n, (0, 200), (1, 1100)), 1.4) * curve(n, (0, 0), (1, 1)) ** 2)
    n = int(0.42 * RATE)
    gone = level(sweep_filter(noise(n), curve(n, (0, 3800), (0.25, 1300), (1, 260)), 1.1) * hump(n, 0.03, 3))
    crack = level(noise(int(0.012 * RATE)) * np.exp(-span(0.012) * 400))
    foot = level(fixed(grains(0.16, 1500, lambda x: 1 - x), 1500, 0.8, "band") * hump(int(0.16 * RATE), 0.1))
    go = BLINK - CROUCH
    return mix((0, 0.35 * gather), (go, 0.9 * gone), (go, 0.6 * crack), (go, 0.8 * thump(0.22, 210, 58)),
               (POSE - CROUCH, 0.3 * foot))


def flip():
    """Two turns in the air. Starts on the leap, ends as he lands."""
    return mix((0, 0.45 * wind(0.24, 260, 700)), (0.13, 0.6 * wind(0.22, 380, 1200)),
               (0.27, 0.75 * wind(0.2, 480, 1800)))


def landing():
    slab = fixed(noise(int(0.25 * RATE)), 420) * np.exp(-span(0.25) * 22)
    ring = level(sweep_filter(noise(int(0.5 * RATE)), curve(int(0.5 * RATE), (0, 1600), (1, 220)), 1)
                 * hump(int(0.5 * RATE), 0.05, 2.6))
    chips = fixed(grains(0.55, 90, lambda x: (1 - x) ** 2, 0.002), 1900, 1.2, "band")
    return mix((0, thump(0.38, 170, 42)), (0, 0.8 * level(slab)), (0.01, 0.5 * ring), (0.05, 0.3 * level(chips)))


def hit():
    """A blade landing in a creature: click, crack of shell, short body."""
    click = level(noise(int(0.006 * RATE)) * np.exp(-span(0.006) * 700))
    shell = level(fixed(grains(0.07, 2600, lambda x: (1 - x) ** 2, 0.001), 1700, 1.1, "band"))
    wet = level(sweep_filter(noise(int(0.13 * RATE)), curve(int(0.13 * RATE), (0, 900), (1, 220)), 1.8)
                * hump(int(0.13 * RATE), 0.06, 2.5))
    return mix((0, 0.5 * click), (0, 0.6 * shell), (0.004, 0.8 * wet), (0, 0.9 * thump(0.14, 230, 70, 45)))


def hurt():
    """Him being hit: duller and lower than a hit he lands, then lost breath."""
    dull = level(fixed(noise(int(0.18 * RATE)), 620, 1.2, "band") * np.exp(-span(0.18) * 22))
    n = int(0.26 * RATE)
    breath = level((sweep_filter(noise(n), curve(n, (0, 900), (1, 620)), 5)
                    + 0.5 * sweep_filter(noise(n), curve(n, (0, 2300), (1, 1700)), 6)) * hump(n, 0.15, 2))
    return mix((0, 0.7 * thump(0.26, 210, 62, 24)), (0, dull), (0.09, 0.4 * breath))


def revenge():
    """Air sucked in while time stops (0.12 s), then lightning and a low roar."""
    n = int(0.12 * RATE)
    suck = level(sweep_filter(noise(n), curve(n, (0, 500), (1, 4200)), 1.5) * curve(n, (0, 0), (1, 1)) ** 2)
    n = int(1.9 * RATE)
    t = span(1.9)
    crack = level(fixed(noise(int(0.09 * RATE)), 900, kind="high") * np.exp(-span(0.09) * 32))
    bolts = level(fixed(grains(1.9, 2400, lambda x: np.exp(-x * 4)), 2600, 0.8, "band")
                  * np.exp(-t * 1.6))
    flicker = 0.5 + 0.5 * np.sign(fixed(noise(n), 14))
    roar = level(np.tanh(3 * level(fixed(noise(n), 320, 0.8, "band"))) * np.exp(-t * 2.2) * np.clip(t / 0.02, 0, 1))
    ice = sum(np.sin(2 * np.pi * f * t + p) * np.exp(-t * d)
              for f, d, p in ((2093, 3.0, 0), (2101, 3.0, 1), (3136, 4.0, 2), (4699, 5.5, 3)))
    ice = level(ice * np.clip(t / 0.03, 0, 1))
    return mix((0, 0.5 * suck), (0.12, crack), (0.12, 0.7 * thump(0.5, 190, 48, 14)), (0.12, 0.4 * roar),
               (0.12, 0.9 * bolts * flicker), (0.14, 0.09 * ice))


# --- finishing -------------------------------------------------------------

def room(x, wet=0.13, secs=0.7):
    """A small stone hall, left and right a little different."""
    n = int(secs * RATE)
    out = []
    for _ in range(2):
        echo = fixed(noise(n) * np.exp(-span(secs) * 9), 2600)
        echo[:int(0.012 * RATE)] = 0
        echo /= np.sqrt((echo ** 2).sum())
        size = len(x) + n
        tail = np.fft.irfft(np.fft.rfft(x, size) * np.fft.rfft(echo, size), size)
        out.append(np.pad(x, (0, n)) + wet * 2.2 * tail)
    return np.stack(out, 1)


def pixel(x, rate=12000, steps=48):
    """Fewer samples and fewer steps, like a small picture blown up."""
    hold = RATE // rate
    small = np.repeat(x[::hold], hold, 0)[:len(x)]
    top = np.abs(x).max()
    return 0.45 * x + 0.55 * np.round(small / top * steps) / steps * top


def write(path, x):
    data = (np.clip(x, -1, 1) * 32767).astype("<i2")
    with wave.open(str(path), "wb") as file:
        file.setnchannels(2)
        file.setsampwidth(2)
        file.setframerate(RATE)
        file.writeframes(data.tobytes())


def loudness(path):
    log = subprocess.run(["ffmpeg", "-hide_banner", "-i", path, "-af", "loudnorm=print_format=json", "-f", "null", "-"],
                         capture_output=True, text=True, check=True).stderr
    return float(json.loads(re.search(r"\{[^{}]*\}", log)[0])["input_i"])


def save(name, x, film=False, same_loudness=True):
    """Every option gets the same loudness, so the loud one does not win."""
    x = level(x, 0.5)
    with tempfile.TemporaryDirectory() as tmp:
        wav = Path(tmp) / "a.wav"
        write(wav, x)
        if same_loudness:
            x = x * 10 ** ((-20 - loudness(wav)) / 20)
        x = np.where(np.abs(x) > 0.7, np.sign(x) * (0.7 + 0.2 * np.tanh((np.abs(x) - 0.7) / 0.2)), x)
        write(wav, x)
        if film:
            args = ["-ss", str(START), "-t", str(END - START), "-i", CLIP, "-i", wav,
                    "-vf", "crop=900:600:190:60", "-map", "0:v", "-map", "1:a", "-c:v", "libx264", "-crf", "20",
                    "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "192k", "-t", str(END - START),
                    "-movflags", "+faststart", OUT / f"{name}.mp4"]
        else:
            args = ["-i", wav, "-c:a", "libvorbis", "-q:a", "6", OUT / f"{name}.ogg"]
        subprocess.run(["ffmpeg", "-v", "error", "-y", *args], check=True)
    print(f"{name:22} {len(x) / RATE:5.2f} s  peak {np.abs(x).max():.2f}")


def scene(slashes):
    first, second, both = slashes
    at = [cut - START - 0.03 for cut in CUTS]
    return mix((END - START - 0.01, np.zeros(10)), (CROUCH - START, 0.8 * dash()),
               (at[0], 0.75 * first), (at[1], 0.75 * second), (at[2], 0.95 * both),
               (LEAP - START, 0.7 * flip()), (LAND - START, 0.9 * landing()))


def main():
    global rng
    OUT.mkdir(parents=True, exist_ok=True)
    for name, make in SLASHES.items():
        rng = np.random.default_rng(1)
        dry = scene(make())
        save(name, room(dry), film=True)
        if name == "Slash 4":
            save("Slash 4, pixel", pixel(room(dry)), film=True)
    for name, make in (("Dash", dash), ("Landing", landing), ("Hit", hit), ("Hurt", hurt), ("Revenge", revenge)):
        rng = np.random.default_rng(7)
        # Three takes of the short ones: the game must never play the exact same hit twice.
        takes = [make() for _ in range(1 if name == "Revenge" else 3)]
        save(name, room(mix(*((i * 0.75 + 0.02, x) for i, x in enumerate(takes)))))


if __name__ == "__main__":
    main()
