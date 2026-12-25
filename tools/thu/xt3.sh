#!/bin/bash
# như xt.sh nhưng luôn xếp ba ảnh một hàng: xt3.sh <ra.jpg> "giây" trang...
RA=$1; rm -f /tmp/xt3_tam.jpg; bash /home/claude/rt/xt.sh /tmp/xt3_tam.jpg "${@:2}" >/dev/null 2>&1; python3 - "$RA" $(( $# - 2 )) <<'PY'
import sys
from PIL import Image
im=Image.open('/tmp/xt3_tam.jpg'); n=int(sys.argv[2]); w,h=im.size
if n<=5: im.save(sys.argv[1],quality=88); print(im.size); sys.exit()
H=h//n; c=3; C=Image.new('RGB',(w*c,H*(-(-n//c))))
for i in range(n): C.paste(im.crop((0,i*H,w,(i+1)*H)),((i%c)*w,(i//c)*H))
C.save(sys.argv[1],quality=86); print(C.size)
PY
