"""Contact sheets for player round 02: the lineup, and every design at game size on the arena floor."""
import os, sys, numpy as np
from PIL import Image, ImageDraw, ImageFont
import player_round_02 as P

OUT = P.OUT; DOCS = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..'); B = '/usr/share/fonts/liberation/LiberationSans-Bold.ttf'
NAMES = list(P.FIG)

def lineup(names, out, cols=4, w=640, gap=8):
    im = [Image.open(os.path.join(OUT, n + '.png')).convert('RGB') for n in names]; h = round(w*im[0].height/im[0].width); rows = -(-len(im)//cols)
    s = Image.new('RGB', (cols*w + (cols+1)*gap, rows*h + (rows+1)*gap), (244,)*3)
    for i, m in enumerate(im): s.paste(m.resize((w, h), Image.LANCZOS), (gap + i % cols*(w+gap), gap + i//cols*(h+gap)))
    s.save(os.path.join(OUT, out), optimize=True)

def floor(w, h):
    """Grow the small floor capture to w x h by joining copies along their least visible seam. Same pixel size as the game."""
    p = np.asarray(Image.open(os.path.join(DOCS, 'Archive/player-concepts/scarf/outfits/arena-floor.png')).convert('RGB')).astype(float)
    m = (p[..., 0] > p[..., 1] + 4) & (p[..., 2] > p[..., 1] + 14); L = p.mean(-1); p[m] = np.stack([L*1.1, L*1.23, L*1.44], -1)[m]      # no curse stains, only stone
    def join(a, b, o):                                             # b goes right of a, sharing o columns
        e = ((a[:, -o:] - b[:, :o])**2).sum(-1); c = e.copy()
        for y in range(1, len(c)): q = np.pad(c[y-1], 1, constant_values=1e12); c[y] += np.minimum(np.minimum(q[:-2], q[1:-1]), q[2:])
        x = int(c[-1].argmin()); cost = c[-1].min(); k = np.zeros(e.shape, bool)
        for y in range(len(c) - 1, -1, -1): k[y, x:] = True; x = min(max(0, x-1), o-3) + int(c[y-1, max(0, min(x-1, o-3)):][:3].argmin()) if y else x
        return cost, np.concatenate([a[:, :-o], np.where(k[..., None], b[:, :o], a[:, -o:]), b[:, o:]], 1)
    def grow(a, n):
        H, W = a.shape[:2]; best = None
        for dy in range(0, H//4):
            for o in range(24, W - (n - W) + 1, 2):
                for t, u in ((a[dy:], a[:H-dy]), (a[:H-dy], a[dy:])):
                    c, g = join(t, u, o); c /= H - dy
                    if g.shape[1] >= n and (best is None or c < best[0]): best = (c, g[:, :n])
        return best[1]
    g = grow(p, w + 24); return Image.fromarray(grow(g.transpose(1, 0, 2), h).transpose(1, 0, 2)[:h, :w].astype(np.uint8))

def game(cols=4, cw=148, ch=112, z=4, gap=2):
    """Same height the hero has in game, on the real floor, enlarged."""
    fl = floor(cw, ch); rows = -(-len(NAMES)//cols)
    s = Image.new('RGB', (cols*cw + (cols-1)*gap, rows*ch + (rows-1)*gap), (10, 10, 14)); f = ImageFont.truetype(B, 30)
    for i, n in enumerate(NAMES):
        x0, _, x1, _ = P.bounds(n); a = Image.fromarray(P.pixel(n, w=cw, h=ch, cx=cw/2 - (x0+x1)/2*.68, gy=16)); c = fl.copy()
        d = Image.new('RGBA', (cw, ch), (0,)*4); ImageDraw.Draw(d).ellipse((cw/2 - 26, ch-24, cw/2 + 26, ch-11), fill=(0, 0, 0, 90)); c.paste(d, (0, 0), d); c.paste(a, (0, 0), a); s.paste(c, (i % cols*(cw+gap), i//cols*(ch+gap)))
    s = s.resize((s.width*z, s.height*z), Image.NEAREST); d = ImageDraw.Draw(s)
    for i, n in enumerate(NAMES): d.text((i % cols*(cw+gap)*z + 16, i//cols*(ch+gap)*z + 12), n, font=f, fill=(255, 255, 255), stroke_width=3, stroke_fill=(10, 10, 14))
    s.save(os.path.join(OUT, 'Game size.png'), optimize=True)

if __name__ == '__main__':
    lineup(NAMES, 'Lineup.png'); game()
