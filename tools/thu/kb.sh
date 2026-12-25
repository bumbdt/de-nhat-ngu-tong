#!/bin/bash
# bấm thử theo kịch bản rồi ghép ảnh: kb.sh <ra.jpg> "<kịch bản>" [ENV=..]
RA=$1; K=$2; shift 2; D=$(mktemp -d /tmp/kbtest.XXXX); G=${G:-/home/claude/tg125/release/game}; pgrep -f "Xvfb :8 " >/dev/null || (Xvfb :8 -screen 0 1300x2100x24 >/dev/null 2>&1 &); sleep 0.5
[ -n "$LUU" ] && cp "$LUU" $D/save_denhatngutong2.json # LUU=<tệp>: bắt đầu từ một bản lưu có sẵn
(cd $D; env PATH=/tmp/xd:$PATH DISPLAY=:8 NGU_W=${W:-600} NGU_H=${H:-1268} NGU_SEED=${S:-5} NGU_BOT=${N:-8000} NGU_BOT_X=1 NGU_KB="$K" "$@" timeout ${TG:-400} $G > out.log 2>&1; grep -E "KB|BUG|panic" out.log | cut -c1-240 | head -60; grep -h "LỖI\|CẢNH" nhatky*.txt | head)
python3 - $D $RA <<'PY'
import glob,sys
from PIL import Image, ImageDraw
D,ra=sys.argv[1:3]; F=sorted(glob.glob(D+'/kb*.png')); ims=[Image.open(f).convert('RGB') for f in F]
w,h=ims[0].size; q=300/w; W,H=300,int(h*q); n=len(ims); c=6; C=Image.new('RGB',(c*W,-(-n//c)*H)); d=ImageDraw.Draw(C)
for i,m in enumerate(ims): C.paste(m.resize((W,H),Image.LANCZOS),(i%c*W,i//c*H)); d.text((i%c*W+5,i//c*H+5),F[i][-6:-4],fill=(255,255,90))
C.save(ra,quality=88); print(len(ims),C.size,D)
PY
