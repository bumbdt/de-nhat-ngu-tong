#!/bin/bash
# chụp Xuất Thế Kiếp / trang bất kỳ theo giây: xt.sh <ra.jpg> "giây ..." trang[:ENV=..,ENV=..] ...
RA=$1; GI=$2; shift 2; D=/tmp/xt_$$; mkdir -p $D; cd $D; G=${G:-/home/claude/tg124/release/game}; pgrep -f "Xvfb :8 " >/dev/null || (Xvfb :8 -screen 0 1300x2100x24 >/dev/null 2>&1 &); sleep 0.6; F=""; n=0
for c in "$@"; do p=${c%%:*}; e=""; [[ "$c" == *:* ]] && e=$(echo ${c#*:} | tr ',' ' '); n=$((n+1)); for s in $GI; do rm -f save_* nhatky*; o=$D/$n-$p-$s.png; env DISPLAY=:8 NGU_W=${W:-420} NGU_H=${H:-900} NGU_DEMO=1 NGU_SEED=${S:-5} NGU_SHOT=$o NGU_PANEL=$p NGU_KT=$s NGU_FRAMES=${FR:-4} NGU_HOUR=${GIO:-14} $e timeout 60 $G >/tmp/xt.log 2>&1 || tail -3 /tmp/xt.log; F="$F $o"; done; done
python3 - "$RA" $(echo $GI | wc -w) $F <<'PY'
import sys
from PIL import Image, ImageDraw
ra,c=sys.argv[1],int(sys.argv[2]); F=sys.argv[3:]; ims=[(f.split('/')[-1][:-4],Image.open(f).convert('RGB')) for f in F]; w,h=ims[0][1].size
if len(ims)<=5: c=len(ims)
q=min(1.0,1900/(w*c)); W,H=int(w*q),int(h*q); C=Image.new('RGB',(c*W,-(-len(ims)//c)*H)); d=ImageDraw.Draw(C)
for i,(t,m) in enumerate(ims): x,y=i%c*W,i//c*H; C.paste(m.resize((W,H),Image.LANCZOS),(x,y)); d.text((x+5,y+4),t,fill=(255,255,90))
C.save(ra,quality=88); print(C.size)
PY
rm -rf $D
