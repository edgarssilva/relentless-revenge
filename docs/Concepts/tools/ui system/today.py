"""The menu as it is now, whole screen and up close. Same python as options.py."""
from options import *
im = Image.open(WORK / 'shots/run/0720.png').convert('RGB'); s = Image.new('RGB', (1960, 776), INK)
def head(x, t): m = mask(t); s.paste(WHITE, (x + 5, 4), m.resize((m.width * 3, m.height * 3), 0))
head(0, 'Your whole screen'); s.paste(im.resize((1280, 720), Image.LANCZOS), (0, 56)); head(1300, 'Up close')
s.paste(im.crop((1000, 456, 1330, 816)).resize((660, 720), 0), (1300, 56)); s.save(OUT / 'Today.png')
