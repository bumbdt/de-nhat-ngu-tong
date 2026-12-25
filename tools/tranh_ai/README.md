# Tranh vẽ bằng AI mã nguồn mở

Từ bản 1.19.0, cá, boss và nhân vật dùng tranh do AI vẽ, chạy ngay trên máy (chỉ CPU, 7 GB RAM là đủ), không tốn phí.

| Thứ | Dùng làm gì | Giấy phép | Nguồn |
|---|---|---|---|
| FLUX.2 klein 4B, bản INT8 của OpenVINO | vẽ tranh từ lời tả | Apache 2.0 | huggingface.co/OpenVINO/FLUX.2-klein-4B-int8-ov, bản `55d5dfb459d6062aca6d491e553f6d3890d1f9c8` |
| BiRefNet lite | tách nền | MIT | huggingface.co/onnx-community/BiRefNet_lite-ONNX, bản `de15b22ba131738a16dff04aab8bdf8dc32e3ac1` |
| Real-ESRGAN general x4v3 | phóng to phông cảnh | BSD-3-Clause | huggingface.co/mlx-community/Real-ESRGAN-general-x4v3, bản `e9a382fa779f227abf65ad49d4e5b90c1202d683` |
| OpenVINO 2026.5.1 | chạy hai mô hình trên CPU | Apache 2.0 | `pip install openvino==2026.5.1 tokenizers==0.22.2` |

## Các bước
1. `python3 -I loi_ca.py viec.json 4 koi,rong` viết lời tả (cá). Boss và nhân vật: `loi_boss.py`. Hình người, phong cảnh: `loi_khac.py`.
2. `KLEIN_MA=288 KLEIN_DQ=32 python3 -I ve.py viec.json ra/` vẽ. Tranh 736x448 mất khoảng 100 giây trên 2 nhân CPU, 896x704 khoảng 190 giây. Mỗi khâu là một tiến trình riêng để vừa bộ nhớ. Bị ngắt giữa chừng thì chạy lại đúng lệnh đó, tranh nào xong rồi sẽ được bỏ qua.
3. `python3 -I tachnen.py ra/x_t.png ra/x.png` tách nền. Đừng chạy cùng lúc với bước 2, sẽ hết bộ nhớ.
4. Gom tranh đã chọn vào một thư mục, tên tệp là mã loài: `python3 ca.py nuong <thư mục>` (cá) hoặc `python3 boss.py nuong <thư mục>` (boss, nhân vật).
   Xem thử cá trước khi nướng: `python3 ca.py xem <thư mục> /tmp/x.png koi,rong`.

### Phông cảnh (5 kiểu bể, 25 vùng)
Vẽ cỡ 576x1024 bằng `loi_khac.py`, khoảng 4 phút một tấm, không tách nền. Gom vào một thư mục với tên `be0`..`be4`, `v01`..`v25` rồi
`python3 -I phong.py <thư mục tranh> <thư mục trọng số Real-ESRGAN> [tên,tên]`: phóng lên 1152x2048, ghi `assets/phong/*.webp` và `src/phong_bang.rs`.
Mặt đất trong tranh nằm ở phần nào thì ghi vào `DAT` trong `phong.py`, game đặt chân nhân vật trùng chỗ đó.

### Đồ trang trí, đạo cụ
`loi_do.py` viết lời tả, vẽ rồi tách nền như trên, sau đó `python3 -I do.py nuong <thư mục>` ghi `assets/canh.webp` và `src/canh_bang.rs`.

### Hình người, bản đồ tông môn, rồng vàng
- Người: `loi_nguoi.py`, tách nền, đo lại `nguoi.json` rồi `python3 -I nguoi.py xem <thư mục> /tmp/x.png` (xem thử bốn cách nhuộm) và `nguoi.py nuong <thư mục>`.
- Bản đồ: `loi_map.py nui|lau|thang`, rồi `python3 -I map.py nuong <thư mục> <thư mục trọng số Real-ESRGAN>`.
- Rồng: `loi_map.py rong`, bỏ chung thư mục tranh boss rồi chạy `boss.py`.

### Hình chiêu thức, biểu tượng trạng thái
- `loi_chieu.py` (52 hình chiêu) và `loi_tt.py` (20 biểu tượng, vẽ 256x256) viết lời tả trên nền đen tuyền. Không tách nền bằng BiRefNet: `chieu.py` lấy độ sáng làm độ đậm nên lửa, sét, sương giữ được phần mờ.
  Vật đặc (núi, chuông, đầu thú) khai ở `DAC` kèm ngưỡng sáng, phần tối bên trong sẽ được lấp lại.
- `python3 -I chieu.py xem <thư mục> /tmp/x.jpg` xem trên nền sáng và tối, `chieu.py nuong <thư mục>` ghi `assets/chieu.webp` và `src/chieu_anh.rs`. Test `tranh_chieu_du` nhắc nếu chiêu nào thiếu hình.

## Cách tả
- Cá: thân đỏ ngọc, vây xanh lam, bụng trắng. Đó là mã màu, `ca.py` tách thành ba kênh rồi shader nhuộm theo gen. Đừng viết "mask" hay "flat color", tranh sẽ phẳng như hoạt hình.
- Loài dáng lạ thì tả hình bóng trước ("The silhouette of this fish is a nearly perfect circle: ...") rồi mới tới tên loài.
- Luôn có "isolated on a plain flat light gray background, no shadow". Mọi con quay mặt sang trái.
- Bị khung cắt mất tay chân thì tả "seen from head to toe", "small in the frame" rồi đổi hạt giống; cắt nhẹ ở đầu lông, góc cồn cát thì vót lại bằng OpenCV cho nhanh.
- Cảnh dưới nước: phải nói rõ "completely submerged under water, no sky, no clouds, no water surface seen from above", không thì thành cảnh trên bờ. Dặn chừa giữa tranh trống, vật để hai bên, vì cá và nhân vật đứng giữa.
- Loài mà mô hình vẽ mãi không ra dáng (cá mập đầu búa): vẽ cho đúng phần thân rồi sửa đầu bằng OpenCV và cọ tay, xem `loi_bua.py`.
- Boss: tả đặc điểm theo cốt truyện trong `assets/truyen.txt`, thêm "Semi-realistic Chinese xianxia fantasy mobile game boss art".

Tranh gốc đã tách nền nằm ở nhánh `tranh-goc` của kho này.
