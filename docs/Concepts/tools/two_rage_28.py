"""The two blades: the Rage bar filled from both sides, painted over a real screenshot in the game's own pixels.

    PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow --with numpy python two_rage_28.py "../../Media/UI 03/Screen.png" "../../Media/Two blades" stone_floor.png          (needs ffmpeg)
Bar rules copied from src/rendering/hud.rs (thickness, swell), the border from canvas.wesl.
"""
import os, subprocess, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont

W, H, FPS = 640, 360, 30
rgb = lambda h: np.array([h >> 16 & 255, h >> 8 & 255, h & 255], float)
INK, WHITE, XP = rgb(0x140019), rgb(0xffffff), rgb(0x8f97a3)
RED, DARK_RED, HOT = rgb(0xea3b42), rgb(0x541522), rgb(0xff7770)
ICE, SKY = rgb(0x9cb6f4), rgb(0xd1dfff)
BLACK, DARK, BLUE, COBALT = rgb(0x0b0710), rgb(0x9c2633), rgb(0x7cb4f8), rgb(0x3f6fd0)
DEEP, VIOLET, LILAC = rgb(0x523772), rgb(0x8055ad), rgb(0xb989e6)
MIST = np.array([(.20, .11, .36, .14), (.20, .11, .36, .28), (.22, .12, .40, .41), (.27, .15, .47, .52), (.34, .20, .56, .63), (.44, .28, .68, .73)])

fract = lambda x: x - np.floor(x)
def grain(x, y):
    q = [fract(x * .1031), fract(y * .1031), fract(x * .1031)]; d = q[0] * (q[1] + 33.33) + q[1] * (q[2] + 33.33) + q[2] * (q[0] + 33.33); a, b, c = (v + d for v in q); return fract((a + b) * c)
def cloud(x, y):
    i, j = np.floor(x), np.floor(y); f, g = x - i, y - j; u, v = f * f * (3 - 2 * f), g * g * (3 - 2 * g)
    return (grain(i, j) * (1 - u) + grain(i + 1, j) * u) * (1 - v) + (grain(i, j + 1) * (1 - u) + grain(i + 1, j + 1) * u) * v
rough = lambda x, y: cloud(x, y) * .64 + cloud(x * 2.03 + 9, y * 2.03 + 4) * .36
def smooth(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)
Y, X = np.mgrid[0:H, 0:W] + .5; HUD = np.zeros((H, W), bool)            # the parts of the HUD that stay above the mist
def border(im, amount, time, reach=30.):
    """The picked pixel mist, in purple."""
    if amount <= 0: return im
    qx, qy = abs(X - 320) - 250, abs(Y - 180) - 110; depth = 70 - np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) - np.minimum(np.maximum(qx, qy), 0); r = reach * (.45 + .5 * amount); t = np.floor(time * 8) / 8; s = 8.
    w = rough(X / 90 + t * .1 + s, Y / 90 - t * .07); thick = smooth(.22, .78, rough(X / 58 + w * 1.8 + s, Y / 58 + w * 1.8 - t * .12)); body = np.clip(1 - depth / (r * (.76 + .44 * thick)), 0, 1); a, b = np.floor(Y / 2), np.floor(Y / 4)
    dash = cloud(X / 15 + grain(a, a * 0 + s) * 90 + t * .5, a * 7.3) * .55 + cloud(X / 34 + grain(b, b * 0 + s + 3) * 90 - t * .3, b * 5.1) * .45
    v = (body * (.84 + .16 * thick) + (dash - .5) * .26 * smooth(0, .3, body)) * min(amount * 1.35, 1); n = sum((v > k).astype(int) for k in (.10, .22, .35, .50, .65, .82)); m = np.concatenate([[[0, 0, 0, 0]], MIST])[n]
    m[..., 3] *= .7; return im * (1 - m[..., 3:]) + m[..., :3] * 255 * m[..., 3:]

def bolt(im, x, y, heading, length, rng, forks=1, tone=LILAC, core=WHITE):
    left = length
    while left > 0:
        way = heading + (rng.random() - .5) * 2.2; step = 4 + rng.random() * 9
        for _ in range(int(step)):
            x += np.cos(way); y += np.sin(way); i, j = int(x), int(y)
            if 0 <= i < W - 1 and 0 <= j < H - 1: im[j, i + 1] = im[j + 1, i] = tone if left > length * .45 else im[j, i + 1]; im[j, i] = core if left > length * .45 else tone
        left -= step
        if forks and rng.random() < .28: bolt(im, x, y, heading + (rng.random() - .5) * 2.4, left * .5, rng, forks - 1, tone, core)

def streaks(im, y0, y1, a, b, tone, seed, short, gap, drift=0.):
    """Flat dashes inside a bar, like the ones in the water. They keep their shape and drift, each row at its own speed."""
    for y in range(y0, y1):
        rng = np.random.default_rng(seed * 100 + y); on = np.zeros(W, bool); x = int(rng.integers(0, gap))
        while x < W: n = int(rng.integers(3, short)); on[x:x + n] = True; x += n + int(rng.integers(3, gap))
        on = np.roll(on, int(drift * (.6 + .8 * rng.random()))); on[:a] = on[b:] = False; im[y, on] = tone

def shade(im, y0, tall, a, b, tones):
    """Flat rows from the first tone at the top to the last at the bottom."""
    for y in range(tall): t = y / max(tall - 1, 1) * (len(tones) - 1); im[y0 + y, a:b] = tones[int(round(t))]
def grainy(im, y0, y1, a, b, seed, drift, k=.10):
    """The texture: a few long dashes, only a little lighter or darker than the bar. You feel it more than you see it."""
    for sign, sd in ((1, seed), (-1, seed + 1)):
        old = im[y0:y1].copy(); mark = np.full(3, -1.); streaks(im, y0, y1, a, b, mark, sd, 34, 70, drift); on = im[y0:y1, :, 0] == -1; im[y0:y1][on] = np.clip(old[on] * (1 + sign * k) + sign * 255 * k * .25, 0, 255)

def bar(im, red, blue, swell_red=0., swell_blue=0., purple=None, seed=0, xp=.37, drift=0.):
    """red and blue: how much of the whole bar each side has filled. purple: (from, to) while Revenge is on. Nothing is drawn behind it."""
    rng = np.random.default_rng(seed); im[0, :int(xp * W)] = XP
    if purple is not None:
        a, b = int(purple[0] * W), int(purple[1] * W)
        if b > a: shade(im, 2, 5, a, b, [LILAC, VIOLET, VIOLET, DEEP, rgb(0x2a1a40)]); grainy(im, 3, 6, a, b, 1, drift)
        return
    a, b = int(round(red * W)), W - int(round(blue * W)); ta, tb = 4 + int(swell_red > .3), 4 + int(swell_blue > .3)      # a hit makes it one pixel thicker, no more
    if a: shade(im, 2, ta, 0, a, [rgb(0xc4303a), rgb(0x7a1c28), rgb(0x3c101a), BLACK]); grainy(im, 3, 2 + ta - 1, 0, a, 3, drift)                # red that sinks into black
    if b < W: shade(im, 2, tb, b, W, [rgb(0xa6cbfb), BLUE, BLUE, rgb(0x5c94e4)]); grainy(im, 3, 2 + tb, b, W, 6, -drift, .07)    # light blue with a white tone on top
    close = max(0, (red + blue - .85) / .15)
    if close and a < b:      # one small spark from each end
        n = min((b - a) * .3, 12); bolt(im, a + 1, 4, .5, n, rng, 0, VIOLET, LILAC); bolt(im, b - 2, 4, np.pi - .5, n, rng, 0, VIOLET, LILAC)

def frame(base, **k):
    im = base.copy(); time = k.pop('time', 0); mist = k.pop('mist', 0); burst = k.pop('burst', None); im = border(im, mist, time); im[HUD] = base[HUD]; bar(im, **k)
    if burst: rng = np.random.default_rng(int(time * 30) // 2); [bolt(im, burst * W, 7, a, 14 + 16 * rng.random(), rng, 1) for a in np.linspace(.5, np.pi - .5, 3)]
    return Image.fromarray(np.clip(im, 0, 255).astype('uint8'))

if __name__ == '__main__':
    src, out, stone = sys.argv[1:4]; base = np.asarray(Image.open(src).convert('RGB').resize((W, H), Image.NEAREST)).astype(float).copy(); base[:20] = base[24:44]; base[20:36, :210] = base[40:56, :210]; base[:28, 600:] = base[60:88, 540:580]
    light = base.max(-1); HUD[30:285, 614:637] = (light[30:285, 614:637] > 95) | (abs(X[30:285, 614:637] - 629.5) < 1.1); HUD[324:360, 3:92] = (light[324:360, 3:92] > 110) | (X[324:360, 3:92] < 37) & (base[324:360, 3:92, 1] < base[324:360, 3:92, 0] + 2)
    font = lambda s, b='': ImageFont.truetype('/usr/share/fonts/noto/NotoSans-%s.ttf' % (b or 'Regular'), s)
    rows = [('Start of a fight', 'Red comes from the left, blue from the right', dict(red=.16, blue=.10)), ('He dashes and hooks a lot', 'More red. The two meet further to the right', dict(red=.55, blue=.17, swell_red=1)),
            ('Almost', 'Sparks jump between the two ends', dict(red=.52, blue=.41, seed=5)), ('They touch', 'Purple bursts out from the place where they met', dict(red=0, blue=0, purple=(.36, .72), burst=.56, mist=.5, time=1, seed=2)),
            ('Revenge', 'All purple. It runs out from both ends, back to that place', dict(red=0, blue=0, purple=(.12, .91), mist=1, time=2, seed=3))]
    h, gap = 46, 34; sheet = Image.new('RGB', (W * 2, len(rows) * (h * 2 + gap)), (20, 20, 22)); d = ImageDraw.Draw(sheet)
    for i, (name, text, k) in enumerate(rows): y = i * (h * 2 + gap); d.text((8, y + 6), name, (158, 208, 255), font(17, 'Bold')); d.text((20 + d.textlength(name, font(17, 'Bold')), y + 6), text, (225, 225, 225), font(17)); sheet.paste(frame(base, **k).crop((0, 0, W, h)).resize((W * 2, h * 2), Image.NEAREST), (0, y + gap))
    sheet.save(os.path.join(out, 'Rage from both sides.png'))
    pale = np.asarray(Image.open(stone).convert('RGB').resize((W, H), Image.NEAREST)).astype(float); pale = np.roll(pale, -150, 0); marks = [dict(red=.52, blue=.41, seed=5), dict(red=0, blue=0, purple=(.12, .91), seed=3)]; close = Image.new('RGB', (W * 2, 4 * 76), (20, 20, 22))
    for i, (im, k) in enumerate((im, k) for k in marks for im in (base, pale)): close.paste(frame(im, **k).crop((160, 0, 480, 18)).resize((W * 2, 72), Image.NEAREST), (0, i * 76))
    close.save(os.path.join(out, 'Rage close up.png'))
    frame(base, red=0, blue=0, purple=(.12, .91), mist=1, time=2, seed=3).resize((W * 2, H * 2), Image.NEAREST).save(os.path.join(out, 'Revenge in purple.png'))
    # one fight: every hit belongs to a blade
    hits = [(.5, .07, 0), (.95, 0, .07), (1.4, .05, .05), (2.1, .09, 0), (2.6, .08, 0), (3.1, 0, .07), (3.5, .05, .05), (4.1, 0, .11), (4.5, .07, 0), (4.95, 0, .07), (5.4, .06, .06)]; meet = .47; touch = 5.45; full = .45; stay = 4.2
    p = subprocess.Popen(f'ffmpeg -v error -y -f rawvideo -pix_fmt rgb24 -s {W*2}x{H*2} -r {FPS} -i - -c:v libx264 -crf 16 -pix_fmt yuv420p'.split() + [os.path.join(out, 'Rage from both sides.mp4')], stdin=subprocess.PIPE)
    shown = [0., 0.]
    for f in range(int((touch + full + stay + .8) * FPS)):
        t = f / FPS; k = dict(time=t, seed=f // 3, drift=np.floor(t * 8))
        if t < touch:
            goal = [sum(x[i] for x in hits if x[0] <= t) for i in (1, 2)]; shown = [s + (g - s) * .35 for s, g in zip(shown, goal)]; sw = [max([0] + [1 - (t - x[0]) / .25 for x in hits if x[0] <= t and x[i]]) for i in (1, 2)]; k.update(red=shown[0], blue=shown[1], swell_red=max(sw[0], 0), swell_blue=max(sw[1], 0))
            meet = shown[0] / max(sum(shown), .01)
        else:
            on = min((t - touch) / full, 1) ** .6; left = 1 - max(0, t - touch - full) / stay; part = on if left >= 1 else max(left, 0); k.update(red=0, blue=0, purple=(meet - meet * part, meet + (1 - meet) * part), mist=max(0, min(on, max(left, 0) * 5, 1)), burst=meet if t - touch < .5 else None)
        p.stdin.write(frame(base, **k).resize((W * 2, H * 2), Image.NEAREST).tobytes())
    p.stdin.close(); p.wait()
