"""A 640 x 360 pixel canvas for UI sketches. Shapes only, never characters."""
import math, random
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

DOCS = Path(__file__).resolve().parents[2]
FONT = ImageFont.truetype(str(DOCS.parent / 'assets/BitPotionExt.ttf'), 16)
C = lambda h: tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))
INK, NIGHT, DUSK, GRAY = C('140019'), C('21182E'), C('35283F'), C('504057')
BLOOD = [C('541522'), C('9C2633'), C('EA3B42'), C('FF7770')]
ICE = [C('202C59'), C('293F7E'), C('3F5CB3'), C('5D7EE0'), C('9CB6F4'), C('D1DFFF')]
GOLD = [C('4B2720'), C('99421E'), C('E47C29'), C('FFB343'), C('FFE6A2')]
WHITE = (255, 255, 255)
ICONS = {
 'blade': ['........##', '.......###', '......###.', '.....###..', '....###...', '.#.###....', '..###.....', '..##......', '.#..#.....', '#.........'],
 'hook': ['##........', '##........', '..#.......', '...#......', '....#..#..', '....#...#.', '....#...##', '....#...##', '.....#.##.', '......##..'],
 'drop': ['....#.....', '....##....', '...###....', '...####...', '..######..', '.#######..', '.########.', '.##.#####.', '..######..', '...####...'],
 'dash': ['#...#.....', '.#...#....', '..#...#...', '...#...#..', '....#...#.', '....#...#.', '...#...#..', '..#...#...', '.#...#....', '#...#.....'],
 'hands': ['.#..#..#..', '.#..#..#..', '.#..#..#..', '..#..#..#.', '..#..#..#.', '..#..#..#.', '...#..#..#', '...#..#..#', '...#..#..#', '..........'],
}

class Art:
    def __init__(self, base=None):
        self.base = Image.open(base).convert('RGB') if base else None
        self.im = Image.new('RGBA', (640, 360), (0, 0, 0, 0)); self.d = self.im.load()
    def dot(self, x, y, c, a=255):
        x, y = int(x), int(y)
        if 0 <= x < 640 and 0 <= y < 360: self.d[x, y] = (*c[:3], a)
    def rect(self, x, y, w, h, c, a=255):
        for j in range(int(y), int(y + h)):
            for i in range(int(x), int(x + w)): self.dot(i, j, c, a)
    def frame(self, x, y, w, h, c):
        self.rect(x, y, w, 1, c); self.rect(x, y + h - 1, w, 1, c); self.rect(x, y, 1, h, c); self.rect(x + w - 1, y, 1, h, c)
    def line(self, x0, y0, x1, y1, c, t=1):
        n = int(max(abs(x1 - x0), abs(y1 - y0), 1))
        for k in range(n + 1): self.rect(round(x0 + (x1 - x0) * k / n), round(y0 + (y1 - y0) * k / n), t, t, c)
    def poly(self, pts, c, a=255):
        m = Image.new('1', (640, 360)); ImageDraw.Draw(m).polygon(pts, fill=1)
        self.im.paste((*c, a), (0, 0), m)
    def blob(self, x, y, r, c, seed=1, rough=.25, squash=1.):
        g = random.Random(seed); w = [g.uniform(1 - rough, 1 + rough) for _ in range(11)]
        for j in range(-int(r * 1.5) - 1, int(r * 1.5) + 2):
            for i in range(-int(r * 1.5) - 1, int(r * 1.5) + 2):
                t = (math.atan2(j, i) / math.tau % 1) * 11; k = int(t); q = w[k] + (w[(k + 1) % 11] - w[k]) * (t - k)
                if math.hypot(i, j / squash) < r * q: self.dot(x + i, y + j, c)
    def text(self, x, y, s, c, edge=INK, scale=1, slant=0., middle=False):
        w = round(FONT.getlength(s)) + 2; m = Image.new('L', (w, 16)); d = ImageDraw.Draw(m); d.fontmode = '1'; d.text((1, 0), s, font=FONT, fill=255)
        m = m.resize((w * scale, 16 * scale), 0); p = m.load()
        if middle: x -= m.width // 2
        for col, moves in ((edge, [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1)] if edge else []), (c, [(0, 0)])):
            for dx, dy in moves:
                for j in range(m.height):
                    for i in range(m.width):
                        if p[i, j]: self.dot(x + i + dx + int((m.height - j) * slant), y + j + dy, col)
        return m.width
    def icon(self, name, x, y, c):
        for j, row in enumerate(ICONS[name]):
            for i, v in enumerate(row):
                if v == '#': self.dot(x + i, y + j, c)
    def face(self, x, y, tones, only=None):
        data = (Path(__file__).parent / 'ui_face.bin').read_bytes()
        for n in range(900):
            i, j = n % 30, n // 30; tone, on = data[n * 2], data[n * 2 + 1]
            if on and (only is None or only(i, j)): self.dot(x + i, y + j, tones[tone])
    def out(self, k=2):
        b = self.base.resize((640 * k, 360 * k), 0); o = self.im.resize(b.size, 0); b.paste(o, (0, 0), o); return b
