#!/bin/bash
# khoe.sh <ra.jpg> <số cột> "Tựa|trang:ENV=..,ENV=..|giây" ... : ghép ảnh sạch có tựa để gửi người chơi
RA=$1; COT=$2; shift 2; D=/tmp/khoe_$$; mkdir -p $D; cd $D; G=${G:-/home/claude/tg125/release/game}; pgrep -f "Xvfb :8 " >/dev/null || (Xvfb :8 -screen 0 1300x2100x24 >/dev/null 2>&1 &); sleep 0.5; n=0; : > ds.txt
for c in "$@"; do IFS='|' read -r tua tr gi <<< "$c"; p=${tr%%:*}; e=""; [[ "$tr" == *:* ]] && e=$(echo ${tr#*:} | tr ',' ' '); n=$((n+1)); rm -f save_* nhatky*; env DISPLAY=:8 NGU_W=${W:-600} NGU_H=${H:-1268} NGU_DEMO=1 NGU_SEED=${S:-5} NGU_SHOT=$D/$n.png NGU_PANEL=$p NGU_KT=${gi:-9} NGU_FRAMES=${FR:-40} NGU_HOUR=${GIO:-14} $e timeout 90 $G >/tmp/khoe.log 2>&1; echo "$n.png|$tua" >> ds.txt; done
python3 - "$RA" $COT <<'PY'
import sys
from PIL import Image, ImageDraw, ImageFont
ra,c=sys.argv[1],int(sys.argv[2]); L=[l.rstrip('\n').split('|') for l in open('ds.txt')]; ims=[Image.open(a).convert('RGB') for a,_ in L]; w,h=ims[0].size; le,dau=18,66
import glob
f=ImageFont.truetype('/home/claude/de-nhat-ngu-tong/assets/'+[x for x in __import__('os').listdir('/home/claude/de-nhat-ngu-tong/assets') if x.lower().endswith('.ttf')][0],34)
hg=-(-len(ims)//c); C=Image.new('RGB',(c*(w+le)+le,hg*(h+dau+le)+le),(9,24,29)); d=ImageDraw.Draw(C)
for i,m in enumerate(ims): x=le+i%c*(w+le); y=le+i//c*(h+dau+le); C.paste(m,(x,y+dau)); t=L[i][1]; tw=d.textlength(t,font=f); d.text((x+(w-tw)/2,y+10),t,font=f,fill=(255,224,150))
q=min(1.0,1500/C.width); C=C.resize((int(C.width*q),int(C.height*q)),Image.LANCZOS); C.save(ra,quality=88); print(C.size)
PY
rm -rf $D
