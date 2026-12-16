#!/bin/bash
# Vá cho cargo-quad-apk 0.1.4 chạy với NDK r25 và Java mới.
# Cần: ANDROID_HOME, NDK_HOME. Tạo lối tắt java/javac ở $HOME/jshim/bin (đưa lên đầu PATH khi build).
set -e
B="$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
CL=$(ls -d "$NDK_HOME"/toolchains/llvm/prebuilt/linux-x86_64/lib64/clang/*/lib/linux | head -1)
for p in aarch64-linux-android arm-linux-androideabi armv7a-linux-androideabi; do
  for t in ar ranlib strip readelf nm objcopy objdump size strings; do ln -sf llvm-$t "$B/$p-$t"; done
done
printf '#!/bin/sh\nexec "%s/ld.lld" "$@" -L"%s/aarch64"\n' "$B" "$CL" > "$B/aarch64-linux-android-ld"
printf '#!/bin/sh\nexec "%s/ld.lld" "$@" -L"%s/arm"\n' "$B" "$CL" > "$B/arm-linux-androideabi-ld"
chmod +x "$B/aarch64-linux-android-ld" "$B/arm-linux-androideabi-ld"
J="$HOME/jshim"; mkdir -p "$J/bin"
ln -sf "$ANDROID_HOME/platforms/android-33/android.jar" "$J/rt.jar"
JB="${JAVA_HOME:+$JAVA_HOME/bin/}"
printf '#!/bin/sh\nif [ "$1" = "-verbose" ] && [ $# -eq 1 ]; then echo "[Opened %s/rt.jar]"; exit 0; fi\nexec %sjava "$@"\n' "$J" "$JB" > "$J/bin/java"
printf '#!/bin/sh\nfor a in "$@"; do case "$a" in 1.7) a=8;; esac; set -- "$@" "$a"; shift; done\nexec %sjavac -nowarn "$@"\n' "$JB" > "$J/bin/javac"
chmod +x "$J/bin/java" "$J/bin/javac"
echo "Đã vá xong: $B, $J"
