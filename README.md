# Tranh gốc của Đệ Nhất Ngư Tông

Tranh đã tách nền, trước khi đóng gói vào game. Vẽ bằng FLUX.2 klein 4B (Apache 2.0), tách nền bằng BiRefNet (MIT). Cách làm xem `tools/tranh_ai/README.md` ở nhánh `main`.

- `ca/`: 62 loài cá, `_canh` vây bướm, `_sung` sừng. Đỏ là thân, xanh là vây, trắng là phần trung tính: đây là mã màu để game nhuộm theo gen.
- `boss/`: 25 boss, Lão Rùa (`rua`), Tiểu Hà (`ha`), sư phụ (`su`), cổng Vũ Môn (`mon`), Đế Bá Điện (`dien`), lá cờ lụa (`phuon`).

Đóng gói lại: đổi sang PNG rồi chạy `python3 tools/tranh_ai/ca.py nuong <thư mục ca>` hoặc `python3 tools/tranh_ai/boss.py nuong <thư mục boss>`.
