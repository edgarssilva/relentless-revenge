"""Three moments of eight level-ups on one sheet, LU 1 to LU 8. The clips belong to their makers and stay out of git.
Needs yt-dlp and ffmpeg: PYTHONDONTWRITEBYTECODE=1 uv run -q --with pillow python references.py [folder with clips]"""
import glob, io, os, subprocess, sys
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, '..', '..', '..', 'Media', 'References', 'Level up')
CLIPS = sys.argv[1] if len(sys.argv) > 1 else os.path.join(OUT, 'clips')
# Code, game, what it does, video, three moments in seconds, middle of the hero and height of the cut as parts of the picture.
ITEMS = [
    ('LU 1', 'World of Warcraft', 'Streaks up, then a wisp', 'NhoVVN9Btgs', (7.35, 7.6, 7.95), (.485, .42), .5),
    ('LU 2', 'ZY VFX pack', 'Ribbons, lines and sparks', 'n0JWaCo_N_k', (2.0, 2.9, 3.4), (.5, .5), 1),
    ('LU 3', 'MapleStory, old', 'Pale lines out of the floor', '3f8FSo5ApRM', (3.6, 4.0, 5.4), (.55, .48), .55),
    ('LU 4', 'Ragnarok Online 2', 'A pillar, over in 0.8 s', 'fuv1N2Ugi5k', (4.1, 4.5, 4.8), (.54, .5), .8),
    ('LU 5', 'Dark Souls 3', 'A small light, no words', 'GtMry-2QxpY', (14.8, 15.0, 15.3), (.55, .62), .6),
    ('LU 6', 'Diablo 3', 'Flash, ring, words that stay', '9pWbwluYIF8', (37.8, 38.1, 38.5), (.42, .38), .7),
    ('LU 7', 'WildStar', 'The word itself is the effect', 'zF0QLS9KbfY', (17.7, 18.0, 18.8), (.47, .42), .85),
    ('LU 8', 'Path of Exile 2', 'Fills the screen', '3ygB-UYB7yo', (4.75, 5.0, 5.4), (.5, .45), .9),
]
PAPER, INK, SOFT = (244, 243, 239), (28, 28, 30), (105, 104, 100)
W, H, GAP = 300, 300, 16

def clip(video):
    if not glob.glob(f'{CLIPS}/{video}.*'):
        os.makedirs(CLIPS, exist_ok=True)
        subprocess.run(['yt-dlp', '-q', '-f', 'bv*[height<=720]', '-o', f'{CLIPS}/%(id)s.%(ext)s', f'https://youtu.be/{video}'], check=True)
    return glob.glob(f'{CLIPS}/{video}.*')[0]

def moment(file, second, middle, tall):
    png = subprocess.run(['ffmpeg', '-v', 'error', '-ss', str(second), '-i', file, '-frames:v', '1', '-f', 'image2pipe', '-c:v', 'png', '-'], capture_output=True, check=True).stdout
    im = Image.open(io.BytesIO(png)).convert('RGB'); half = tall*im.height/2
    x, y = middle[0]*im.width, min(max(middle[1]*im.height, half), im.height - half)
    return im.crop([round(v) for v in (x - half, y - half, x + half, y + half)]).resize((W, H), Image.LANCZOS)

big, small = ImageFont.load_default(24), ImageFont.load_default(18)
wide = 3*W + 8
sheet = Image.new('RGB', (2*wide + 3*GAP, GAP + 4*(H + 66 + GAP)), PAPER); draw = ImageDraw.Draw(sheet)
for n, (code, who, what, video, seconds, middle, tall) in enumerate(ITEMS):
    x, y = GAP + n % 2*(wide + GAP), GAP + n//2*(H + 66 + GAP)
    for i, second in enumerate(seconds): sheet.paste(moment(clip(video), second, middle, tall), (x + i*(W + 4), y))
    draw.text((x, y + H + 6), f'{code}  {who}', font=big, fill=INK); draw.text((x, y + H + 36), what, font=small, fill=SOFT)
os.makedirs(OUT, exist_ok=True); sheet.save(os.path.join(OUT, 'Level ups.jpg'), quality=88)
