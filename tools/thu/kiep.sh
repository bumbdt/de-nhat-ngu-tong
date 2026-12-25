#!/bin/bash
# chụp cảnh độ kiếp: kiep.sh <ra.jpg> "giây giây ..." loại[:đợt[:ENV=..,ENV=..]] ...   (đợt - là từ đầu cảnh, có tụ mây)
RA=$1; KH=$2; shift 2; D=/tmp/kc_$$; mkdir -p $D; cd $D; G=${G:-/home/claude/tg125/release/game}
pgrep -f "Xvfb :8 " >/dev/null || (Xvfb :8 -screen 0 1300x2100x24 >/dev/null 2>&1 &); sleep 0.7
F=""; for c in "$@"; do IFS=: read lk dot e <<< "$c"; e=$(echo "$e" | tr ',' ' '); kc=12; [ "$lk" = 12 ] && kc=18; [ "$lk" = 13 ] && kc=33; [ "$lk" = 14 ] && kc=42; [ "$lk" = hh ] && { e="NGU_KM=1 $e"; lk=0; kc=6; }; v="NGU_LK=$lk NGU_KC=$kc"; [ -n "$dot" ] && [ "$dot" != - ] && v="$v NGU_DOT=$dot"
  for f in $KH; do rm -f save_* nhatky*; t=$D/$lk-$dot-$f.png; env DISPLAY=:8 NGU_W=${W:-420} NGU_H=${H:-900} NGU_DEMO=1 NGU_SEED=${S:-5} NGU_SHOT=$t NGU_PANEL=kiep NGU_FRAMES=${FR:-4} NGU_HOUR=14 NGU_KT=$f $v $e timeout 60 $G >/tmp/kc.log 2>&1 || tail -3 /tmp/kc.log; F="$F $t"; done; done
python3 - "$RA" $(echo $KH | wc -w) $F <<'PY'
import sys
from PIL import Image, ImageDraw
ra,c=sys.argv[1],int(sys.argv[2]); F=sys.argv[3:]; ims=[]
for f in F:
    try: m=Image.open(f).convert('RGB')
    except Exception as e: print(f,e); continue
    ims.append((f.split('/')[-1][:-4],m.crop((0,int(m.height*.05),m.width,int(m.height*.87)))))
w,h=ims[0][1].size; n=len(ims); cot=c
while cot+c<=7 and n>cot*2: cot+=c
q=min(1.0,1900/(w*cot)); W,H=int(w*q),int(h*q); C=Image.new('RGB',(cot*W,-(-n//cot)*H)); d=ImageDraw.Draw(C)
for i,(t,m) in enumerate(ims): x,y=i%cot*W,i//cot*H; C.paste(m.resize((W,H),Image.LANCZOS),(x,y)); d.text((x+5,y+4),t,fill=(255,255,90))
C.save(ra,quality=88); print(C.size)
PY
rm -rf $D
