#!/bin/bash
# nhip.sh <thư mục ra> <hạt...> : chạy ba kiểu người chơi, mỗi hạt một lần, hai việc cùng lúc; in ngày xong chương 25 và vài mốc
D=$1; shift; mkdir -p $D; L=$(mktemp)
for h in "$@"; do for k in vua:75 cham:60 luoi:130; do echo "${k%%:*} ${k##*:} $h" >> $L; done; done
xargs -P 2 -L 1 bash -c 'MP_KIEU=$0 MP_NGAY=$1 MP_HAT=$2 '"${MP_BAN:-/tmp/mp_test}"' mo_phong --ignored --nocapture > '"$D"'/$0$2.txt 2>&1' < $L
for f in $D/*.txt; do printf "%-12s" $(basename $f .txt); for c in 5 10 15 20 25; do printf " ch%s %6s" $c "$(grep -E "^chương +$c xong" $f | sed -E 's/.*xong ngày +([0-9.]+).*/\1/')"; done; printf "  thử nhiều nhất %s\n" "$(grep -oE 'thử boss +[0-9]+' $f | grep -oE '[0-9]+' | sort -n | tail -1)"; done
