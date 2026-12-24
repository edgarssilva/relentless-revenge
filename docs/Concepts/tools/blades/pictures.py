"""pictures.py out-folder : the pictures of the round, from the filmed frames"""
import sys; from PIL import Image,ImageDraw,ImageFont
O=sys.argv[1]; f=ImageFont.truetype('/usr/share/fonts/noto/NotoSans-Bold.ttf',26) if __import__('os').path.exists('/usr/share/fonts/noto/NotoSans-Bold.ttf') else ImageFont.load_default(26)
def sheet(name,L,cols,half,size,dy=0):
    r=(len(L)+cols-1)//cols; s=Image.new('RGB',(cols*size+(cols-1)*8,r*(size+44)),(20,20,22)); d=ImageDraw.Draw(s)
    for i,(t,q) in enumerate(L):
        a,k,*o=q.split(':'); ox,oy=map(int,o[0].split(',')) if o else (0,0); im=Image.open(f'shots/{a}/{int(k):04d}.png').convert('RGB').crop((1280-half+ox,720-half+oy,1280+half+ox,720+half+oy)).resize((size,size),0)
        x,y=i%cols*(size+8),i//cols*(size+44); s.paste(im,(x,y+40)); d.text((x+6,y+3),t,font=f,fill=(230,232,240))
    s.save(f'{O}/{name}'); print(name,s.size)
sheet('Moves in the game.png',[('Standing','c_cuts:40'),('Running','c_cuts:22:-20,-20'),('First cut, red','c_cuts:60'),('Second cut, blue','c_cuts:90'),('Third cut, both','c_cuts:126:0,20'),('Flip landing','c_cuts:168:0,-20'),('Dash','c_dash:36:40,0'),('After the dash','c_dash:60:40,0')],4,200,480)
sheet('Revenge.png',[('It starts','c_rev:54'),('First cut','c_rev:204'),('Second cut','c_rev:96'),('Flip landing','c_rev:174')],4,200,480)
sheet('Glow up close.png',[('Standing','c_cuts:40'),('Second cut','c_cuts:96:-20,20'),('Revenge','c_rev:120')],3,160,640)
Image.open('shots/c_fight/0264.png').convert('RGB').resize((1280,720),Image.BOX).save(f'{O}/Whole screen.png'); Image.open('pic/see2.png').convert('RGB').save(f'{O}/The models.png')
