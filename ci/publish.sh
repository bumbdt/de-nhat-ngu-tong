#!/bin/bash
# Đăng APK lên nhánh update nếu version_code mới hơn bản đang phát hành.
set -e
CODE=$(grep -m1 '^version_code' Cargo.toml | grep -o '[0-9]\+')
NAME=$(grep -m1 '^version_name' Cargo.toml | sed 's/.*"\(.*\)".*/\1/')
REPO="${GITHUB_REPOSITORY:-bumbdt/de-nhat-ngu-tong}"
CUR=$(curl -fsSL "https://raw.githubusercontent.com/$REPO/update/version.json" | python3 -c 'import json,sys;print(json.load(sys.stdin)["code"])' || echo 0)
echo "Bản đang phát hành: $CUR, bản vừa build: $CODE ($NAME)"
if [ "$CODE" -le "$CUR" ]; then echo "Không đăng: version_code chưa tăng."; exit 0; fi
git config --global user.name "github-actions"; git config --global user.email "actions@github.com"
rm -rf /tmp/upd && git clone -q --branch update --depth 1 "https://x-access-token:${GITHUB_TOKEN}@github.com/$REPO.git" /tmp/upd
APK="DeNhatNguTong-$NAME.apk"
cd /tmp/upd && git rm -q --ignore-unmatch DeNhatNguTong-*.apk && cd - >/dev/null
cp target/android-artifacts/release/apk/game.apk "/tmp/upd/$APK"
python3 - "$CODE" "$NAME" "$REPO" "$APK" <<'PY'
import json,sys
code,name,repo,apk=sys.argv[1:]
notes=open('ci/notes.txt',encoding='utf-8').read().strip()
json.dump({"code":int(code),"name":name,"apk":f"https://raw.githubusercontent.com/{repo}/update/{apk}","notes":notes},open('/tmp/upd/version.json','w',encoding='utf-8'),ensure_ascii=False,indent=1)
PY
cd /tmp/upd && git add -A && git commit -qm "Bản $NAME" && git push -q origin update
echo "Đã đăng bản $NAME lên kênh cập nhật."
