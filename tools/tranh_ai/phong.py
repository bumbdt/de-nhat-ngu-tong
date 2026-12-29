"""Đóng gói phông cảnh vào assets/phong/*.webp (1152 x 2048), game nạp từng tấm khi cần (src/phong.rs).
dùng: python3 -I phong.py <thư mục tranh 576x1024> <thư mục trọng số phóng to> [tên,tên,...]
Tên tranh: be0..be4 (Bích Hải, Hoàng hôn, Cổ lâm, Dạ nguyệt, Tiên cảnh), v01..v25 (vùng của chương)."""
import os, subprocess, sys, tempfile
import numpy as np
from PIL import Image
DAY = os.path.dirname(os.path.abspath(__file__)); RA = os.path.join(DAY, "..", "..", "assets", "phong"); CHAT = 80
TEN = [f"be{i}" for i in range(5)] + [f"v{i:02d}" for i in range(1, 26)] + [f"g{i}" for i in range(1, 5)]
# mặt đất của tranh nằm ở phần nào tính từ trên xuống: game đặt chỗ này trùng với chân cảnh
DAT = {"g1": .90, "g2": .90, "g3": .90, "g4": .90, "v02": .88, "v03": .90, "v04": .94, "v05": .90, "v06": .90, "v07": .90, "v08": .90, "v09": .90, "v11": .95, "v12": .92, "v13": .93, "v14": .96, "v16": .84, "v17": .91, "v18": .95, "v19": .90, "v20": .92, "v21": .95, "v22": .90, "v23": .85, "v24": .95, "v25": .94}

if __name__ == "__main__":
    d, goc = sys.argv[1], sys.argv[2]; ds = sys.argv[3].split(",") if len(sys.argv) > 3 else TEN; tam = tempfile.mkdtemp(); os.makedirs(RA, exist_ok=True)
    co = [t for t in ds if os.path.exists(f"{d}/{t}.png")]; print("thiếu:", [t for t in ds if t not in co])
    if co: subprocess.run([sys.executable, "-I", os.path.join(DAY, "phongto.py"), goc, "1152", *[f"{d}/{t}.png={tam}/{t}.png" for t in co]], check=True, env={**os.environ, "GIU": "0.9"})
    n = 0
    for t in co: Image.open(f"{tam}/{t}.png").convert("RGB").save(f"{RA}/{t}.webp", "WEBP", quality=CHAT, method=6); n += os.path.getsize(f"{RA}/{t}.webp"); os.remove(f"{tam}/{t}.png")
    print(len(co), "tranh", n // 1024, "KB")
    with open(os.path.join(DAY, "..", "..", "src", "phong_bang.rs"), "w") as f:
        f.write("// Sinh ra bởi tools/tranh_ai/phong.py, đừng sửa tay.\n/// mỗi tranh: mặt đất nằm ở phần nào (0 trên, 1 dưới), màu trên và màu dưới để hiện trong lúc tranh đang nạp\npub const B: [(f32, u32, u32); %d] = [\n" % len(TEN))
        for t in TEN:
            m = np.asarray(Image.open(f"{RA}/{t}.webp").convert("RGB").resize((9, 16), Image.BOX)).astype(int); h = lambda v: "0x%02x%02x%02x" % tuple(int(x) for x in v.mean((0, 1)))
            f.write("    (%.3f, %s, %s), // %s\n" % (DAT.get(t, .86), h(m[:5]), h(m[-4:]), t))
        f.write("];\n")
