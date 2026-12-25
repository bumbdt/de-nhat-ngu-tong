#!/bin/bash
# giong.sh "<env A>" <game A> "<env B>" <game B> trang[:ENV=..,ENV=..] ... : chụp đứng giờ (NGU_DUNG) bằng hai cách rồi so từng điểm ảnh
EA=$1; GA=$2; EB=$3; GB=$4; shift 4; D=${RA:-/tmp/giong}; mkdir -p $D; cd $D
ch() { rm -f save_* nhatky*; env DISPLAY=:8 NGU_DUNG=1 NGU_W=600 NGU_H=1268 NGU_DEMO=1 NGU_SEED=5 NGU_SHOT=$D/$1.png NGU_FRAMES=${FR:-30} NGU_PANEL=$2 NGU_KT=${KT:-2} NGU_HOUR=${GIO:-14} $3 $4 timeout 90 $5 >/dev/null 2>&1; }
n=0; for c in "$@"; do n=$((n+1)); p=${c%%:*}; e=""; [[ "$c" == *:* ]] && e=$(echo ${c#*:} | tr ',' ' '); ch a$n $p "$e" "$EA" $GA; ch b$n $p "$e" "$EB" $GB; python3 - $D $n "$c" <<'PY'
import sys, cv2, numpy as np
D,n,c=sys.argv[1:4]; x,y=(cv2.imread(f'{D}/{k}{n}.png').astype(np.int16) for k in 'ab'); q=np.abs(x-y).max(2); print(f'{n:>3} {c}: lệch hơn 2 mức {(q>2).mean()*100:.3f}% điểm, hơn 8 mức {(q>8).mean()*100:.3f}%, lớn nhất {q.max()}')
PY
done
