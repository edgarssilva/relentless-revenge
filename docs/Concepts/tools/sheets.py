"""Contact sheets for a round, plus the silhouette and game-size check."""
import os, sys, numpy as np
from PIL import Image
from sketch import paper
import player_round_01 as P
from parts import tag

OUT = P.OUT; DOCS = os.path.join(os.path.dirname(__file__), '..', '..')

def sheet(names, cols, w, out, gap=10):
    im = [Image.open(os.path.join(OUT, n + '.png')) for n in names]
    h = round(w*im[0].height/im[0].width); rows = -(-len(im)//cols)
    s = Image.new('L', (cols*w + (cols+1)*gap, rows*h + (rows+1)*gap), 244)
    for i, m in enumerate(im): s.paste(m.resize((w, h), Image.LANCZOS), (gap + (i % cols)*(w+gap), gap + (i//cols)*(h+gap)))
    s.save(os.path.join(OUT, out), optimize=True)

def small():
    """Top: outline only. Bottom: about 68 px tall, the size of the player in game, shown at 3x."""
    floor = Image.open(os.path.join(DOCS, 'Archive/player-concepts/scarf/outfits/arena-floor.png')).convert('L')
    cw, n = 272, len(P.FIG); W = cw*n//2; H = 330
    s = Image.fromarray(paper(W, 4*H, 3).astype(np.uint8))
    from PIL import ImageDraw, ImageFont
    d = ImageDraw.Draw(s); f = ImageFont.load_default(24)
    for i, k in enumerate(P.FIG):
        L, A = P.draw(k).image(); x, y = (i % 6)*cw, (i//6)*2*H
        a = Image.fromarray((A*255).astype(np.uint8))
        b = a.crop((a.width//2 - 370, 70, a.width//2 + 370, a.height - 20))
        q = b.resize((cw, round(b.height*cw/b.width)), Image.LANCZOS); s.paste(24, (x, y + 28), q)
        m = 68/(100*6.1); sz = (round(a.width*m), round(a.height*m))
        sa = np.asarray(a.resize(sz, Image.BOX)).astype(float)/255; sl = np.asarray(Image.fromarray(L.astype(np.uint8)).resize(sz, Image.BOX)).astype(float)
        fl = np.asarray(floor.resize((max(cw//3, floor.width), max(H//3, floor.height)))).astype(float)[:H//3, :cw//3]
        cell = fl.copy(); hh, ww = min(sz[1], cell.shape[0]), min(sz[0], cell.shape[1]); ox = (sz[0]-ww)//2; oy = sz[1]-hh
        aa = (sa[oy:oy+hh, ox:ox+ww] > .45); cc = sl[oy:oy+hh, ox:ox+ww]/np.maximum(sa[oy:oy+hh, ox:ox+ww], .05)
        px = (cell.shape[1]-ww)//2; reg = cell[-hh:, px:px+ww]; reg[aa] = np.round(np.clip(cc, 0, 255)/24)[aa]*24
        s.paste(Image.fromarray(np.clip(cell, 0, 255).astype(np.uint8)).resize((cell.shape[1]*3, cell.shape[0]*3), Image.NEAREST), (x, y + H))
        d.text((x + 10, y + 6), k, font=f, fill=30)
    s.save(os.path.join(OUT, 'Silhouettes.png'), optimize=True)

sheet([f'P{i}' for i in range(1, 13)], 4, 640, 'Lineup.png'); sheet([f'H{i}' for i in range(1, 13)], 4, 520, 'Heads.png')
sheet([f'D{i}' for i in range(1, 13)], 4, 460, 'Daggers.png'); sheet([f'G{i}' for i in range(1, 9)], 2, 1000, 'Power.png'); small()
