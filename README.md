# Đệ Nhất Ngư Tông — bản Rust

Game nuôi cá tu tiên viết bằng Rust + macroquad, đóng gói thành APK Android.

## Đợt 1 có gì
- Bể cá với 13 loài, vẽ bằng code (bơi, vẫy đuôi, hoa văn)
- Cho ăn 13 loại mồi theo 4 giai đoạn (Phàm, Linh, Thánh, Hoàng)
- Đói, vui, bệnh (đầy bụng, nấm da, tẩu hỏa nhập ma), thuốc
- Cá nhả hạ thạch, chạm để nhặt
- Lau bể
- Tu luyện tự động, 18 cảnh giới Hạ giới (Khấu Cung → Tiên Đế), đột phá có tỉ lệ thất bại
- Thương hội: mua cá, mồi, thuốc, mở rộng bể (tối đa 20 con)
- Nhiệm vụ, tiến độ khi vắng mặt (tối đa 8 tiếng), tự lưu trên máy

## Tự cập nhật (từ 0.2.0)
Khi mở game, game đọc `version.json` ở nhánh `update` của repo này:
`https://raw.githubusercontent.com/bumbdt/de-nhat-ngu-tong/update/version.json`

    {"code": 2, "name": "0.2.0", "apk": "<link APK>", "notes": "<ghi chú>"}

Nếu `code` lớn hơn versionCode đang cài, game hiện nút Cập nhật, tải APK bằng DownloadManager
rồi mở trình cài của Android (`java/updater_inject.java`, `src/platform.rs`).
Phát hành bản mới: tăng `version` và `version_code` trong `Cargo.toml`, build APK, rồi đưa APK + `version.json` lên nhánh `update`.
APK phải ký cùng khóa với bản cũ thì mới cài đè được (khóa không nằm trong repo).

## Chạy trên máy tính
    cargo run --release

## Build APK
Cần: Rust, `rustup target add aarch64-linux-android armv7-linux-androideabi`,
`cargo install --locked --git https://github.com/not-fl3/cargo-quad-apk --rev d411c8fe` (bản trên crates.io 0.1.4 quá cũ, không đọc được thư viện egui), Android SDK (platforms;android-33, build-tools;35.0.0), `libasound2-dev` cho bản máy tính,
NDK 25.2.9519653, Java.

cargo-quad-apk 0.1.4 viết cho NDK và Java đời cũ, nên với NDK r25 và Java mới cần thêm vài lối tắt:
- Trong `$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin`: tạo `aarch64-linux-android-{ar,ranlib,strip,readelf}`
  và `arm-linux-androideabi-{...}` trỏ tới `llvm-*`; tạo `*-ld` là script gọi `ld.lld "$@" -L<thư mục libunwind.a của kiến trúc đó>`.
- Script `java` giả: khi gọi `java -verbose` thì in `[Opened /đường/dẫn/rt.jar]` (rt.jar trỏ tới android.jar);
  script `javac` đổi `-source 1.7 -target 1.7` thành 8.
- `Cargo.lock` để `version = 3`.

Rồi:

    export ANDROID_HOME=... NDK_HOME=...
    cp debug.keystore ~/.android/debug.keystore   # khóa ký giữ riêng, không đưa lên repo
    cargo quad-apk build --release

APK ra ở `target/android-artifacts/release/apk/game.apk`.

## Lưu game
Android: `/data/data/vn.denhatngutong.game/files/save.json`. Máy tính: `save_denhatngutong.json` cạnh file chạy.

## Tự chơi để rà lỗi (bot)
Bản máy tính có chế độ tự chơi: bấm ngẫu nhiên các nút đang hiện (ưu tiên nút ít được bấm), thỉnh thoảng cuộn hoặc chạm bừa, và kiểm tra sau mỗi khung hình:
- một lần bấm mà trúng hai nút cùng lúc (lỗi bấm xuyên lớp),
- số liệu sai: tiền âm hoặc NaN, kho âm, cá ở hồ chưa mua, vượt sức chứa, đội hình có cá đã mất…,
- game bị sập (in ra kèm thao tác cuối).

    NGU_BOT=9000 NGU_SEED=3 NGU_DEMO=1 NGU_RICH=1 xvfb-run -a -s "-screen 0 420x860x24" ./target/release/game

`NGU_BOT` là số khung hình (30 khung = 1 giây game), `NGU_SEED` đổi đường chơi, `NGU_DEMO` + `NGU_RICH` cho sẵn đàn cá và tài nguyên để vào được mọi tính năng. Dòng `BUG:` là lỗi tìm được.

## Build tự động
`.github/workflows/build.yml`: mỗi lần đẩy lên `main`, GitHub build APK (tải ở mục Actions → Artifacts). Nếu `version_code` trong Cargo.toml lớn hơn bản đang phát hành và repo có secret `KEYSTORE_B64` (khóa ký dạng base64), bản mới tự được đăng lên nhánh `update` với ghi chú lấy từ `ci/notes.txt`. Các bản vá công cụ nằm ở `ci/setup.sh`.
