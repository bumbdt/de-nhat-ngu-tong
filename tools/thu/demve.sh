#!/bin/bash
# demve.sh <game> trang[:ENV=..,ENV=..] ... : số lệnh vẽ trung bình mỗi khung (NGU_DEM)
G=$1; shift; D=/tmp/demve_$$; mkdir -p $D; cd $D
for c in "$@"; do p=${c%%:*}; e=""; [[ "$c" == *:* ]] && e=$(echo ${c#*:} | tr ',' ' '); rm -f save_* nhatky*; r=$(env DISPLAY=:8 NGU_W=600 NGU_H=1268 NGU_DEMO=1 NGU_SEED=5 NGU_SHOT=$D/o.png NGU_DEM=1 NGU_FRAMES=${FR:-30} NGU_PANEL=$p NGU_KT=2 NGU_HOUR=14 $e timeout 60 $G 2>/dev/null | grep "^VE"); echo "$c: $r"; done; rm -rf $D
