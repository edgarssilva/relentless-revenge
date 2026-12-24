import sys; from PIL import Image, ImageDraw
out,n=sys.argv[1],int(sys.argv[2]); F=[Image.open(f'{out}.{r}.png').convert('RGB') for r in range(n)]; s=Image.new('RGB',(F[0].width,sum(f.height for f in F))); y=0
for f in F: s.paste(f,(0,y)); y+=f.height
d=ImageDraw.Draw(s)
for i,t in enumerate(sys.argv[3].split(',')): d.text((i*F[0].width//len(sys.argv[3].split(','))+6,4),t,fill=(255,230,90))
s.save(out)
