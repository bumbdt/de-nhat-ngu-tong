# Tranh gốc của Đệ Nhất Ngư Tông

Tranh đã tách nền, trước khi đóng gói vào game. Vẽ bằng FLUX.2 klein 4B (Apache 2.0), tách nền bằng BiRefNet (MIT). Cách làm xem `tools/tranh_ai/README.md` ở nhánh `main`.

- `ca/`: 62 loài cá, `_canh` vây bướm, `_sung` sừng. Đỏ là thân, xanh là vây, trắng là phần trung tính: đây là mã màu để game nhuộm theo gen.
- `boss/`: 25 boss, Lão Rùa (`rua`), Tiểu Hà (`ha`), sư phụ (`su`), cổng Vũ Môn (`mon`), Đế Bá Điện (`dien`), lá cờ lụa (`phuon`).
- `phong/`: phông cảnh 576x1024, `be0`..`be4` kiểu bể, `v01`..`v25` vùng của từng chương. Khi đóng gói mới phóng to bằng Real-ESRGAN (BSD-3-Clause).
- `do/`: đồ trang trí trong bể, đạo cụ lò đan, đèn thần, ngai, đá mỏ, nhím biển.
- `nguoi/`: mười hình người khi cá hóa hình, `_0` nam, `_1` nữ. Áo đỏ ngọc nhuộm theo màu thân cá, lụa xanh lam nhuộm theo màu vây.
- `map/`: núi của bản đồ tông môn (`nui`) và mười lăm tòa nhà.
- `chieu/`: 52 tranh chiêu, 10 tranh cảnh thiên kiếp (`k_`) và 20 biểu tượng trạng thái (`t_`), nền đen, chưa tách; `chieu.py` lấy độ trong từ độ sáng. Vật hộ kiếp (`vk`) đã tách nền, bản chưa tách là `goc_vk` (đóng gói thì đặt vào thư mục con `goc` với tên `vk`).
- Cũng trong `chieu/`: 42 pháp bảo (`eq<loại><phẩm>`, loại 0 tới 5 là phi kiếm, giáp vảy, linh châu, vân bào, ngọc quan, ngọc bội, phẩm 0 tới 6), cuộn Thiên Ti (`ti`), thiên y (`ao`), đều đã tách nền.
- Rồng vàng 25 vảy nằm trong `boss/`: `daurong`, `duoirong`, `thanrong`, `lan`.

Đóng gói lại: đổi sang PNG rồi chạy `python3 tools/tranh_ai/ca.py nuong <thư mục ca>` hoặc `python3 tools/tranh_ai/boss.py nuong <thư mục boss>`. `phong/` dùng `phong.py`, `do/` dùng `do.py`, `nguoi/` dùng `nguoi.py`, `map/` dùng `map.py`, `chieu/` dùng `chieu.py` trong cùng thư mục.
