"""Real screen borders, cut from public Steam trailers and screenshots, for UI 03.

They belong to their owners and stay out of git. Run this to get them back on another machine:
PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow python ui_border_22.py
"""
import io, subprocess
from concurrent.futures import ThreadPoolExecutor
from PIL import Image, ImageDraw
from ui_kit import *
BIG = ImageFont.truetype(str(DOCS.parent / 'assets/BitPotionExt.ttf'), 48)
CELLS = [
    ('UI 47  Hyper Light Drifter', 'https://video.akamai.steamstatic.com/store_trailers/257850/54302/58d0ce3851e24bc37c2f3cf85a0942756bda27fb/1750497262/hls_264_master.m3u8', 50.62), ('UI 48  Curse of the Dead Gods', 'https://video.akamai.steamstatic.com/store_trailers/1123770/348569/63a2e1a5201ea324bbc3849855a7be87bc6823cb/1750623829/hls_264_master.m3u8', 231.6),
    ('UI 49  SWORN', 'https://video.akamai.steamstatic.com/store_trailers/1763250/824010/21061d662a274a183fd3c94b0e858f64df471bd5/1750733426/hls_264_master.m3u8', 63.0), ('UI 50  Ravenswatch', 'https://video.akamai.steamstatic.com/store_trailers/2071280/830425/7ed10b23996e0b4c0456f564abd9d45f877712be/1750745937/hls_264_master.m3u8', 24.82),
    ('UI 51  Dead Cells', 'https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/588650/ss_65dde6f056018945351e18f55c3481fa2478547b.600x338.jpg', None), ('UI 52  Moonlighter 2', 'https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/2350790/40be1fb7d0bd0fe02c4d579edc53df3b1f95b44e/ss_40be1fb7d0bd0fe02c4d579edc53df3b1f95b44e.600x338.jpg', None),
]
def redness(im):
    # Jumping into a stream is not exact, so look for the frame with the reddest edge.
    t = im.resize((48, 27), Image.BOX); px = t.load()
    r = lambda x, y: px[x, y][0] - (px[x, y][1] + px[x, y][2]) / 2
    edge = [min(r(x, 0), r(x, 26)) for x in range(48)] + [min(r(0, y), r(47, y)) for y in range(27)]
    return sum(edge) / len(edge) - sum(r(x, y) for x in range(16, 32) for y in range(9, 18)) / 144
def cut(c):
    seek = [] if c[2] is None else ['-ss', str(c[2] - 2), '-t', '4']
    raw = subprocess.run(['ffmpeg', '-v', 'error', *seek, '-i', c[1], '-vf', ('' if c[2] is None else 'fps=10,') + 'scale=960:540', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-'], capture_output=True, timeout=90).stdout
    n = 960 * 540 * 3
    return max((Image.frombytes('RGB', (960, 540), raw[i:i + n]) for i in range(0, len(raw) - n + 1, n)), key=redness)
with ThreadPoolExecutor(3) as p: shots = list(p.map(cut, CELLS))
s = Image.new('RGB', (1940, 600 * 3), INK); d = ImageDraw.Draw(s); d.fontmode = '1'
for k, im in enumerate(shots): d.text((k % 2 * 980 + 8, k // 2 * 600 + 2), CELLS[k][0], font=BIG, fill=WHITE); s.paste(im, (k % 2 * 980, k // 2 * 600 + 54))
s.save(DOCS / 'Media/References/UI/Screen borders.jpg', quality=88)
