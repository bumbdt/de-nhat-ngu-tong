# bot bấm thật: mỗi lượt một thư mục lưu riêng
G=${G:-/tmp/game_bot}; sd=$1; n=$2; shift 2; d=/tmp/bot$sd; rm -rf $d; mkdir -p $d; cd $d
env PATH=/tmp/xd:$PATH DISPLAY=:7 NGU_W=${BW:-840} NGU_H=${BH:-1720} NGU_BOT=$n NGU_BOT_X=1 NGU_SEED=$sd NGU_RICH=1 "$@" timeout 560 $G > out.log 2>&1; echo "thoát $?"; grep -E "BUG|== Bot" out.log | tail -5 | cut -c1-300; grep -h "LỖI" nhatky*.txt | sort | uniq -c | head; grep -h "Nạp" nhatky.txt
