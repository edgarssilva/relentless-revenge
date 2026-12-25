"""Films the effects: rarity of items, the tiers of powers and an evolution.  python film.py out.mp4"""
import sys, subprocess; from sheets import *
FPS, SEC, BOX, K = 30, 9., (150, 116, 490, 306), 4
base = Pen('clean/0200.png'); EL = lambda u: 1 - (1 - min(max(u, 0), 1)) ** 2
def frame(t):
    p = Pen(size=(640, 360)); p.a = base.a.copy()
    # left: three items
    for n, (x, y, k, s) in enumerate([(182, 250, 'greedy coin', 'Common'), (226, 268, 'black candle', 'Rare'), (272, 250, 'second shadow', 'Very rare')]):
        item(p, x, y, k, 2, None, t, n); p.text(x, y + 9, s, SOFT, middle=True)
    # right: red and blue meet
    cx, cy, a, b = 410, 236, 'backblast', 'split bell'; u = t % 4.5
    if u < 2.1:
        q = max(0, (u - 1.1) / 1.0) ** 3; far = 40 * (1 - q)
        for n, (k, sx) in enumerate([(a, -1), (b, 1)]): shadow(p, cx + sx * far, cy + 24, 11); power(p, cx + sx * far, cy - q * 4 - round(math.sin(t * 2.2 + n)), k, 2, True, t, n)
        if u < 1.2: p.text(cx, cy + 32, 'Backblast + Split Bell', SOFT, middle=True)
    else:
        v = u - 2.1; shadow(p, cx, cy + 24, 11)
        if v < .5:                                  # a calm ring, no white screen
            r = 10 + EL(v / .5) * 40; al = (1 - v / .5) * .8
            for i in range(220):
                w = i / 220 * math.tau; j = r + (3 if (i // 9) % 2 else 0); p.rect(cx + math.cos(w) * j, cy + 20 + math.sin(w) * j * .5, 2, 1, TONES['both'][2 if (i // 5) % 2 else 1], al)
        if v < .12: gem(p, cx, cy - 4, 19, 'both', True); disc(p, cx, cy - 4, 11, TONES['both'][3], .9)
        else: power(p, cx, cy - 4 - round(math.sin(t * 2.2)), 'bell choir', 2, True, t, 0, 3, glow=True)
        if v < .7:
            g = random.Random(int(t * 12)); [bolt(p, cx, cy - 4, g.uniform(0, 6.28), 18, g, TONES['both']) for _ in range(3)]
        if v > .3: p.text(cx, cy + 32, 'Bell Choir', WHITE, NAME, middle=True); p.text(cx, cy + 51, SAYS['bell choir'], PALE, middle=True)
    return p.out(BOX, K)
if __name__ == '__main__':
    w, h = (BOX[2] - BOX[0]) * K, (BOX[3] - BOX[1]) * K
    f = subprocess.Popen(['ffmpeg', '-y', '-loglevel', 'error', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', f'{w}x{h}', '-r', str(FPS), '-i', '-', '-c:v', 'libx264', '-crf', '17', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', sys.argv[1]], stdin=subprocess.PIPE)
    for i in range(int(SEC * FPS)): f.stdin.write(frame(i / FPS).tobytes())
    f.stdin.close(); f.wait()
    S = Image.new('RGB', (w * 2 // 2, h * 2 // 2 * 2 // 2)); S = Image.new('RGB', (w, h)); 
    for i, t in enumerate((.8, 1.95, 2.25, 3.6)): S.paste(frame(t).resize((w // 2, h // 2)), (i % 2 * w // 2, i // 2 * h // 2))
    S.save(sys.argv[1].replace('.mp4', ' frames.png'))
