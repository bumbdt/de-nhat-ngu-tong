# ghepanh.py <ra.jpg> <số cột> "Tựa|tệp.png" ... : ghép ảnh có sẵn, mỗi ảnh một tựa (cùng kiểu với khoe.sh)
import sys,os
from PIL import Image, ImageDraw, ImageFont
ra,c=sys.argv[1],int(sys.argv[2]); L=[a.split('|') for a in sys.argv[3:]]; ims=[Image.open(f).convert('RGB') for _,f in L]; w,h=ims[0].size; le,dau=18,66
A='/home/claude/de-nhat-ngu-tong/assets/'; f=ImageFont.truetype(A+[x for x in os.listdir(A) if x.lower().endswith('.ttf')][0],34)
hg=-(-len(ims)//c); C=Image.new('RGB',(c*(w+le)+le,hg*(h+dau+le)+le),(9,24,29)); d=ImageDraw.Draw(C)
for i,m in enumerate(ims): x=le+i%c*(w+le); y=le+i//c*(h+dau+le); C.paste(m,(x,y+dau)); t=L[i][0]; tw=d.textlength(t,font=f); d.text((x+(w-tw)/2,y+10),t,font=f,fill=(255,224,150))
q=min(1.0,1500/C.width); C=C.resize((int(C.width*q),int(C.height*q)),Image.LANCZOS); C.save(ra,quality=88); print(C.size)
