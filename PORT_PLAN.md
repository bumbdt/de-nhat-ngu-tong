# Kế hoạch chuyển bản web Đệ Nhất Ngư Tông sang Rust

Nguồn bản web: artifact e2e532cf-150a-4ab4-9818-20aa75c67ad8 (đã tải về /home/claude/web, 26 file, ~450KB JS).
Mục tiêu: chơi trọn vẹn mọi tính năng, offline, lưu trên máy. Bỏ: dọn bể (người dùng yêu cầu), đăng nhập,
lưu Google Drive, chống gian lận, quản trị, bot.

Phát hành: tăng version + version_code trong Cargo.toml, `cargo quad-apk build --release`
(PATH=/root/jshim/bin, ANDROID_HOME=/root/android-sdk, NDK_HOME=/root/android-sdk/ndk/25.2.9519653),
APK = target/android-artifacts/release/apk/game.apk, chép vào /home/claude/upd (nhánh `update`),
sửa version.json (code, name, apk, notes), commit + push. Khóa ký: ~/.android/debug.keystore (bản sao /home/claude/out).

## Nhóm
1. [x] (0.3.0; còn thiếu: trò chơi bóng/đuổi ánh sáng, đổi tên cá, các hồ) Bỏ dọn bể. Đệ tử: chỉ số 6 (SN), tính cách (PN), linh căn (LE), thân mật (BL/BN), hoạt động chơi (ACT).
       Gen + độ hiếm 7 phẩm (RK, WM, GIFT, VAR, HUE, ODDS), dị tướng (BD), look() màu theo phẩm, hoa văn, đột biến (rollX).
       Kết đạo lữ: why, succ, mutP, odds, breedGenes, childOf, kid, price, linh noãn + nở (hatch), đồ giám (alb).
2. [x] (0.5.0 thêm tuyệt kỹ 50 + Thí Luyện Tháp + trận đánh + pháp bảo cơ bản/kho + bảng chiến lực; 0.4.0: huyết mạch + Hỗn Độn Trì, dị biến khi nở + thiên phú/nguyền/phong ấn, đan dược, thiên kiếp tự động, niết bàn, hóa rồng, bế quan, tông cấp. CÒN: tuyệt kỹ 50 + tháp/battle) Huyết mạch (03), dị biến (03 mu*), tuyệt kỹ 50 (07b), đan dược DAN (07), độ kiếp (14), tháp/battle (07).
3. [x] (0.6.0: 4 loại tiền + tiền trang, kho vật liệu, khoáng mạch tay + thợ mỏ, dược viên, đan phòng + lò giữ lửa, vượt ải + quét, gate phi thăng, CG_MAX 45, thương hội, rương, rèn pháp bảo; bỏ cá nhả tiền. CÒN trong khu chợ: phù lục BF, trận pháp TRN, tàng kinh KF/công pháp, y phường OF, trang trí DE, phường thị, đấu giá, linh noãn bán, ngư các theo giai đoạn) Bốn giới (12): tiền tệ 4 loại, đào khoáng, dược viên, đan phòng (lò), vượt ải, thương hội/market, rương.
4. [ ] Mở rộng (06): cấp tông môn, ngọc, nhiệm vụ ngày, thành tựu, đua cá, linh thú, quái. Đệ bá (10), lịch luyện (16),
       túi đồ + pháp bảo (17, 09 eqHtml), khu chợ (08), động phủ (09).
5. [ ] Hồ (Nội môn/Ngoại môn/Ấu đồ trì/Ôn dưỡng trì), trang trí DE, tân thủ (20), hiệu ứng (13), cảnh thủy mặc (04/05), nhân dạng.

## Ghi chú
- Dữ liệu bảng: assets/web_data.json (node tools/dump_data.js). Logic đọc qua data::t("TÊN").
- Linh thạch do cá nhả ra là tạm thời (bản web không có); bỏ khi có đào khoáng (nhóm 3).
- Nhiệm vụ (GOALS) của tính năng chưa có bị bỏ qua trong game::goal_val; thêm chỉ số khi làm tính năng.
- Lưu ở save2.json (đổi định dạng từ 0.3.0). Cá: trường lạ của bản web giữ trong `extra`.

## Nhóm 4a — xong (0.7.0)
Điểm danh 7 ngày, nhiệm vụ ngày, thành tựu; khu chợ: phù lục, trận pháp, tàng kinh (học công pháp), y phường (mặc trang phục), trang trí (hiệu ứng bon), linh noãn, phường thị.
Còn: lịch luyện (16), đệ bá (10), động phủ (09); nhóm 5.

## Nhóm 4b — xong (0.8.0)
Lịch luyện: 16 map, gửi cá tự đánh quái (tắt game vẫn đánh tối đa 8 giờ), tự đi lại sau độ kiếp, boss mỗi map hồi 20 phút, Yêu hồn. Luyện khí theo công thức + Yêu hồn, phân giải. Kho pháp bảo: bán từng món, thương hội bày bán trang bị. Cường hóa pháp bảo +15.
Động phủ: 5 công trình, Túi Càn Khôn (mỏ 24 giờ), 7 danh hiệu. Vòng quay thiên mệnh.
Còn: Đế Bá (thiên phú, tiên ao, căn cốt, thủy quân, chinh phạt vị diện, kỳ ngộ) và nhóm 5.

## Nhóm 4c — xong (0.9.0)
Đế Bá: thức tỉnh (danh hiệu, tên ao chọn sẵn, thiên phú), tiên ao, bản nguyên, căn cốt 7 bậc, thủy quân 4 quân đoàn + chủ tướng, chinh phạt 10 vị diện (đoán ý địch, rút quân, thương vong), định đoạt (thôn tính, ao vệ tinh cống phẩm, nội loạn, thu phục thủy thần), kỳ ngộ có sẵn (12 lượt có thưởng mỗi ngày). Bỏ: Thiên Đạo kể chuyện bằng Claude (cần mạng và Claude).
Còn nhóm 5: hồ, tân thủ, hiệu ứng, hóa hình (vai trò hh đã dùng trong thủy quân), minigame, đổi tên cá.

## Nhóm 5a — xong (0.10.0)
Các hồ: Nội môn, Ngoại môn (mở rộng tới 50), Ấu đồ trì (cá con lớn nhanh 50%, lớn xong tự chuyển), Ôn dưỡng trì (linh noãn nở nhanh 40%, không chiếm chỗ); thẻ hồ trên bể; chuyển hồ trong Đệ tử. Hóa hình nhân dạng 5 vai trò (vẽ nhân ngư, đổi qua lại nguyên hình). Đổi tên cá (chọn ngẫu nhiên trong danh sách, không có bàn phím). Chơi bóng, đuổi ánh sáng. Quả cầu linh khí và rương kỳ ngộ nổi trong bể, hạt sáng. Hướng dẫn tân thủ 7 bước + quà.
Còn: Linh Tuyền chiêu mộ (cau, 08), Sự kiện (sk, 08), Đồ giám (tg, 08 + 17), Phi thăng + Phi Thăng Bảng (ptb, 20 + 07), bảng Cảnh giới (cgs, 12), Túi đồ gộp (tui, 17). Bỏ: âm thanh, nền thủy mặc vẽ tay, đăng nhập, Drive, quản trị, bot, chống gian lận, Thiên Đạo kể chuyện bằng Claude.

## Nhóm 5b — xong (1.0.0). Port hoàn tất.
Linh Tuyền chiêu mộ (3 chỗ câu, tung linh võng), Sự kiện (5 sự kiện xoay vòng theo ngày, vớt bong bóng báu, đổi quà bằng điểm), Đồ giám, Phi thăng + Phi Thăng Bảng + Tiên duyên, bảng Cảnh giới, Túi đồ (pháp bảo, đan dược, vật liệu).
Cố ý bỏ: âm thanh, nền thủy mặc vẽ tay, đăng nhập, Drive, quản trị, bot, chống gian lận, Thiên Đạo kể chuyện bằng Claude.

## Sau 1.0
- 1.0.1: sửa bấm xuyên bảng (thanh dưới nhận chạm khi bảng đang mở), sửa vượt sức chứa hồ; thêm bot tự chơi (NGU_BOT).
- 1.1.0: CI GitHub Actions (cần secret KEYSTORE_B64 để tự đăng); egui-macroquad cho hộp nhập tên cá, danh hiệu, tên ao; đổi sang cargo-quad-apk bản git + build-tools 35.
- Việc tiếp: chuyển dần các bảng sang egui (chỉ khi người dùng muốn, vì đổi hẳn giao diện); 9 tính năng còn thiếu: thỉnh cầu, đua cá, thám hiểm, đèn thần, nghiên cứu, trợ thủ, nền bể, thủy quái, sao lưu mã; máy cho ăn, mã quà, trang trí hiện trong bể, thông báo mở khóa.
- 1.2.0: sao lưu mã + khôi phục (đọc được mã bản web, trường sai kiểu tự bỏ), mã quà; thỉnh cầu, đua cá, thám hiểm, đèn thần, nghiên cứu, trợ thủ (bỏ Tôm Vệ Sinh vì không có dọn bể), nền bể, thủy quái.
- Còn: máy cho ăn tự động, trang trí hiện trong bể, thông báo mở khóa tính năng; âm thanh; hiệu ứng; gom menu.
- 1.3.0: âm thanh tạo bằng code (src/sound.rs), hiệu ứng cột sáng/vòng sáng, menu Hoạt động gom 6 nhóm dạng ô, khóa theo cảnh giới (unl_of) + thông báo mở khóa, máy cho ăn, vẽ 20 món trang trí (draw_decor).
- Còn (tùy chọn): chuyển hẳn giao diện sang egui; nền thủy mặc vẽ tay; nhạc nền.
- 1.4.0: egui cho mọi bảng (src/ui_eg.rs). Khung bảng, thẻ, cuộn bằng egui; 17 bảng viết lại bằng egui (e_*); các bảng khác vẽ thân kiểu cũ bên trong khung (legacy_body, chừa chỗ theo content_h). Bot: NGU_BOT_X=1 bấm thật qua xdotool để egui nhận.
- Còn: viết lại thân egui cho: Shop, List, Info, Breed, Hatched, Tower, Fight, Rank, Bag, Mine, Garden, Alchemy, Furnace, Pass, Trade, Hunt, HMap, Cau, Dua, Xa, Den, Event, Bubble, Dex, DeBa, Army, Worlds, War, Decide, Tde, Wheel. Cảnh động (trận đánh, map, vòng quay…) giữ vẽ macroquad trong ô chừa sẵn.

## 1.5.0
- egui: thêm 17 bảng (Cửa hàng 4 tab, Đệ tử, Kết đạo lữ, Linh noãn nở, Kho pháp bảo, Thí Luyện Tháp, Vượt ải, Dược viên, Đan phòng, Thương hội, Khoáng mạch, Lịch luyện, Đế Bá, Thủy quân, Chinh phạt vị diện, Sự kiện, Đèn thần).
- Cơ chế ô vẽ cũ nhúng trong bảng egui (LegK: Body, Forge, Rock) để giữ cảnh động.
- Còn vẽ kiểu cũ trong ô: Thông tin cá (3 tab), Trận đấu, Lò luyện đan, Bản đồ lịch luyện, Vòng quay, Chiến trường vị diện, Câu cá, Vớt bong bóng, Đua cá.

## 1.6.0
- Màn Hoạt động thành bản đồ tông môn (src/bando.rs): 16 lầu, khóa theo cảnh giới, dấu báo việc, ngày đêm theo giờ Việt Nam (NGU_HOUR để thử). Danh sách cũ vẫn xem được.
- Nút Đóng quay về bảng trước (App.back). Thông báo vẽ sau egui (draw_toast). Đếm quà thành tựu riêng (claims_ach).

## 1.7.0
- Cá vẽ bằng shader (src/fx.rs): một shader cho thân, vây, mắt, hào quang, pháp trận, vệt sáng, ánh nước, đá, rong. Loại hình và màu phụ gói trong `normal` của đỉnh.
- Máy không biên dịch được shader thì tự dùng cách vẽ cũ (NGU_NOFX=1 để thử). Dưới 40 hình/giây trong 4 giây thì tắt ánh nước (Gfx.lq).
- NGU_PANEL=ngu: trang trưng bày loài theo phẩm; NGU_W, NGU_H: cỡ cửa sổ.

## 1.8.0
- Hiệu ứng trận (src/vfx.rs): Battle.v là hàng đợi hình, t < 0 là lúc chiêu đang bay. Chỉ để nhìn, không đổi kết quả trận. Shader thêm kiểu 10 đến 15 trong src/fx.rs.
- Màn xuất chiêu: Battle.cut. Thử một chiêu: NGU_PANEL=fight NGU_SK=hoa3 (NGU_CUT=1 để xem màn xuất chiêu).

## 1.9.0
- Cảnh độ kiếp, hóa hình, phi thăng (src/kiep.rs). Pha: 0 tụ mây, 1 giáng sét, 2 lặng, 3 kết quả. Thiên kiếp ghi kết quả ở đầu pha 3; hóa hình và phi thăng ghi ngay khi bấm, cảnh chỉ diễn lại.
- Loại hình trong shader nay là mod 32 (0 đến 18 đã dùng).
- Thử: NGU_LIVE=0/1/2 chạy thật; NGU_PANEL=kiep với NGU_KT (giây), NGU_KC (cảnh giới), NGU_KM (loại), NGU_KOK (0 thua) để chụp hình.

## 1.10.0
- Nhạc nền tự sinh (src/nhac.rs): ngân hàng 29 mẫu tiếng tạo lúc mở game, bộ gõ nhịp chạy theo khung hình. 0 bể cá, 1 trận đấu, 2 độ kiếp. Nghe thử: NGU_WAV=thư_mục cargo test nhac.
- Cảnh nở trứng (src/no.rs), trong lúc diễn mọi chạm dành cho cảnh. NGU_LIVE=3 chạy thật, NGU_PANEL=no với NGU_KT để chụp.
- Công tắc Nhạc nền, Chớp sáng (State.nhac, State.chop) ở mục Khác. Shader đã dùng 0 đến 19.

## 1.11.0
- Nhật ký (src/nhatky.rs): nhatky.txt là phiên này, nhatky_truoc.txt là phiên trước, nằm cạnh tệp lưu. Gọi nhatky::tin/canh/loi/loi1 khi thêm tính năng mới. Báo cáo có dạng "=== NHẬT KÝ ... ===", cá ghi theo loài/phẩm/cấp/cảnh giới.
- Tệp lưu: mỗi lần mở đọc được thì cất save2.bak.json; hỏng thì giữ save2.hong.json và lấy bản dự phòng.
- NGU_LIVE=8 mở trang nhật ký, NGU_LIVE=9 gây văng thử.

## 1.12.0
- Nhân dạng (src/nguoi.rs): giao nhân vẽ sẵn chia lớp trong assets/nguoi.png, phần đuôi dùng shader thân cá nên giữ vảy, hoa văn, phẩm của từng con. Màu tóc và màu vây nhuộm lúc vẽ bằng mặt nạ (đỏ: tóc, lục: vây và dải lụa, lam: phát sáng) nằm ở 1/4 dưới của tấm ảnh.
- Tranh tạo bằng code: tools/nhan_dang (kit cọ vẽ, dau mặt, toc tóc, than áo giáp, tay binh khí, dong gộp ảnh). Sửa xong chạy `python3 tools/nhan_dang/dong.py`, nó ghi lại assets/nguoi.png và src/nguoi_bang.rs.
- Thêm vai trò mới: thêm màu vào PAL (than.py), nhánh trong far và near (tay.py), tên vào R5 (dong.py); test du_bo_phan báo thiếu tranh.
- Fish.gt: 0 theo mã cá, 1 nam, 2 nữ. Đổi ở trang cá, thẻ Chỉ số.
- Kho chữ riêng (src/chu.rs) thay kho chữ của macroquad: không nới, không chép lại cả kho. Mọi chữ kiểu cũ đi qua Gfx::text, title_text, tw, ttw; đừng gọi draw_text của macroquad.
- Thử: NGU_PANEL=nguoi0, nguoi1 (cỡ lớn), nguoi2 (cỡ trong bể); NGU_HH=1 cho cả bể hóa hình; NGU_LIVE=7 mở trang chọn vai trò; NGU_PANEL=kiep NGU_KM=1 NGU_HR=0..4 NGU_KT=8.3 chụp cảnh hóa hình.

## 1.12.1 — tăng tốc và bớt bấm (theo nhật ký Xiaomi 14)
- Nhật ký cho thấy tốc độ tỉ lệ nghịch với số lệnh vẽ: bể 5 cá 85–101 hình/giây, 14 cá 59–82, trận đấu 32–49. Nguyên nhân: macroquad giữ một cặp bộ đệm
  10.000 đỉnh cho mỗi lệnh vẽ, egui ghi đè một bộ đệm nhiều lần trong khung; GPU đang đọc dở thì trình điều khiển phải chép hoặc chờ.
- `vendor/macroquad`, `vendor/egui-miniquad`: bản sửa, nối qua `[patch.crates-io]`. Gom đỉnh cả lần xả vào một bộ đệm trong vòng xoay (Ring), ghi một lần, chỉ gọi GL khi trạng thái đổi.
  Nâng bản macroquad thì phải chép lại phần sửa (tìm "[sửa cho Đệ Nhất Ngư Tông]").
- Một shader cho mọi thứ (`fx.rs`): loại 0 hình phẳng, 20 thân cá (trước là 0), 21 tranh nhân dạng (ảnh `Ng`), 22 chữ trang đầu (ảnh `Chu`). Bật ở `Gfx::update`, KHÔNG tắt giữa chừng.
  Kết quả đo: bể 9 cá 85 -> 1 lệnh vẽ, trận đấu 172 -> 4, chép bộ đệm 345 -> 6. Vẽ thêm ảnh riêng (texture khác) là lại ngắt lệnh, nên gom vào atlas có sẵn.
- Bảng mở thì không vẽ bể nữa (`render_sau_bang`), chỉ tô nền ở mép. Nhãn trên đầu cá gom vẽ sau cùng.
- Chữ đổi cỡ liên tục (số sát thương) dùng `title_zoom`: mỗi cỡ chữ mới là một lần chép ảnh giữa khung, gây khựng.
- Java: xin chế độ màn hình tần số quét cao nhất, `Surface.setFrameRate`, ưu tiên luồng vẽ và `PerformanceHintManager` (lần đầu có cờ thu_nhip.txt, văng thì lần sau bỏ qua).
- Lưu game ghi tệp ở luồng riêng. Nhật ký thêm: mỗi khung tính / nộp / chờ bao nhiêu ms, số lệnh vẽ, Hz màn hình. Chờ nhiều mà dưới 120 là nghẽn GPU, chờ ít là nghẽn CPU.
- Tự đánh tiếp (`leo`), tự cho đội hình ăn (`cho_doi_an`), động phủ nâng nhiều cấp (`dl_nhieu`), đột phá cả đàn, niết bàn cả đàn (chừa con đã hóa hình), nút ‹ › ở trang cá, đóng trang cá thì về danh sách.
- Thử: `NGU_LIVE=10` tự leo tháp (`NGU_AI=1` là vượt ải). Kiểm Java tại chỗ: javac với android-all.jar của Robolectric (Maven). Kiểm Rust cho Android: cargo check --target aarch64-linux-android.

## 1.13.0 — diện mạo mới
- `src/da.rs`: lớp áo giao diện. Khung vẽ bằng shader loại 24 (`Gfx::hop`, kiểu THE NUT BANG VIEN RANH DAY VANG O_DO GACH), biểu tượng loại 23 (`Gfx::bt`, ảnh `Bt`).
  Thứ tự vẽ một bảng: `khoi` (khung) -> egui (chỉ còn chữ) -> `hinh` (biểu tượng) -> `ov` (cá, cảnh) -> `de`, `de_chu` (khóa, số lượng, chấm đỏ). Đừng tô nền bằng egui, sẽ đè lên khung.
- Thành phần dùng lại: `the_hinh` (thẻ có ô hình, nội dung, các nút), `luoi` (lưới ô cùng cỡ, không bao giờ tràn), `vua` (chữ tự thu vừa bề rộng), `o_tai` (ô vật phẩm), `the_dau` và `the_hai_dong` (thẻ đầu trang), `vi_tien`, `dong`, `cham`, `thanh`, `hang`.
  Trong ui_eg: `row`, `row_i`, `row_c`, `dong_the`, `dong_viec`, `luoi_ca`, `luoi_do`, `doi_dau`, `can_do`, `trong`. Nhãn nút như "1.500", "5 ngọc", "800 + 3 ngọc" tự đổi thành biểu tượng tiền (`tach`).
- Biểu tượng: `tools/nhan_dang/bt.py`. Xem một nhóm: `python3 bt.py tiền_tố`; xong thì `python3 bt.py nuong` ghi lại `assets/bieu_tuong.png` và `src/bt_bang.rs`. Tối đa 256 ô, đang dùng 242.
- Phông: chữ thường Be Vietnam Pro, tiêu đề Philosopher (giấy phép OFL trong assets/phep_chu). Hai phông này không có mũi tên, dùng dấu › .
- `src/hud.rs` thanh trên, thanh dưới, thẻ hồ, thông báo, hộp tính năng mới, hộp tân thủ. `src/ho_so.rs` trang cá sáu thẻ (itab 0..5).
- Đang nhập chữ thì bảng tạm ẩn, chỉ còn hộp nhập.
- Đã xóa hơn 60 hàm trang kiểu cũ. Còn vẽ thẳng bằng macroquad: trận đấu, lò đan, Linh Tuyền, đua cá, bong bóng, chiến trường, bản đồ lịch luyện, vòng quay, vách đá.
- Thử: NGU_PANEL thêm do mach ky rank ptt (NGU_MAC=1 mở chọn cá đeo) ren sthuoc sbe cho0..cho5; NGU_NHIP=4 ghi dòng tốc độ mỗi 4 giây.

## 1.14.0 — vẽ lại các cảnh
- `tools/nhan_dang/canh.py` vẽ 25 tranh lớn (đồ trang trí, lò đan, đèn thần, nhím, bong bóng, võng, cờ, ngai). Xem một nhóm: `python3 canh.py d_,lo` (ra /tmp/canh.png); xong thì `python3 canh.py nuong` ghi
  `assets/canh.png` và `src/canh_bang.rs`. Còn trống khoảng 380 hàng điểm ảnh ở đáy ảnh. Vẽ bằng `Gfx::tranh(tên, x, y, cỡ, góc, lật, màu)`, shader loại 25, ảnh `Cn`.
- `src/tranh.rs`: 20 món trang trí (`BAY`: chỗ mặc định, lớp), chế độ sắp xếp (`sap`, `sap_buoc`, `sap_ve`), chỗ người chơi chọn nằm ở `State.dv`. Ba ảnh lớn giải mã song song trong `nap`.
- `src/tro.rs`: mọi cảnh động nằm trong bảng. Mỗi trang có `e_*` (chữ, nút, danh sách bằng egui) và `*_ve` (vẽ thẳng), nối qua `leg(ui, LegK, cao)`; `run_legs` cắt đúng khung cảnh rồi gọi `canh_ve`.
- `src/tran.rs`: trang trận đấu. `kocat` = 1 thì bỏ cảnh tuyệt kỹ. Cá đã hóa hình (hh có, ng = 0) ra trận bằng `Gfx::nguoi`.
- Chữ nổi có viền: `Gfx::chu_noi`. Hai nút cạnh nhau: `hai_nut`.
- Thử: NGU_PANEL=dua1 vào thẳng cuộc đua, deco3 đủ 20 món, sap chế độ sắp xếp; NGU_PANEL=fight NGU_HH=1 NGU_SK=1 NGU_CUT=1 NGU_FRAMES=10 chụp cảnh tuyệt kỹ.
- `src/nen.rs`, `tools/nhan_dang/nen.py`: nền bể mới. Mỗi nền bốn lớp xa gần, lưu bốn kênh màu là khoảng cách tới mép (phóng to vẫn nét), nằm ở 372 hàng cuối của canh.png (`NEN_Y`). Xem thử: `python3 nen.py` -> /tmp/nen.png;
  ghi vào game thì chạy `python3 canh.py nuong`. Shader loại 26 vẽ bầu nước và cả bốn lớp trong một ô. `Gfx::nen(…, nền, độ đêm, độ ráng)`, `nen_truoc` là lớp nước phía trước cá.
  Ngày đêm theo giờ Việt Nam (`State::dem_nay`, `ngd` 0 theo giờ, 1 luôn ngày, 2 luôn đêm). Màu gói vào thuộc tính đỉnh phải chừa hai đầu 0 và 255, kẻo GPU làm tròn tràn sang kênh bên (ánh trăng thành xanh lá).
- `src/thu.rs`: mọi công cụ thử (NGU_PANEL, bot, kiểm số liệu). Bot đi lần lượt từng trang: NGU_BOT_TRANG=fight,cau,mine. Chụp bể: NGU_PANEL=tuthan NGU_NEN=dem NGU_HOUR=22.

## 1.15.0 — Vạn Tông Bảng, mở đầu, cân bằng
- `src/tongbang.rs`: 37 tông (`TONG`), 8 đặc tính (`DT`). `State.tb` số tông đã thắng, `tbn` số lần giữ ngôi, `tbd` lượt thủ ngôi trong ngày, `tong` tên tông môn. `danh()` nhân vào kinh nghiệm và linh thạch. Đối thủ là `tb_foes`, sức lấy từ `ai_foes(c, 3)`.
- `src/dinh.rs`: ba cảnh toàn màn hình `App.man` (Dau: vào game, Mo(0..3): cốt truyện cho người mới, Ngoi: lễ đăng cơ). `dau` 0 chưa xem mở đầu, 1 đã xem, 2 đã đăng cơ. Đang có `man` thì không vẽ bể, không báo, thủy quái đứng yên.
- `src/muc.rs`: 27 nhiệm vụ dẫn đường (`MUC`, thay `GOALS` trong web_data.json), chạm dòng nhiệm vụ là `muc_toi`; hướng dẫn tân thủ 6 bước có vùng sáng (`BUOC`, `tut_o`, `tut_chan` chặn chạm ngoài). Bản lưu cũ (ver 3) dời chỉ số nhiệm vụ ở `nang_ban`.
- Ngai trong bể: món `ngai` của `BAY`, chỉ có khi lên hạng nhất, không bán.
- Tiễn nhiều con: `e_tien`, trường `tien`. Cảnh kiếp: `Kp.nhanh` (từ lần thứ tư, vượt giới thì vẫn đủ; hóa hình và phi thăng từ lần hai).
- Cân bằng, đo bằng `src/mophong.rs` (chỉ biên dịch khi thử, đồng hồ giả `GIO_GIA`): `MP_KIEU=vua MP_NGAY=60 cargo test --release mo_phong -- --ignored --nocapture`, bảng chiến lực: `bang_luc`.
  Trước: chơi vừa (4 lần 14 phút mỗi ngày) tới cảnh giới 45 sau 12 ngày. Nay: chơi chăm 21 ngày, vừa 30, ít 53; đứng đầu bảng sau khoảng 25, 38, 80 ngày.
  Đã đổi: kinh nghiệm quái chia `cham(c)`; Tu vi đan từ 15% xuống dần còn 5% theo bậc (`TU_P`); địch ải và tông bảng mạnh thêm 2,4% mỗi cảnh giới từ 12; quét ải `QUET` 40 lượt mỗi ngày (trước vô hạn, bấm vài chục lần là lên cả cảnh giới).
- Thử: NGU_PANEL=dau, mo0..mo3, ngoi (NGU_KT giây), tb, tb1 (NGU_TB số tông đã thắng), tbf vào trận, tien, tut0..tut5. Người mới bấm thật: `rt/moi.sh`.


## 1.16.0 — bản đồ tông môn vẽ lại
- `tools/nhan_dang/nui.py` vẽ 15 lầu (`l_*`), mây, hạc, mặt trời, mặt trăng (`m_*`) và nền núi 366 x 1040. Xem một nhóm: `python3 nui.py l_` hoặc `m_` (ra /tmp/nui.png), xem cả bản đồ: `python3 nui.py tron`; xong thì `python3 nui.py nuong` (khoảng 80 giây)
  ghi `assets/nui.png` (2048 x 3072) và `src/nui_bang.rs`. Chỗ đặt lầu nằm ở `LAU` trong `src/bando.rs`, `CHO` trong nui.py chỉ để xem thử.
- Shader loại 27 `nui()`, ảnh `Ln`: `inf.z` tô xám lầu đang khóa, `inf.w` độ đêm. Ban đêm cả tranh bị tối đi, riêng điểm vàng sáng, đỏ cam và xanh ngọc giữ nguyên nên cửa sổ, lửa, đèn tự sáng. Vì vậy cửa sổ phải vẽ vàng nhạt, đừng để trắng.
- `Gfx::fx_quang` quầng sáng mềm cộng sáng, `fx_suong` phủ màu thường (khói, sương), `fx_mat` một con mắt. `fx_star` có tia chữ thập, đừng dùng cho đèn.
- Mọi cảnh trong bảng có chung khung bo góc viền vàng: `Gfx::khung` (kiểu `KHUNG`), `run_legs` tự vẽ. Cảnh đặt bằng `ov` thì tự gọi.
- `src/ky.rs`: trang của từng lầu (`e_lau`: `lau_canh` là chính bản đồ nhìn gần, `mo_ta` lời giới thiệu tính năng), sáu cảnh kỳ ngộ (`LegK::Ky`), trang "có gì mới" (`e_moi`).
- Ghi chú bản mới giờ nằm ở hai nơi phải trùng nhau: dòng đầu `ci/lich_su.txt` (số bản|tên|nội dung) và `ci/notes.txt`; test `dung_lich_su` nhắc nếu quên. `State.bv` là bản đã xem trang này, khác bản đang chạy thì mở một lần.
- Ghi chú trong shader được cắt bỏ trước khi gửi cho máy (`gon` trong `load`), vì GLSL ES chỉ nhận chữ ASCII.
- Thử: NGU_PANEL=lau0..lau15, kyngo0..kyngo5, act với NGU_HOUR=12, 18, 22. Người chơi cũ bấm thật: `rt/cu.sh` (đặt sẵn tệp lưu trong thư mục).

## 1.16.1 — nhẹ bằng nửa
- Bỏ bản armv7: tranh nằm trong thư viện (`include_bytes!`) nên mỗi loại máy là một bản tranh, APK 25 MB xuống khoảng 13 MB. Cần lại máy 32 bit thì thêm `armv7-linux-androideabi` vào `build_targets` và build.yml.
- Hào quang bỏ atan, cos, sin (dùng thẳng hướng), cột nắng bỏ pow và chỉ tô 5/6 trên của bể. Đo từng loại hình tốn bao nhiêu: `P=none TAT=aura,water bash rt/dogpu.sh` (biến `NGU_TAT` tắt loại hình theo tên hàm trong shader). Trên llvmpipe, bể 9 cá: nền 21%, cột nắng 13%, thân cá 11%, hào quang 9%, khung giao diện 5%.

## 1.17.0 — hành trình 25 chương
Người chơi nói không thấy định hướng hay cốt truyện. Từ bản này mọi thứ xoay quanh một mạch: cứ 20 cấp một chương, mỗi chương có truyện, bốn nhiệm vụ, một vùng luyện, một boss. Thẻ chương ở đầu màn chính luôn chỉ việc kế tiếp.
- `src/chuong.rs`: `CH[25]` là nguồn của mọi thứ: tên chương, tranh boss, hệ, đặc tính, `x` = (hệ số máu, hệ số công) của boss, câu dẫn, nền, bốn nhiệm vụ. `State.ch` số chương đã xong, `chx` 0 chưa mở, 1 đang làm nhiệm vụ, 2 chờ nhận vảy; `chm` mốc đếm lúc mở chương
  (nhiệm vụ có dấu `+` đếm từ đây), `chq` cờ bốn nhiệm vụ, `cht` số trận thua hụt (boss mang thương tích, từ 1.18 bớt 5% máu mỗi trận, nhiều nhất 50%, để không ai kẹt mãi). Chương đã vượt cấp thì nhiệm vụ tính là xong (`vuot`). Vảy rồng +2% sức (`vay_x`).
- Chương 10, 18, 23, 25 là boss thế giới (`la_tg`); chưa hạ thì cá không lên quá cảnh giới 18, 33, 42 (`cong_boss`, gọi trong `economy.rs::gate`).
- `assets/truyen.txt`: lời truyện. `# số mo|boss|ra`, rồi mỗi dòng `người|lời`; người là ke (kể), rua, ha, su, mac, ta (cá chính), boss, cua, ho; `{ta}` tên con mạnh nhất, `{tong}` tên tông môn. Test `loi_hop_le` kiểm tên người và độ dài.
- `src/truyen.rs` màn hội thoại và cảnh nhận vảy (`Canh::Tr`, `Canh::Vay` trong `dinh.rs`); `src/hanhtrinh.rs` thẻ chương, trang Hành trình, Long Lân Đồ; `src/luat.rs` 11 đặc tính boss và mẹo; `src/thegioi.rs` boss thế giới mỗi ngày; `src/nietban.rs` niết bàn, tâm ma.
- `MP` trong `hunt.rs` giờ có đúng 25 vùng, vùng i là của chương i. Bản lưu trước 1.17 dời số vùng ở `nang_chuong` (ver 5).
- Tranh boss: `tools/nhan_dang/boss.py` (xem một nhóm `python3 boss.py ran,cua` ra /tmp/boss.png; ghi vào game `python3 boss.py nuong`, khoảng 75 giây) ra `assets/boss.webp` 2048 x 3776 và `src/boss_bang.rs`. Mọi con quay mặt sang trái.
  Tranh lớn nên lưu WebP có mất mát, alpha nhân sẵn, giải mã bằng `image-webp` (`tranh.rs::doc_webp`). Vẽ bằng `Gfx::quai` (lưới uốn, thở) hoặc `quai_o` (nằm gọn trong ô), shader loại 28.
- Niết bàn: `NB_CG` cảnh giới phải viên mãn, `NB_LUA` số lửa, `TAM` tâm ma mạnh hơn bao nhiêu. Tâm ma không có pháp bảo và ra chiêu nhanh như người chơi. Lửa mất và 12 giờ chờ tính ngay lúc vào trận.
- Cân bằng: `rt/mps.sh vua:34:7 cham:24:7 luoi:64:7` (dùng bản kiểm tra vừa dựng). Chơi vừa xong 25 chương sau 25 đến 32 ngày, chăm 21, ít 47 đến 50; đa số boss 1 đến 3 trận. `MP_DO=1` in bảng đo hệ số từng boss, `MP_DAU=1` in giờ xong nhiệm vụ những chương đầu.
- Thử: NGU_PANEL=ht4 (đang làm nhiệm vụ), hts4 (đủ nhiệm vụ), htx (xong hết), the4 (thẻ ở màn chính), trum4 (vào trận), tr4_0_2 (hội thoại chương 4, phần mở, câu 2), vay4, tg, tgf, nb, tamma. Bản lưu cũ để thử nâng cấp: `rt/luu/cu_cap213.json`.
- Boss quá sức thì trang Hành trình hiện ba việc nên làm (`State::meo_manh`, `App::lam_kh`): cho ăn, đổi đội, đeo đồ, luyện cấp, mang hệ khắc, rèn. Đội ra trận và lịch luyện không còn loại trừ nhau: `send` không gỡ cá khỏi `team`, `team_a` chỉ bỏ con đi thám hiểm; vào trận nào cũng tự cho đội ăn.

## 1.18.0 — Bí cảnh, đối thủ mạnh theo đội
Phần "20 cấp có một hoạt động" mà người chơi yêu cầu. Nhật ký và video của người chơi (Xiaomi 14) cho thấy đội của họ mạnh gấp khoảng mười lần đội trong mô phỏng: boss thế giới gục sau 10 giây, tháp mỗi tầng 2 giây.
- `src/bicanh.rs` luật chơi, không vẽ gì: `LU[25]` luật vùng, `PH[25]` phúc, `CHU` cộng hưởng, `CL[12]` chuyện lạ, `DV[25]` di vật, `BX[25]` sức địch từng vùng, `DK` ba độ khó. `Bi` là trọn một chuyến, lưu trong `State.bi` nên tắt game vẫn đi tiếp.
  `cho` là việc đang chờ: DUONG, TRAN, PHUC, CHUYEN, THANG, GUC. Số ngẫu nhiên của chuyến dùng `Rn` (SplitMix64, có test giữ dãy số). `bis` lượt trong ngày, `dvt` số sao từng di vật. Tác dụng di vật lấy qua `State::dvx(loại)`.
- `src/bicanh_ve.rs` trang và hình: `Panel::Bc` chọn vùng, `Panel::Bd` chuyến đang đi (bản đồ, thẻ phúc, chuyện lạ, tổng kết), `Canh::Dv` cảnh nhận di vật. Diễn cảnh toàn màn hình thì phải để `panel = None`, nếu không bảng sẽ che mất; trang sau lưng nhớ ở `bdu.ve`.
- Tranh 25 di vật ở `tools/nhan_dang/divat.py` (tên `dv0`..`dv24`, chung ảnh boss.webp). boss.webp nay cao 4032 trên tối đa 4096, bieu_tuong.png dùng 250 trên 256 ô: thêm tranh mới thì phải mở ảnh khác.
- `src/suc.rs`: đánh thử trong đầu vài trận rồi tìm hệ số (máu, công) từ 1 trở lên cho trận đủ dài, đủ đau. Đội vừa sức thì luôn ra (1, 1), đã đối chiếu bằng `MP_BI=3`. Dùng ở ba chỗ: boss chương đang đi (`App::trum_he`, ít nhất khoảng 22 giây), boss thế giới (`tg_do`, chốt một lần mỗi ngày trong `Tgd.h`, `Tgd.a`,
  mỗi lượt ăn khoảng 46% máu), bí cảnh (`State::bi_he`, vùng cũ được nới tay theo `BD`). Boss đã hạ đánh lại thì giữ sức gốc.
- `mb_foes` mạnh thêm để bù di vật; boss cổng (`tg`) máu x1,75, công x1,20.
- Ngăn trang `back`: mở lại đúng trang vừa rời thì không nhớ thêm, `App::lui` bỏ qua trang của con cá đã đi. Giữa trận chạm ra ngoài khung không thoát; Đóng giữa trận boss thế giới là dừng lượt, vẫn ghi sát thương.
- Bể đông: `dong_do` thu nhỏ cả đàn khi cá chiếm quá 15% mặt bể, `tranh_nhau` đẩy cá ra xa nhau, hào quang hạ theo số con đang chen bên cạnh (`sg`).
- Cân bằng (mô phỏng): vừa 24 đến 30 ngày, chăm 17 đến 20, ít khoảng 45; đủ 75 sao sau 30 đến 45 ngày; trung bình khoảng hai trận mỗi boss, tệ nhất 14 đến 15 trận.
- Thử: NGU_PANEL=bc4 (bc4_1 người mới), bd4_1, bp4_0, bl0..bl11, bf4_1, bx, bg, dv4_1; NGU_HAT đổi hạt giống. Kịch bản bấm theo tên nút, chụp ảnh từng bước: `rt/kb.sh <thư mục> <số khung> "Hành trình;Vào;Vào bí cảnh;di;~160;Cất vào"` (`Kb` trong thu.rs). Bản lưu giống người chơi thật: `rt/nhu_that.py`.
  Bảng đo: `bang_suc`, `bang_doi_manh`, `do_nhanh` (đều `--ignored`), `MP_BI=1|2|3`.

## 1.19.0 — đàn cá vẽ lại bằng tranh
Người chơi thấy cá và boss còn giống game trẻ em, dịch vụ vẽ trả tiền thì đắt. Từ bản này tranh do AI mã nguồn mở vẽ ngay trên máy làm việc, không tốn phí: xem `tools/tranh_ai/README.md` (mô hình, giấy phép, cách tả, các bước).
- `src/ca.rs`: `Gfx::ca_ve` vẽ một con cá bằng lưới 21 x 8 đỉnh trên tranh `assets/ca.webp` (4096 x 2432, lưới ô 8 x 8, mỗi ô 512 x 304). Bảng đo ở `src/ca_bang.rs` do `tools/tranh_ai/ca.py` sinh ra: mũi, gốc đuôi, lưng, bụng, mắt, hệ số cỡ. Phần vẽ cá bằng công thức cũ đã bỏ; `Gfx::fish` chỉ còn bản dự phòng cho máy không chạy được shader.
- Ba kênh màu của ca.webp không phải màu thật: R thân, G vây, B trung tính. Shader loại 29 `ca()` nhân với màu gen, thêm hoa văn (`hoav`), ánh ngũ sắc theo phẩm, ánh nước. Alpha của vây giảm dần về ngọn, shader dùng chính nó để chuyển màu gốc vây sang ngọn vây.
  Dữ liệu gói trong đỉnh: `col.rgb` màu thân, `col.a` vị trí lưng tới bụng, `normal.x` = loại + 32 x (hoa văn, phẩm, độ đậm, x mũi, dài thân), `normal.y` màu hoa văn, `normal.z`, `normal.w` màu gốc vây và ngọn vây. Số gói nội suy có thể lệch chút nên luôn `floor(x + 0.5)`.
- Mảnh rời tên bắt đầu bằng `_`: `_canh` vây bướm (gen b), `_sung` sừng (gen s). Bờm lửa (gen m), râu (gen r), đuôi đôi (gen k) vẽ bằng lưới riêng trong ca.rs.
- Thêm loài mới: vẽ tranh, bỏ vào thư mục rồi nướng lại; test `du_ca` nhắc nếu thiếu. Còn trống 0 ô, hết ô thì tăng `HANG`.
- Boss `muc` đã thay tranh, boss.webp tạm nới ra 4096 (`boss_bang::RONG`). Các boss khác sẽ thay bằng `tools/tranh_ai/boss.py`.
- Thử: `NGU_PANEL=ngu NGU_LOAI=koi,rong NGU_CO=50` xem cá cỡ lớn; `NGU_SH=src/fx.rs` nạp shader đang sửa mà không cần dựng lại; `rt/nguto.sh`.

## 1.20.0 — đủ 25 boss mới, Đế Bá vào mạch truyện
Người chơi ưng tranh boss mới và hỏi "phần cốt truyện Đế Bá giờ có tác dụng gì không". Đúng là chưa: nó cho sức mạnh nhưng lời dẫn là của bản cũ, không dính gì tới 25 chương.
- Tranh: 25 boss, Lão Rùa, Tiểu Hà, sư phụ, cổng Vũ Môn, gian Đế Bá Điện (`dien`), lá cờ lụa. Lời tả ở `tools/tranh_ai/loi_boss.py`. Lá cờ vẽ bằng lụa trắng rồi `boss.py` tách làm hai: `phuon_vai` (vải xám, nhân với màu vị diện) và `phuon_can` (cán, chỉ vàng, giữ nguyên). Vẽ bằng `Gfx::co_bay`.
  Trong boss.webp chỉ còn di vật, vảy, đầu và đuôi rồng là tranh cũ.
- `src/muoico.rs`: mọi thứ của mười lá cờ. Đoạn chuyện số 25 (mở điện), 26 tới 35 (từng vị diện), 36 (đủ mười lá), tính từ 0, dùng chung màn `Canh::Tr` với truyện chính; `i >= SO` là chuyện Đế Bá. `State.cof` ghi đoạn nào đã nghe (bit `i - SO`). Bản lưu cũ đã chiếm vị diện thì cờ có sẵn, hiện nhãn Mới để nghe.
- `assets/truyen.txt`: dấu đầu dòng `+` chỉ hiện khi đủ mười lá cờ, `<` khi truyện chính chưa kết, `>` khi đã kết. Có bốn bản lời (`BAN`), chốt lúc mở đoạn truyện. Chương 24 và 25 có thêm câu khi đủ cờ.
- Gọi thủy quân: `Battle.quan`, chỉ gắn ở boss chương (`start_boss`), boss thế giới (`tg_vao`) và lúc dự đoán thắng thua. Ba đợt đánh, mỗi lá cờ tối đa 1,2% máu boss (đủ quân đoàn thì nhân 1,3) nhưng không quá 0,6 lần công cả đội, nên đội yếu không ăn may được; bốn quân đoàn cho sát thương, khiên, cướp nộ, hồi máu theo quân số. Đang bật tự tung chiêu thì máy tự gọi khi trận gay go. Bí cảnh, tháp, vượt ải không có quân.
- Thử: `NGU_PANEL=db0..db11` (câu: `db3_2`), `NGU_DU=1` coi như đủ mười lá, `qb10` trận vừa gọi quân (`NGU_KT` giây), `deba` với `NGU_CO=6`.

## 1.21.0 — phong cảnh vẽ lại, sao lưu ra tệp
Cá, boss, nhân vật đã là tranh nên nền công thức cũ nhìn lệch hẳn. Từ bản này mọi phông cảnh là tranh, vẽ bằng bộ công cụ miễn phí ở `tools/tranh_ai` (thêm Real-ESRGAN để phóng to).
- `src/phong.rs`: 30 tranh 1152 x 2048 trong `assets/phong` (be0..be4 kiểu bể, v01..v25 vùng). Giải mã ở luồng phụ khi cần, hiện dần trong 0,3 giây trên nền màu của chính tranh, giữ tối đa 3 tấm (mỗi tấm 9 MB bộ nhớ đồ họa), quá 5 giây không dùng thì bỏ.
  `Gfx::phong(i, x, y, w, h, day, t, c)`: `day` là chỗ chân nhân vật, tranh tự đặt mặt đất trùng vào đó (`phong_bang::B.0`, sửa ở `DAT` trong `phong.py`). `phong::tia()` cho màu và độ mạnh cột nắng hợp với tranh vừa vẽ. Cần vẽ ngay (chụp ảnh, lúc mở game) thì gọi `phong::cho(i)`.
- `src/nen.rs` giờ chỉ còn giờ giấc (ngày, đêm, ráng nhân màu vào tranh) và lớp nước phía trước. Dạ nguyệt, Hoàng hôn có sẵn trăng, nắng trong tranh nên không vẽ thêm. `canh_chuong` chỉ còn phần chuyển động (sương, tuyết, sét, bọt nước). Loại hình 26 trong shader đã bỏ.
- Đồ trang trí, đạo cụ: `assets/canh.webp` do `tools/tranh_ai/do.py` đóng gói, alpha nhân sẵn. `Gfx::tranh_dua` vẽ món mềm (rong, sứa, đèn, tán cây) lay theo nước.
- Cảnh nhỏ (mỏ, lò đan, đèn thần, bong bóng, đua cá) dùng phông của vùng qua `san(i, ...)` trong `tro.rs`. Sàn đấu được cao tới 1,64 lần bề rộng.
- Sao lưu: `src/saoluu.rs` và phần Java `ngLuuTep`, `ngChonTep`. Ghi vào Tải xuống/DeNhatNguTong bằng MediaStore (Android 10 trở lên, không xin quyền), bảy tệp xoay vòng theo thứ. `slng` ngày đã thử ghi, `slok` ngày ghi được, `slt` 1 là tắt. Máy tính ghi vào thư mục `sao_luu`, `NGU_TEP` giả làm tệp người chơi chọn. `rt/java.sh` dịch thử phần Java.

## 1.22.0 — hình người mới, bản đồ tông môn mới, rồng vàng mới
Phần còn lại của đợt vẽ lại: những tranh vẽ bằng mã nhìn nhiều nhất mỗi ngày.
- Nhân dạng: `src/nguoi.rs`, tranh trọn người (không còn giao nhân đuôi cá ghép lớp). `tools/tranh_ai/loi_nguoi.py` tả, `nguoi.py` đóng gói thành `assets/nguoi.webp` (màu), `assets/nguoi_mn.webp` (mặt nạ, nén không mất) và `src/nguoi_bang.rs`; lúc nạp `tranh::doc_nguoi` nối mặt nạ xuống dưới ảnh màu.
  Trong tranh gốc áo đỏ ngọc là chỗ nhuộm màu thân cá, lụa và vây tai xanh lam là chỗ nhuộm màu vây. `nguoi.json` ghi bằng tay cho từng hình: có phải lật ngang không, đỉnh đầu, gót chân, khuôn mặt (để môi, má không bị nhuộm), chỗ lóe sáng.
  Vải bay theo lưới 9 x 13, độ bay từng nút tính sẵn: càng xa phần cứng (da, giáp, binh khí) càng bay nhiều. Bản thể là con cá nhỏ bơi quanh người. `Gfx::nguoi_mat` vẽ chân dung trong các ô (`ca_tai`). Shader loại 20 (thân cá công thức) đã bỏ.
- Bản đồ tông môn: `tools/tranh_ai/map.py` đóng gói núi và 15 tòa nhà thành `assets/nui.webp`, `src/nui_bang.rs`; `CAT` là phần tranh núi được lấy. Vị trí tòa nhà ở `LAU` trong `src/bando.rs`, bản đồ cao 1180. Biển tên vẽ lượt riêng sau cùng. Đèn, khói, tinh thể đặt theo phần của tranh bằng `vt(ngang từ giữa, cao từ chân)`.
- Rồng vàng 25 vảy (`daurong`, `duoirong`, `lan`, `thanrong`): lời tả ở `loi_map.py rong`, nằm chung boss.webp. `landen` là vảy chưa có, nhuộm tối từ `lan`. Thân rồng là một khúc tranh lặp lại soi gương dọc đường cong (`lan_ve`).
- Test `ten_co_that` dò mọi tên tranh gọi trong mã xem có trong ảnh không. Bản 1.21.0 bỏ hai lá cờ `co_ta`, `co_dich` mà quên cảnh Kỳ ngộ còn dùng.
- `tools/nhan_dang` chỉ còn bộ vẽ biểu tượng (`bt.py`, `kit.py`, `toc.py`, `dau.py`).
- Thử: `NGU_PANEL=nguoi0`, `nguoi1`, `nguoi2`; `NGU_HH=1` cho cả bể hóa hình; `act`, `lau0`..`lau14` (`NGU_HOUR=22` xem ban đêm); `htx`, `ht14`, `vay4`.

## 1.23.0 — tuyệt kỹ làm lại, 158 chiêu, 50 tranh chiêu
Người chơi xin "thêm các kỹ năng đánh cho cá, thêm độ đa dạng". Trước đó có 50 chiêu nhưng chỉ khác nhau hệ số và dùng chung hiệu ứng theo hệ.
- `src/chieu_bang.rs`: bảng 183 chiêu (158 của người chơi, 25 của boss). Mỗi dòng: khóa, tên, hành, nguồn (`Ng`), các tác dụng (`Hq`), cách diễn (`Kieu`), tranh, màu nhuộm. Thêm chiêu mới chỉ cần thêm một dòng, test `bang_chieu_du` và `moi_chieu_deu_chay` lo phần còn lại.
  Nguồn: linh căn 30, cảnh giới 30, huyết mạch 51 (dòng Thánh trở lên có chiêu thứ hai ở cấp 8), nhân dạng 10, bản mệnh 22 (mỗi loài đúng một chiêu), hợp kích 15.
- `src/chieu.rs`: luật. Trạng thái nằm ở `Unit.tt` (`Tt`), danh sách để vẽ là `tt_ds`, tên và lời giải thích `TT_TEN`. Khống chế lặp lại thì ngắn dần (`khong`). Phản ứng ngũ hành (`PU`, `phan_ung`): trạng thái của hành này gặp chiêu của hành nó sinh ra. Hợp kích: thanh `hk` đầy và có hai con khác nhau còn đứng thì ra chiêu `t..`; địch chỉ có ở Vạn Tông Bảng (`hkd`).
  `Fish.sk[ô] = "-"` là tắt chiêu của ô đó. Không chọn thì máy tự lấy chiêu cùng hành, mở muộn nhất. Bản cũ xếp theo chữ cái nên cá từ Thiên Nguyên trở lên toàn dùng Phá Không Chỉ.
- `src/hinh.rs`: màn diễn. `Battle.dien` tạo `Dien`, `nhip(kieu)` cho biết đòn trúng lúc nào, số sát thương hiện đúng lúc ấy. 14 cách diễn trong `Kieu`. `Battle.nhin` tắt thì không sinh hình (mô phỏng, đánh thử trong đầu). `Vfx.nhe` chỉ vẽ phần chạm, vì phần bay đã có tranh.
- Tranh: `assets/chieu.webp` + `src/chieu_anh.rs` (52 tranh chiêu và 20 biểu tượng trạng thái), sinh bằng `tools/tranh_ai/chieu.py`; nhiều chiêu dùng chung tranh nhưng khác màu nhuộm và cách diễn. `Gfx::ngoam` là miệng thú há ra ngậm vào. Shader loại 30 (`CHIEU`): nhuộm màu, tan dần theo nhiễu với viền sáng, sáng thêm. `CHK` trong shader được thay bằng số lúc nạp để ô nhiễu vuông.
- Cân bằng: `SUC_BOSS` trong mophong.rs là độ khó muốn có của 25 boss (đội mẫu phải mạnh gấp mấy lần để thắng một nửa số trận). Đổi luật đánh thì chạy `chinh_boss` (`--ignored --nocapture`), chép dòng CBX vào `chuong::CH`. `MP_BI=2` tìm hệ số cho `bicanh::BX`. `do_x50` đo cả ải, tháp, tông.
- Cá mập đầu búa: tranh mới, mắt nằm ở hai đầu búa.
- Thử: `NGU_PANEL=fight` với `NGU_SK=<khóa chiêu>`, `NGU_HK=1` hợp kích, `NGU_TT=1` đủ trạng thái, `NGU_TR=<chương>` đánh boss, `NGU_DICH=1` boss ra chiêu, `NGU_LE=kim,moc,thuy` linh căn cả đội. `rt/chieu.sh <ra.jpg> "11 17 26" kim4 r31 hk` ghép nhiều chiêu, nhiều thời điểm vào một ảnh.

## 1.24.0 — mười lăm loại thiên kiếp, vật hộ kiếp, Xuất Thế Kiếp, thủy quái
Người chơi xin "thêm đa dạng các loại độ kiếp", rồi "nên thêm điều kiện vật phẩm để cá độ thiên kiếp, quá dễ", "thủy quái nên có hiệu ứng khi vào tông môn, cả đàn cá nên hợp sức đánh", "linh noãn nên có thiên kiếp tương ứng với huyết mạch, vì quá bá đạo nên thiên kiếp giáng xuống".
- `src/loaikiep.rs`: bảng `LK` 15 loại (12 loại thường, 3 loại giữ cổng ở cảnh giới 18, 33, 42). `loai(f)` tính từ mã cá và cảnh giới nên xem trước được, không gặp một loại hai lần liền; lần đầu luôn là Thiên Lôi. `kp_ct` là từng phần của tỉ lệ, `kt_*` bày trận, `kb_boi` bói lại, `an_*` kiếp ấn (`Fish.ka`, mỗi loại một bit).
- Vật hộ kiếp: bảng `VK` cùng thứ tự với `LK`. Kho để ở khóa `vk<loại>_`, phẩm như các vật liệu khác. `vk_co(cg)` là cỡ, tăng dần trong một phẩm; `vk_giam` bớt cho con kém xa con mạnh nhất; `vk_lay` cho phẩm cao bù phẩm thấp; `vk_nhuong` để con ngoài đội không ăn mất nguyên liệu của đội khi tự độ kiếp. Mô phỏng 20 ngày: người chơi thường chậm hơn một cảnh giới, người cày nhiều chậm bốn. `MP_KVK=1` tắt điều kiện để so nhịp, `MP_VL=1` in vật liệu kiếm được.
- Thương hội có hạn mua mỗi ngày (`MUA_NGAY`, đếm trong `Day.ok` với khóa `m<loại><phẩm>`), nếu không thì tiền mua được hết điều kiện.
- `src/kiep.rs`: luật của từng đợt (`Dot`, `Tro`, `Mt`) tách khỏi phần vẽ. Kết quả gieo ở cuối cảnh, góp sức cộng tới 10%. `Kp.m`: 0 độ kiếp, 1 hóa hình, 2 phi thăng, 3 Xuất Thế Kiếp. Loại đã xem ba lần thì diễn nhanh, ba cổng luôn diễn đủ.
- `src/xuatthe.rs`: trứng có huyết mạch bậc 3, 4 hoặc dị biến từ bậc 6 thì gặp Xuất Thế Kiếp lúc nở. Kết quả gieo và lưu ngay trong `no_trung`, cảnh diễn lại và góp sức đủ thì lật được. `Fish.xt` là đã vượt, `Fish.xan` là cảnh giới mà phong ấn vỡ. `MACH` nối mỗi huyết mạch với một tranh thần thú và một loại kiếp.
- `src/thuyquai.rs`: thủy quái là hắc ảnh của một trong sáu boss vừa gặp. Luật chạy ở `Mon::buoc` (thử được không cần màn hình), đội hình ở `Mon::cho`, sức đánh ở `DAM`.
- Tranh: thêm 10 tranh cảnh kiếp (`k_`) và 15 vật hộ kiếp (`vk`, đã tách nền sẵn) vào `chieu.webp`. Tên `vk3_4` là loại 3 phẩm 4, `da::hinh` tự bỏ phần phẩm.
- Thử: `NGU_PANEL=kiep` (`NGU_LK`, `NGU_DOT`, `NGU_KT`...), `xt` (`NGU_HM=tolong`, `NGU_KOK=0`), `mon` (`NGU_CH`, `NGU_CHAM`), `trung`, `vk0`..`vk5`. `rt/kiep.sh`, `rt/xt.sh` ghép nhiều thời điểm vào một ảnh.

## 1.25.0 — thiên y (skin) và màn trang bị
Người chơi xin "thêm skin cho cá, skin tùy đẳng cấp, thêm chỉ số cho cá theo độ hiếm của skin, thêm màn hình ô trang bị giống trong các game".
- `src/skin.rs`: bảng `SY` 24 bộ, `BAC` sáu bậc và phần cộng, `GIA` giá Thiên Ti, `sy_dk` điều kiện từng bộ. `mac` đổi màu và chất liệu của `Look`, `y_sau`/`y_truoc` vẽ vòng sáng, cánh, hạt quanh cá. Chất liệu vẽ bằng shader: hàm `yk()` trong `fx.rs`, loại 31 (`CAY`), 6 bit cuối của số đóng gói là mã chất liệu. Mỗi bộ chỉ có một (`State.sy`: khóa, số sao); `Fish.ao`, `Fish.aos` là bộ đang mặc.
- `he_so(f)` là hệ số chung của thiên y và bộ pháp bảo (`du_bo`), nhân thẳng trong `Fish::bst`.
- Pháp bảo có sáu loại (`EQN`), loại k cộng vào chỉ số `EQS[k]`. Bản lưu cũ có ba loại đầu, đọc như thường. `mk_eq` ra ba loại đầu nhiều hơn.
- `src/trangbi.rs`: màn trang bị thay `hs_do` cũ. `tb_san` là sân khấu (cá giữa, tám ô hai bên, thanh thiên y), `tb_eq`, `tb_kf`, `tb_of`, `tb_y` là phần dưới theo ô đang chọn (`App.tb_o`). `App.tb_xem` là bộ đang mặc thử, chưa mua cũng xem được. Trang phục cũ (`State.of`, `Fish.o`) vẫn còn, là đồ đeo cho vui.
- Thiên Ti (`State.ti`): chương `ti_chuong`, rương boss thế giới, `bi_ket`, `tb_thang`, vượt kiếp hoàn mỹ, Xuất Thế Kiếp, trùm lịch luyện (`ti_boss`, tối đa 5 mỗi ngày). Bản lưu từ trước được bù phần của những chương đã qua.
- Biểu tượng pháp bảo (`eq<loại><phẩm>`), `ti`, `ao` nằm trong `chieu.webp`, `da::tranh_vk` chuyển tên sang bộ tranh ấy; các ô `eq` cũ trong `bieu_tuong.png` không dùng nữa.
- Cân bằng: `SUC_BOSS` tăng dần theo chương vì đội có thêm thiên y và ba ô đồ. `MP_KSK=1` mô phỏng không dùng thiên y.
- Thử: `NGU_PANEL=tbi` (`NGU_TBO` ô chọn, `NGU_AO` bộ đang mặc, `NGU_XEM` bộ mặc thử, `NGU_KI` con thứ mấy, `NGU_HH` hình người), `ao0`..`ao2` xem cả tủ. `mu` là mọi loài đội trang phục (`NGU_DO`), `NGU_Y=<số>` cho cả bể mặc thiên y ở trang nào cũng được.
- Trang phục đeo cho vui vẽ ở `Gfx::mac_sau`, `mac_truoc` (trangbi.rs), dùng chung cho bể và màn trang bị. `ca::dau` tính chỗ mắt, đỉnh đầu và độ dốc của trán theo đúng lưới uốn thân, nên mũ và kính vừa mọi loài.
- Chấm đỏ: `App::hs_bao` cho các thẻ trong hồ sơ (độ kiếp được ngay, con trong đội còn đồ tốt hơn), `State::sy_bao` cho thanh thiên y.
- Trong trận, thanh máu vẽ sau cả đàn để không bị nhân dạng đứng dưới che mất.

## 1.25.1 — gọn màn trang bị, sửa theo nhật ký chơi 1.25.0
Người chơi hỏi "bấm vào để xem skin, nhưng skin đã hiện ở dưới rồi thì bấm làm gì nữa?". Nhật ký cho thấy thanh Thiên y bị bấm bảy lần liền, hóa hình hụt ba lần liền sau khi đã bày trận, góp sức kiếp ngũ hành chỉ 3 tới 5%.
- `trangbi.rs`: `tb_ghim` vẽ phần đứng yên (sân khấu, hai thẻ, thẻ skin đang xem), gọi trong `eg_panel` trước vùng cuộn; `hs_do` chỉ còn phần cuộn. `App.tb_da` là đang ở thẻ Skin, `tb_o` là ô 0..7. Máy thấp hơn 800 đơn vị thì sân khấu nhỏ lại và thẻ skin cuộn cùng danh sách.
- `App::khoa_cuon`: mỗi thẻ trong hồ sơ, mỗi ô trang bị nhớ chỗ cuộn riêng. Ai cần đặt lại chỗ cuộn thì dùng khóa này.
- Hóa hình: `hh_ct` từng phần của tỉ lệ, `Fish.hhx` số lần hụt, `HH_QUEN`. Bày trận dùng chung `Fish.kt` với độ kiếp, hóa hình cũng dùng hết.
- `State.kpc` = 1 thì `kiep_lang` giải quyết không diễn cảnh, trừ `kiep_nen_xem`. Bỏ qua ba lần liền thì nhắc chỗ tắt.
- Nhật ký: dòng kết quả kiếp có tỉ lệ, số gieo, có bỏ qua cảnh không; phần đầu có đủ sáu ô đồ, skin, Thiên Ti, tiên duyên; ba giây nạp game không tính vào tốc độ.
- Kịch bản bấm: `reg` ghi riêng nút bị cuộn khuất (`KHUAT`), `Kb` tự vuốt tới. `rt/kb.sh` bấm theo kịch bản rồi ghép ảnh.

## 1.26.0 — uy của phẩm, linh văn của pháp bảo, chiến lực đối thủ
Người chơi: "tôi nghĩ nên hiển thị chiến lực của boss", "cá cấp độ hoàng cấp trở lên không thấy khác biệt với tiên cấp", "ở ô trang bị khi bấm vào hiển thị chỉ số mà vật phẩm mang lại, hiệu ứng của trang bị cũng vậy".
- `src/linhvan.rs`: `PHAM_X` sức từng phẩm (thay cho 1 + 0,14 mỗi phẩm), `UY` bốn uy cộng dồn từ Hoàng phẩm, `LV` linh văn sáu loại pháp bảo (từ Linh phẩm, mạnh theo phẩm và cường hóa). Chỉ đội mình có, địch để trống: `Unit.lv`, `Unit.uy`.
- `src/phaptuong.rs`: `ph_sau` vẽ pháp tướng sau lưng (gọi trong `ca_ve` và `nguoi`, nên bể, trận, chân dung đều có; `Look.van` = false thì không vẽ), `do_bay` cho đồ đang đeo bay quanh cá. Skin có vòng riêng thì chỉ còn quầng và hạt của phẩm.
- `src/sosuc.rs`: thẻ `the_so` đặt chiến lực hai bên cạnh nhau, dùng ở mọi trang có nút đánh; `Battle.cpd` là con số ghi ở đỉnh sàn đấu. Con số của đối thủ không phải cộng thô chỉ số mà là chiến lực đội cần có để đánh năm ăn năm thua, lấy từ bảng `src/can.rs`. Boss một mình dày máu, cộng thô ra to gấp 2 tới 6 lần sức thật nên người chơi so sẽ hiểu sai.
- `src/can.rs` do `mophong::quy_doi` sinh ra. Đổi luật đánh, sức boss, sức ải thì chạy `chinh_boss` rồi `QD_RA=src/can.rs <bản thử> quy_doi --ignored` (khoảng hai phút).
- Tranh hiệu ứng `assets/chieu.webp` nay rộng 4096 (`chieu_anh::RONG`), pháp tướng để cỡ 900 điểm ảnh. Lời tả ở `tools/tranh_ai/loi_ph.py`, phóng to bằng `phongto.py` rồi mới đóng gói.
- Uy và linh văn đáng thêm bao nhiêu phần sức thì đo bằng `mophong::gia_uy`, cộng vào `Fish::cp` qua `linhvan::cp_them` (Tổ +32%, Tiên +42%, đủ sáu món Đế phẩm +15%), để chiến lực nói đúng sức thật.
- Boss từ chương 5 khó thêm: `rt/chinhsuc.py` lấy đội yếu nhất trong các bản mô phỏng, `rt/canboss.sh` chỉnh boss rồi sinh lại `can.rs`. Mô phỏng: vừa 22 tới 25 ngày, chăm 20, ít 46; boss khó phải thử 3 tới 9 trận.

## 1.27.0 — màn hình chính một con, trang Xếp trận
Người chơi: "có nên chỉ hiển thị 1 cá ở màn hình chính không? còn lại cá như 1 đồng đội, bấm vào xếp trận đánh phó bản, đánh cốt truyện".
- `src/xeptran.rs` lo hết. `State.mh` 0 là một con, 1 là cả đàn; `App::don()`. Chủ tướng là `team[0]` (`App.chu`), không có đội thì con khỏe nhất. `App.mhz` 1 là phóng to hết cỡ, 0 là cỡ thường trong đàn; mọi chỗ vẽ và tính chạm đi qua `fsize` và `hien_ca`. Ở màn một con thì `here()` là mọi con đang ở nhà, không phân biệt hồ.
- `App.thanh`: bề cao thanh đội hình, `tank()` bớt đi bấy nhiêu, nên trứng, đồ trang trí, đáy bể tự dời lên. Đang độ kiếp thì thanh trượt xuống trả chỗ cho cảnh.
- Thủy quái: `mon_vao` lấy mười hai con khỏe nhất ở mọi hồ, `mhz` về 0, xong thì cả đàn mờ dần (`mon_d`).
- Vị trí: `State.team` giữ đúng ba ô, ô trống là chuỗi rỗng. `Fish.vt` (không lưu) do `vt_dong` tính lại mỗi giây và mỗi lần xếp; `Battle::with_foes` cộng theo `VT_X`, `muc_danh` cho địch nhắm tiên phong 40%.
- Bảng chọn cá cũ ở Tháp, Vượt ải, Vạn Tông Bảng đã bỏ, mọi nơi dẫn về `Panel::Doi`; `the_doi` là thẻ đội hình gọn đặt ở các trang đánh nhau.
- Trang thử: `chu`, `dan`, `doi` (NGU_RK, NGU_HH, NGU_TAB, NGU_O).
- `ca::dai` cho biết đuôi và mũi vươn ra bao xa; `chu_co`, `chu_cho` dựa vào đó để cá đuôi dài không lòi khỏi màn hình.
- `src/daitran.rs`: Hộ Tông Đại Trận, vì người chơi hỏi "chưa thấy tác dụng của trung phẩm thạch, thượng phẩm thạch và tiên thạch để làm gì cả". `State.dtr` là phẩm đá đang đốt và giờ cháy hết, `TR` là bốn trận, `gia` là số đá mỗi giờ theo cảnh giới, `dt_them` đặt thêm giờ (khác phẩm thì trả lại phần chưa cháy). Ăn vào tu luyện (`exp_rate`, `dt_vang` cho lúc vắng mặt), vượt kiếp (`kp_ct`), sức cả đàn (`push_mods`, nên chiến lực cũng tăng), thủy quái (`Mon.x`). Mở ở cảnh giới 3.
- Mô phỏng có trận: vừa 21 ngày, chăm 16, ít 39; không trận (`MP_KDT=1`) là 23, 17, 41. `rt/nhip.sh <thư mục> <hạt...>` chạy ba kiểu người chơi rồi in bảng ngày. Vị trí và trận chưa tính vào cỡ boss; 1.28.0 thêm tiên tổ xong thì chỉnh boss một thể.
- Trang thử: `dt`, `dtb` (NGU_G 0..3 trận đang chạy, 4 là tắt), `bank`.

## 1.28.0 — mười chủ vị diện, tiên tổ
Người chơi: "phần cốt truyện đế bá thì sao? tôi chưa thấy có ích lợi gì? đẳng cấp nào có thể đánh đế bá?" và "rồi cá phi thăng để làm gì nhỉ?".
- `src/chuvd.rs`: đội cá đánh chủ vị diện. `CV` là bảng mười vị (cảnh giới nên có, linh căn, đặc tính, hai vệ tướng, hệ số), `tran` dựng trận, `Battle.vd`. `Wd.s` nay là số thủy trại đã phá (0 tới 4), 5 là đã quy phục; bản lưu cũ đọc như thường. `con_lai` là phần sức còn lại sau khi mất trại. `cv_qua`, `cv_thang` là quà lần đầu, `lvo_*` là luận võ mỗi ngày (đếm ở `Day.ok["lvo"]`). Mỗi lá cờ `CO_SUC` = 2% công, máu, cộng trong `push_mods`. Hai trang `e_worlds`, `e_deba` cũng ở đây.
- Chiêu riêng `v1`..`v10` trong `chieu_bang.rs`, chọn bằng `chieu::chu_sk`.
- Tranh `c1`..`c10` trong `boss.webp`, lời tả ở `tools/tranh_ai/loi_chu.py`. Đóng gói: đổi mọi tệp trong nhánh `tranh-goc/boss` sang png vào một thư mục rồi `boss.py nuong <thư mục>`.
- `src/tiento.rs`: tiên tổ. `Pt` nhớ thêm dáng để vẽ lại; `State.ptq` là lần nhận quà gần nhất, quà mỗi ngày đủ nuôi trận 3 tới 6 giờ cho mỗi tiên tổ, dồn ba ngày. `Battle.tto` là tiên tổ chờ mời (boss chương, boss thế giới, chủ vị diện), mỗi vị mỗi ngày một lần, tự mời khi trận gay go và đang bật tự tung chiêu. `fish::td_x`: tiên duyên cộng ít dần (trước đây mỗi điểm cộng thẳng 2% sức nên về cuối quá mạnh).
- Cân bằng: `mophong::chinh_chu` tìm hệ số cho chủ vị diện, `rt/ghi_cvx.py` chép vào `chuvd.rs` và `can.rs`. Người chơi giả nay đánh chủ vị diện, cho cá phi thăng, mời tiên tổ (`MP_KVD=1`, `MP_KPT=1` để tắt). `chinhsuc.py` lấy đội yếu thứ nhì từ chương 7. Nhịp: vừa 23 ngày, chăm 16 tới 17, ít 33 tới 40; boss khó phải thử 7 tới 14 trận.
- Trang thử: `worlds`, `vdf` (NGU_VD, NGU_CO, NGU_TRAI, NGU_RK, NGU_KC, NGU_PT, NGU_KT), `deba` (NGU_CO), `ptb` (NGU_N), `fight` với NGU_TO=<0..5>.
- Đừng `git checkout` một tệp còn sửa dở để bỏ một dòng; cứ sửa lại dòng ấy, hoặc commit tạm trước.

## 1.28.1 — ba shader
Người chơi muốn "trên 2 máy fps đạt mức full 120". Nhật ký 1.25.0 trên Xiaomi 14: bể 15 cá và cảnh độ kiếp chỉ 93 tới 105 hình/giây, CPU tính 2 tới 3 ms, chờ card đồ họa 6 tới 8 ms, tức là nghẽn ở card đồ họa.
- `src/bosh.rs`: ghép mã trong `fx.rs` thành ba shader (nhẹ, thường, thiên y), sinh `main` theo cây nhị phân, `draw_mesh` của game tự chọn shader theo loại hình. Mảng rẻ rộng từ 5% màn hình thì đổi sang shader nhẹ (`mang_lon`). Shader thiên y chỉ mượn lúc vẽ con cá đó rồi trả lại ngay.
- Vì sao: card đồ họa dành thanh ghi cho mỗi điểm ảnh theo nhánh nặng nhất của cả shader. Đo bằng `ir3_compiler` của Mesa (`tools/thu/ir3.py`): gộp hết 43 thanh ghi, 2 đợt song song; tách ra còn 12 thanh ghi 8 đợt (nhẹ), 16 thanh ghi 6 đợt (thường), 24 thanh ghi 4 đợt (thiên y). Thủ phạm là `yk`, chất liệu thiên y.
- Thêm loại hình mới: thêm hàm vào `FS` (mở đầu ở cột 0), thêm lời gọi vào `GOI`; rẻ và hay phủ rộng thì ghi thêm vào `NHE`. Rồi chạy `ir3.py` xem số đợt có tụt không.
- Hàm `ns` đọc bảng nhiễu 512x512 (`Nz`) dựng sẵn bằng đúng công thức `h1`, thay cho bốn lần băm.
- Ảnh thử đứng giờ: `NGU_DUNG=1` cho đồng hồ, bộ gieo số chạy cố định, hai lần chạy ra đúng một ảnh. `tools/thu/giong.sh` so từng điểm ảnh; 39 trang đều lệch 0%. Đây là cách kiểm tra mỗi khi sửa cách vẽ.
- Đồ nghề thử (trước chỉ nằm ở máy làm việc) nay chép vào `tools/thu`, có README.
- Đã thử mở bản lưu của 1.25.1 (30 cá, chương 4, có tiên tổ và cờ kiểu cũ) bằng bản này: không mất gì.

## 1.29.0 — ba trận nhãn
Người chơi giữ hơn 220.000 viên mỗi loại trung, thượng, tiên thạch, mà đại trận mỗi ngày chỉ đốt hơn trăm viên. Mô phỏng cũng cho thấy từ ngày 7 đá quý dồn lại hàng trăm nghìn tới hàng triệu viên.
- `daitran.rs`: `NH` là ba trận nhãn (đá, giá cấp đầu, hệ số giá), `NH_X` phần cộng mỗi cấp, `State.dtn` cấp của từng nhãn. `dt_cong(g)` là tổng công dụng của trận g đã tính trận nhãn; ai cần số thì gọi `dt_exp`, `dt_kiep`, `dt_suc`, `dt_quai`, đừng đọc thẳng `TR`.
- `dt_nen`: trận chọn sẵn khi mở trang (`App.dt_g` = 9 là chưa chọn). `nh_bao`: chấm đỏ khi lên được cấp mà tốn chưa tới nửa số đá đang có.
- `dai_tran(.., mat)`: ba viên đá bay vòng, to dần theo cấp.
- Mô phỏng (`MP_KNH=1` để tắt): nhịp không đổi đáng kể (vừa 22 ngày, chăm 16 tới 17, ít 38 tới 45), nên không chỉnh lại boss. Cuối game vừa đủ lên hết: trung khoảng ngày 27, tiên khoảng ngày 32.
- Người chơi ít giờ mà xui, cả đội toàn phẩm thấp, có thể kẹt boss chương 17 hơn mười ngày (có hay không có trận nhãn đều vậy). Đó là do phẩm của đội, không phải do lỗi.
- Trang thử: `dt`, `dtb` thêm `NGU_NH=5.6.7`. `kb.sh` nhận `LUU=<bản lưu>` để bấm thử từ một bản lưu có sẵn.

## 1.30.0 — gacha trứng, ép phẩm, kinh nghiệm mới, boss giữ đúng sức
Người chơi yêu cầu: "ấp trứng nên làm thành gacha", "ghép cá 2 con giống nhau + vật phẩm để ép ra cá phẩm cấp cao hơn", "gia tăng tỉ lệ exp từ 1 lên nghìn tỉ", vật phẩm phải có gợi ý chỗ tìm, boss đừng tự mạnh lên theo đội.
- `src/gacha.rs` thay đèn thần (`lamp` đã bỏ, `Panel::Den` giữ tên). `State.kn` kho noãn theo khóa "loài|phẩm", `gn` loài đang nhắm, `pity` và `pk` hai bộ đếm chắc chắn, `ep` số lần ép hỏng theo mã cá, `day.ok["ga"]` lượt quay bằng linh thạch trong ngày. Bảng số: `TI_DA`, `CHAC`, `CHAC2`, `NHAM`, `EP`.
- Hỏng khi ép: mất nguyên liệu và linh thạch, noãn hay con trùng còn nguyên. Con bị hòa phải ngoài đội, đang rảnh, không đeo đồ; bấm hai lần mới làm.
- `cho_kiem(loại)` là nơi duy nhất ghi món nào kiếm ở đâu; `App::chi_cho` vẽ các dòng "Thiếu ... Đi tới", dùng ở thẻ ép phẩm và thẻ vật hộ kiếp.
- Kinh nghiệm: `need_x` mới; `need_cu` là thước cũ, các nguồn vẫn cân theo thước cũ rồi nhân `xp_doi(lv)`. `add_exp` chia cho `xp_cham(lv)` (1 tới 4 lần); `add_exp_x` cộng đúng số. Nguồn mới tính theo phần của `need()` thì không cần đổi. `State.xpv` đánh dấu bản lưu đã đổi thước, `fixup` đổi một lần.
- `trum_suc` nay luôn trả (1, 1). Bí cảnh, boss thế giới, đấu lại chủ vị diện vẫn đo theo đội.
- Nhịp đo bằng `nhip.sh`: vừa 45 ngày, chăm 40, ít 73 (bản trước 22, 16, 38). `MP_KEP=1` tắt ghép và ép.
- Nút quản trị "lên 10 cấp" bỏ qua cổng phi thăng, nên đọc nhật ký của người chơi có quyền quản trị thì đừng suy ra nhịp chơi từ cấp cá.
- Trang thử: `gac` (NGU_N, NGU_GT), `ep` (NGU_EP=0..2).

## 1.31.0 — bản đồ thế giới, màn chính mới, đổi giới
Người chơi duyệt hình mẫu ngày 29/12 (hình mẫu dựa trên cách bố trí của game tham khảo, tranh tự vẽ).
- `src/gioi.rs`: `Panel::Gioi`. `CHO` là tâm 25 đảo, dùng chung cho game và `tools/tranh_ai/bando.py` (ghép tranh biển với từng đảo đã tách nền), nên đổi bảng thì phải ghép lại tranh. Tranh là `phong::GIOI + giới` (g1..g4), nạp khi cần như phông cảnh.
- Giới tính theo cốt truyện: `State::gioi()` = quyển của chương đang đi; tiền hiện ở đầu màn hình theo giới này. `my_g()` (theo cảnh giới) vẫn dùng cho giá đột phá.
- Thám cảnh: `tck` quái đã diệt theo vùng, `tcb` số lần hạ boss, `tcn` sao đã nhận quà, `tcg` rương đã mở, `gx` giới đã chào. Bản lưu cũ đếm quái từ 0, boss đã hạ trong truyện tính một lần. Đủ ba sao: `tc_x` = 1,2 trong `hunt_tick`.
- `dinh::Canh::Gi(g)`: cảnh bước sang giới, chạy ngay sau khi nhận vảy của boss chặn cổng; bản lưu đang ở giới cao hơn `gx` thì hiện một lần khi mở game (`gioi_chao`).
- `src/man.rs`: màn chính. Bể vẽ từ mép trên màn hình (`tank().y` = 0). Các ô nổi chỉ hiện khi `noi()`; chỗ chạm của chúng khai ở `noi_chan` để không rải mồi nhầm. `man::DAY` là bề cao thanh dưới. Thanh tiền cũ (`hud`) chỉ còn hiện khi mở bảng.
- Thẻ các hồ và hộp báo bản mới chuyển xuống ngay trên thanh dưới (`y_ho`, `y_tin`).
- Trang thử: `gioi` (NGU_CH, NGU_GG, NGU_GV), `gich` (NGU_GG, NGU_KT).

## 1.31.1 — nút Xem của hộp báo bản mới
Video của người chơi: bấm Xem nhiều lần lúc độ kiếp mà không ăn. `tank_input` nuốt mọi cú chạm trong bể khi `kp` đang chạy, nên phần chừa chỗ cho hộp báo phải xét trước dòng đó. `y_tin` lên đỉnh khi `noi()` sai. Trong `ui_eg`, cú chạm vừa mở bảng không còn bị hiểu là chạm ra ngoài khung. Thử lại: trang `kiep` với NGU_BM=1.

## 1.32.0 — giới vực, mỗi giới một trời một vực
Người chơi: "cấp độ ải ở tam tiên giới không đủ để hình dung 1 trời 1 vực". Trước đó sức địch tăng gần như đường thẳng theo cảnh giới.
- `fish::gv(c)`: thước chung cho cá (`bst`, trừ tốc độ) và địch (`economy::ai_foes`, nên cả quái, boss, bí cảnh, chủ vị diện, tông môn). Sang giới nhảy 5, 20, 30 lần. Ngang cảnh giới thì cân như cũ.
- `fish::set_gv(gioi)` gọi trong `push_mods`: sức của giới mà cốt truyện chưa tới bị phong (`gv_phong`). Chơi thường không gặp vì cổng phi thăng đã đòi hạ boss; chỉ cá lên cấp bằng nút quản trị mới bị.
- Tam Tiên Giới, Vô Thượng dày thêm (`gh`, `ga` trong `ai_foes`). Tháp dùng `battle::cg_thap(n)`. Đế Bá và sát thương đánh trại dùng chiến lực gốc (chia `gv_x`).
- `fmt_num` từ 100 triệu trở lên tự viết gọn (triệu, tỉ, nghìn tỉ). `src/can.rs` đã sinh lại.
- Nhịp: vừa 47 ngày, chăm 41, ít 80. Boss chương 24 là bức tường thật (thử tới vài chục lần).

## 1.33.0 (code 56): 12 từ khóa đồ họa
Người chơi gửi video 12 từ khóa làm đẹp game 3D và muốn áp vào game này. Chuyển sang tranh 2D như sau:
- Procedural noise, normal map, roughness, AO, HDRI sky, SSS: trong hàm `ca` của `fx.rs`. Pháp tuyến dựng từ toạ độ ngang thân `v` và độ sáng tranh bằng dFdx/dFdy (`GL_OES_standard_derivatives`, máy không có thì dùng hướng cố định). Màu trời và màu đáy là uniform `Tr`, `Da`, lấy từ phông cảnh khung hình trước (`phong::moi_truong`). `Tr.a` là độ sáng cảnh: cảnh tối thì bớt tương phản, bớt tối góc.
- Color grade: `gr`; phông cảnh dùng `nenc` (thêm vân sáng trên đáy, tối góc), chỉ khi `inf.y = 1` (lưới của `Gfx::phong`).
- Volumetric light: `water`.
- Soft shadow, planar reflection, motion blur, particles: `anhsang.rs`. Soi gương lật đỉnh ngay trong `fx::vx` nên cá, người, boss dùng chung. Vẽ bản mờ thì qua `anhsang::mo` (bỏ pháp tướng và skin sau lưng).
- Số đợt trên Adreno giữ nguyên 8/6/4. Diện tích tô tăng 3 tới 13%. Hàm mới trong FS phải đặt sau hàm nó gọi, vì `nguon` ghép theo thứ tự trong tệp.

## 1.33.1 (code 57): ba điểm trừ trong bài chấm của một AI khác
- `draw_toast`: đang mở trang thì báo ở y = 6 (đè thanh tiền vài giây, không đè nút của trang); ở bể có hộp bản mới thì nằm trên hộp đó. Xem thử bằng `NGU_TIN=Chữ_cần_thử`.
- Thanh máu tổng trong trận: số dùng `chu_noi` (có viền), dòng Chiến lực có nền tối.
- `vendor/quad-snd`: bản 0.2.8 chỉ sửa `alsa_snd.rs`, máy Linux không có loa hoặc rút loa giữa chừng thì chạy im lặng thay vì panic (bản release đặt panic = "abort" nên panic là sập). Android dùng OpenSL, không đổi.

## 1.34.0 (code 58): trang bị hiện lên người, khung boss, lưu chắc hơn
- `src/mac.rs`: `Mac` (phẩm từng món, cấp cường hóa trung bình, đủ bộ) nằm trong `Look.mac`, tính ở `look()`. Cá vẽ trong `ca_ve` (`mac_ca_sau`, `mac_ca_truoc`, giáp là một đoạn thân vẽ lại bằng màu kim loại), người vẽ trong `nguoi`. Bỏ `do_bay`. Con không phải chủ tướng trong bể đặt `mac.nhe` (chỉ giáp và quan); `lq` bỏ hết phần bay. `mau_do` là màu theo biểu tượng món đồ, khác `rk_color`.
- Đồ trên người: 20 tranh sửa từ 10 hình gốc bằng FLUX.2 klein có ảnh mẫu (`tools/tranh_ai/loi_mac.py`), giữ đúng dáng nên `mac.py` tách lớp bằng cách so với hình gốc trong vùng ghi ở `mac.json`. Lớp nằm chung ảnh `nguoi.webp`, chỗ đặt ở `src/mac_bang.rs`, cùng lưới gió với người (`lop_nguoi`). Tranh sửa nằm ở `goc/mac`. Muốn đóng gói lại hình người thì chạy `mac.py nuong`, đừng chạy riêng `nguoi.py`.
- Boss: `quai_vien` (loại 28 với cờ 32) là viền lửa lấy từ độ che của tranh; `src/khung.rs` là khung trận, ba loại góc `khung1..3` trong `chieu.webp`. Trận boss không dùng `khung` chung (xem `run_legs`), thanh máu lùi vào 30.
- Lưu: `src/moc.rs` ghi có ép xuống bộ nhớ, giữ mốc `moc_<phút>.json` cạnh tệp lưu, tệp chính hỏng thì lấy bản mới nhất đọc được, ghi hỏng hai lần liền thì báo người chơi.
- Thử: NGU_PANEL=mac0..mac3 với NGU_RK, NGU_CH, NGU_LOAI. Máy vẽ và cargo không chạy cùng lúc được (thiếu bộ nhớ).

## 1.34.1 (code 59): ô trang bị có hiệu ứng
- `da::o_song` thay `o_tai` cho ô trang bị (tên `eq<loại><phẩm>` đi qua `o_tai` cũng tự chuyển), đẩy `Tren::Do` hai lượt: trong ô và viền. Vẽ ở `Gfx::o_do_ve` (`mac.rs`). Ô dưới 40 đơn vị hoặc khi `lq` thì đứng yên.
- Thử: NGU_PANEL=do NGU_RK=9 (mỗi món một phẩm) hoặc 0..6, NGU_CH cường hóa.

## 1.35.0 (mã 60): hiệu ứng ô trang bị làm lại
- Tranh mới trong `chieu.webp`: `vien3..vien6` (khung chạm theo phẩm), `nen0..nen5` (nền xám theo loại, game nhuộm màu phẩm). `chieu.py` có `nen_o` cho loại tranh nền.
- `mac.rs`: `long_o(i, rk)` thu lòng ô lại để khung nằm gọn trong chỗ cũ; `KHUNG_O` là cỡ khung, độ lệch tâm và chỗ lóe sáng, đo theo tranh, đổi tranh thì phải đo lại. `o_do_ve` vẽ hai lượt: lòng ô rồi viền.
- `hinh.rs`: `chieu_quet` (vệt sáng theo hình món), `chieu_lua` (lửa ôm hình, luôn bốc lên trời dù món xoay), `vien_lua` (viền ô cháy, có sét). Shader: `chieu()` cờ 1 là quét, cờ 2..9 là lửa kèm hướng; `ringk()` cờ 1 là viền lửa, 2 thêm sét. Số đợt của card vẫn 8/6/4.
- Tên ô vẽ ở lớp cuối (`de_chu`) để hiệu ứng không che chữ.

## 1.35.1 (mã 61): mũi kiếm
- `quat_kiem` bỏ `fx_beam` (đầu sáng nhất của beam là mép cắt thẳng), lửa `vat_lua` cho kiếm từ phẩm 2. Đầu sáng của `fx_beam` phải nằm sau vật khác hoặc ngoài khung.
- `lua`: độ đục giảm dần ở nửa sau. `Mac::mau` và `du_bo_sang` dùng màu vàng cho phẩm Tiên vì màu trắng cộng dồn thì cháy hình.

## 1.36.0 (mã 62): âm thanh và rung
- `assets/am.bin` (61 tệp ogg gói chung) do `tools/am_thanh/lam.py` trộn: tiếng thu CC0 của FSD50K lấy qua sfx-skill (`~/.sfx-skill/library`), plinkfx, tiếng tự tạo ngũ cung Rê. Nguồn từng bản ở `nguon.txt`. Cân độ to sau khi bỏ dưới 230 Hz vì loa điện thoại không kêu tiếng trầm.
- `sound.rs`: mỗi tên vài bản, không phát lại trong 45 ms, tên nào rung máy thì ghi ở `rung_cua`. Test `du_tieng` bắt tên thiếu. Tiếng mới: `gam`, `chieng`, `crit`, `loi`, `deo`, `ren`, `tick`.
- `Battle.amc` là hàng chờ tiếng bạo kích theo độ trễ của đòn. `State.rung0` = 1 là tắt rung. Java `ngRung`, quyền VIBRATE.
- `vendor/quad-snd/mixer.rs`: ép mềm khi nhiều tiếng chồng nhau, đổi tần số bằng nội suy bậc ba.

## 1.37.0 (mã 63): trang bị mới
- `src/bo.rs`: luật của trang bị. `Equip` thêm `l` cấp, `b` bộ, `a` ẩn văn, `d` chí bảo, `m` thang chỉ số (0 là bản cũ, `doi_cu` đổi một lần lúc nạp). Gốc `NEN`, cấp tối đa `CAP`, trị số = gốc x (1 + 1,5% mỗi cấp + 10% mỗi lần cường hóa).
- Ẩn văn, bộ, chí bảo quy về `Pt` (dùng chung với phúc bí cảnh) bằng `bo::tong`, gắn ở `Unit.pt`. Trận đọc `pt_cua(a)` = phúc của đội + đồ của con đó. Máu, công, tốc cộng thẳng trong `bst`; phần còn lại vào chiến lực qua `cp_x`.
- Tinh hoa `State.tinh` từ phân giải và bí cảnh; mảnh chí bảo `State.manh["dq<ô>"]`, đủ 60 thì ghép. Chí bảo không bán, không phân giải được.
- Hình: `dq0..5`, khung `vien7`, vòng `yngu ydem yguong ybut`. Đủ bộ sáu món thì `Gfx::linh_thu` vẽ linh thú sau lưng. Skin bậc 6 dùng chất liệu 23..26 trong `yk`.
- Mô phỏng 30 ngày: nhịp qua chương không đổi so với 1.36.
- Thử: NGU_PANEL=do NGU_BO=1..9, NGU_Y cuộn trang, ao3 là skin độc bản.
- Bốn skin độc bản (chất liệu 23–26) nằm trong shader thứ tư `BO_DQ` của `bosh.rs`. Gộp chung thì shader thiên y cần 48 thanh ghi (2 đợt) thay vì 24 (4 đợt). Trong `yk`, các nhánh phải xếp theo số tăng dần vì `gop_yk` đếm theo thứ tự dòng.

## 1.38.0 (mã 64): bí cảnh sáu cửa, năm độ khó
- `src/bi_loai.rs`: sáu cửa `LO`, luật chồng `sua_luat`, kiếp ấn `kiep_an` (cố định theo vùng, cửa, độ khó), mở khóa `bi_khoa`, mảnh bộ (`BS`, `GHEP`, `bo_ghep`), bộ rơi hôm nay `bo_ngay`. Cửa nào cũng dùng chung bản đồ và trận của `bicanh.rs` (`Bi.k`).
- Bỏ `bi_he`, `bi_vua`, `km`, `kc`: sức địch chỉ theo vùng (`BX`) và độ khó (`DK`). Boss thế giới vẫn theo đội.
- `can::BI` năm hàng, đo lại riêng bằng `QD_BI=1 <bản thử> quy_doi --ignored` (chạy ở gốc dự án). Đội vừa sức (thắng 65% ở Thường) thì Dễ 90%, Khó 10 tới 20%, Ác mộng và Thống khổ 0%; muốn thắng một nửa cần chiến lực khoảng 0,8 / 1 / 1,6 / 3 / 6 lần. Đo bằng `can_bang_do_kho` (MP_VUNG, MP_CUA, MP_LAN).
- Sao di vật tới 5 (`dv_he`), bản cũ đổi một lần ở `bi_chuan` (Thường, Khó, Hiểm cũ thành 2, 3, 3 sao). Cửa phụ nhớ độ khó đã qua ở `State.blo`. Quét nhanh chỉ tới Khó.
- Mô phỏng 30 ngày: chương 20 xong ngày 26,9 (1.37 là 26,8), 82/125 sao.
- Thử: NGU_PANEL=bc<vùng>|bd..|bf..|bx với NGU_CUA=0..5, NGU_KHO=0..4, NGU_Y cuộn trang.

## 1.39.0 (mã 65): linh tính của trang bị
- `src/linhtinh.rs`: hệ của món (`Equip.h`), thần thông (`Equip.n`, bảng `TN`), khai mở tối đa `KHAI_TOI` = 2 (`khai`, `tn_khai`), tẩy luyện (`nn` là cái đang chờ chọn), đổi hệ, Dẫn Lôi lớn dần (`g`). Trận đọc qua `Pt.th`; các móc `tn_*` nằm trong `battle.rs`, `bo.rs`, `chieu.rs`.
- Trị số trên người dùng `Fish::gia(e)`, không dùng thẳng `e.val()` (chưa tính hệ).
- `do_nhat`, `do_hon` xét đồ tốt hơn bằng chiến lực; `do_hon` nhớ kết quả vì được gọi mỗi khung.
- Giá trị thần thông đo bằng `do_gia --ignored`, cột `g` là phần sức cộng vào chiến lực. Đổi trị số thì đo lại. Đòn phụ dùng `thang` chứ không dùng `dmg`, vì `dmg` cho địch thêm nộ.
- Đồ cũ nhận hệ theo linh căn của cá đang đeo và một thần thông (`tn_chuan`, `m` = 2).
- Thử: NGU_PANEL=do NGU_RK=5 NGU_TN=1..25 NGU_TAY=1 NGU_Y=400.
