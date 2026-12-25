#!/bin/bash
# chaybot2.sh <số khung> <hạt...>: cửa sổ nhỏ nên vẽ nhanh, bấm được nhiều gấp mấy lần
N=$1; shift; pgrep -f "Xvfb :7 " >/dev/null || (setsid Xvfb :7 -screen 0 1000x1900x24 >/dev/null 2>&1 &); sleep 1.5
export BW=420 BH=880; for s in "$@"; do bash /tmp/bot_t.sh $s $N; done; echo xong
