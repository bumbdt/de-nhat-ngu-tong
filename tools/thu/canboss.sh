#!/bin/bash
# chỉnh lại boss cho khớp SUC_BOSS, sinh lại bảng chiến lực: canboss.sh <cây mã> <thư mục dựng>
R=$1; TD=$2; bash /home/claude/rt/ckk.sh $R $TD test; T=$(ls -t $TD/release/deps/game-* | grep -v '\.d$' | head -1); X=$(timeout 900 $T chinh_boss --ignored --nocapture 2>/dev/null | grep "^CBX" | cut -c5-); echo "$X"; python3 /home/claude/rt/ghi_cbx.py $R "$X"
bash /home/claude/rt/ckk.sh $R $TD test; T=$(ls -t $TD/release/deps/game-* | grep -v '\.d$' | head -1); QD_RA=$R/src/can.rs timeout 1500 $T quy_doi --ignored --nocapture | grep "BOSS"; bash /home/claude/rt/ckk.sh $R $TD test
