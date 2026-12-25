#!/bin/bash
# dogio.sh <game> trang[:ENV=..,ENV=..] ... : đo thời gian vẽ mỗi khung trên máy ảo (trừ phần mở game): chạy 20 khung và 100 khung
G=$1; shift; D=/tmp/dogio_$$; mkdir -p $D; cd $D
for c in "$@"; do p=${c%%:*}; e=""; [[ "$c" == *:* ]] && e=$(echo ${c#*:} | tr ',' ' '); T=(); for n in 20 120; do rm -f save_* nhatky*; a=$(date +%s%N); env DISPLAY=:8 NGU_W=600 NGU_H=1268 NGU_DEMO=1 NGU_SEED=5 NGU_SHOT=$D/o.png NGU_PANEL=$p NGU_KT=2 NGU_FRAMES=$n NGU_HOUR=14 $e timeout 200 $G >/dev/null 2>&1; b=$(date +%s%N); T+=($(( (b-a)/1000000 ))); done; echo "$c $(( (T[1]-T[0])/100 )) ms/khung"; done; rm -rf $D
