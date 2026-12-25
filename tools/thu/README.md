# Đồ nghề thử game trên máy ảo

Bản chép của các kịch bản nằm ở `/home/claude/rt` lúc làm việc. Đường dẫn bên trong viết cứng theo chỗ đó, sang máy khác thì sửa lại.
Màn hình ảo: `Xvfb :7` cho bot, `Xvfb :8` cho chụp ảnh.

| Kịch bản | Dùng để |
|---|---|
| `ckk.sh <cây mã> <thư mục dựng> check\|build\|test` | dựng game, in lỗi gọn. `test` chỉ dựng, chạy bằng `RUST_TEST_THREADS=1 <tệp>` |
| `xt3.sh <ra.jpg> "giây" trang[:ENV=..,ENV=..] ...` | chụp nhiều trang, ba ảnh một hàng |
| `khoe.sh <ra.jpg> <số cột> "Tựa\|trang:ENV=..\|giây" ...` | ảnh có tựa để gửi người chơi |
| `ghepanh.py <ra.jpg> <số cột> "Tựa\|tệp.png" ...` | ghép ảnh có sẵn thành ảnh có tựa |
| `kiep.sh`, `xt.sh` | một cảnh ở nhiều thời điểm |
| `kb.sh <ra.jpg> "<kịch bản>"` | bấm theo kịch bản rồi chụp. `LUU=<bản lưu>` để bắt đầu từ một bản lưu có sẵn, dùng thử việc lên bản mới từ bản cũ |
| `chaybot2.sh <khung> <hạt...>` | bot bấm bừa, khoảng 500 lần bấm với 4500 khung. Chép game vào `/tmp/game_bot` trước |
| `chaybot3.sh <khung> <trang,trang> <hạt...>` | như trên nhưng đi lần lượt các trang kê sẵn |
| `giong.sh "<env A>" <game A> "<env B>" <game B> trang ...` | chụp đứng giờ (`NGU_DUNG=1`) bằng hai cách rồi so từng điểm ảnh. Sửa shader hay cách vẽ mà không định đổi hình thì phải ra 0% |
| `demve.sh <game> trang ...` | số lệnh vẽ, ms một khung; thêm `NGU_TO_ANH=1` thì ra số điểm ảnh từng loại hình, từng shader |
| `dogio.sh <game> trang ...` | ms một khung trên máy ảo (không có card đồ họa nên chỉ để so tương đối) |
| `nhip.sh <thư mục> <hạt...>` | mô phỏng ba kiểu người chơi, in ngày mở từng chương |
| `canboss.sh`, `chinhsuc.py`, `ghi_cvx.py` | chỉnh sức boss, chủ vị diện |
| `es2.py <tệp>` | dựng thử ba shader bằng WebGL (cùng ngữ pháp GLES 2 của điện thoại) |
| `ir3.py <tệp> [hàm...\|het]` | đo số lệnh, số thanh ghi, số đợt điểm ảnh chạy song song trên Adreno 750 |
| `ir3bo.py <tệp> "0,22,23" ...` | thử ghép các loại hình thành một shader rồi đo |

`<tệp>` của ba dòng cuối do game ghi ra: `NGU_GHI_SH=/tmp/sh.txt NGU_SHOT=/tmp/o.png NGU_FRAMES=5 <game>`.

## Trình biên dịch Adreno

`ir3.py` gọi `ir3_compiler` của Mesa (mã nguồn mở, không phải trình biên dịch thật của Qualcomm, nhưng cùng bộ lệnh và cùng cỡ thanh ghi nên so hơn kém được).

```
git clone --depth 1 --branch mesa-25.0.7 https://gitlab.freedesktop.org/mesa/mesa.git s25
git -C s25 apply <repo>/tools/thu/mesa_ir3.patch
apt-get install flex libdrm-dev; pip install meson mako pyyaml packaging
meson setup b25 s25 -Dbuildtype=release -Dtools=freedreno -Dgallium-drivers=freedreno -Dvulkan-drivers= -Dplatforms= -Dglx=disabled -Degl=disabled -Dgbm=disabled -Dgles1=disabled -Dllvm=disabled -Dgallium-vdpau=disabled -Dgallium-va=disabled -Dvideo-codecs= -Dzstd=disabled
ninja -C b25 src/gallium/drivers/freedreno/ir3_compiler
```

Đọc kết quả: "đợt" là số nhóm 128 điểm ảnh card giữ được cùng lúc. Mỗi điểm ảnh giữ chỗ theo nhánh nặng nhất của cả shader, nên tách một nhánh nặng ra shader riêng thì mọi thứ còn lại đều nhanh lên. Dưới 4 đợt là mỗi lần đọc ảnh card phải đứng chờ.
