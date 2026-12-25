#!/bin/bash
# chaybot3.sh <số khung> <trang,trang,...> <hạt...>: bot đi lần lượt các trang kê sẵn, mỗi trang 300 khung
N=$1; TR=$2; shift 2; pgrep -f "Xvfb :7 " >/dev/null || (setsid Xvfb :7 -screen 0 1000x1900x24 >/dev/null 2>&1 &); sleep 1.5
export BW=420 BH=880 NGU_BOT_TRANG=$TR; for s in "$@"; do bash /tmp/bot_t.sh $s $N; done; echo xong
