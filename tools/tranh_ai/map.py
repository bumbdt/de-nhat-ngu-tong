"""Đóng gói bản đồ tông môn: assets/nui.webp (alpha nhân sẵn) và src/nui_bang.rs.
dùng: python3 -I map.py nuong <thư mục: nui.png nền núi, phi.png tang.png ... đã tách nền> [thư mục trọng số Real-ESRGAN]
Mây khói và hạc (goc_map) là tranh cũ, nhỏ nên giữ lại."""
import json, os, subprocess, sys, tempfile
import cv2, numpy as np
from PIL import Image
DAY = os.path.dirname(os.path.abspath(__file__)); GOC = os.path.join(DAY, "..", ".."); MW, MH = 366.0, 1180.0; DPV, RONG = 3.7, 2048
# phần của tranh nền lấy vào bản đồ (trái, trên, phải, dưới): bỏ bớt hai mép để thềm cỏ rộng ra
CAT = (.100, .0615, .900, .9685)
# tòa nhà: rộng, cao tối đa trong game (đơn vị)
LAU = {"chinh": (172, 150), "cong": (134, 122), "dan": (134, 116), "deba": (132, 126), "dong": (126, 114), "hoi": (124, 116), "khi": (128, 114), "mo": (128, 114), "phi": (132, 140), "tang": (118, 130), "thap": (98, 162), "thuong": (134, 118), "tien": (124, 114), "tuyen": (134, 108), "vuon": (138, 100)}

def main(d, trong):
    tam = tempfile.mkdtemp(); f = f"{d}/nui.png"
    if trong: subprocess.run([sys.executable, "-I", os.path.join(DAY, "phongto.py"), trong, "1280", f"{f}={tam}/nui.png"], check=True, env={**os.environ, "GIU": "0.9"}); f = f"{tam}/nui.png"
    nen = Image.open(f).convert("RGB"); W, H = nen.size; nen = nen.crop((round(W * CAT[0]), round(H * CAT[1]), round(W * CAT[2]), round(H * CAT[3]))); print("nền", nen.size, "lệch tỉ lệ %.3f" % (nen.height / nen.width / (MH / MW))); nen = np.asarray(nen.resize((1024, round(1024 * MH / MW)), Image.LANCZOS)); M = {}
    for k, (w0, h0) in LAU.items():
        p = f"{d}/{k}.png"
        if not os.path.exists(p): print("thiếu", k); continue
        a = cv2.imread(p, cv2.IMREAD_UNCHANGED).astype(np.float32) / 255; al = a[..., 3]; ys, xs = np.nonzero(al > .05); a = a[ys.min():ys.max() + 1, xs.min():xs.max() + 1]; a = np.dstack([a[..., 2::-1] * a[..., 3:], a[..., 3:]])
        z = min(w0 / a.shape[1], h0 / a.shape[0]); w, h = a.shape[1] * z, a.shape[0] * z; q = min(1.0, DPV * z); M["l_" + k] = (cv2.resize(a, (round(a.shape[1] * q), round(a.shape[0] * q)), interpolation=cv2.INTER_AREA), w, h)
    g = json.load(open(DAY + "/goc_map.json")); G = np.asarray(Image.open(DAY + "/goc_map.webp").convert("RGBA")).astype(np.float32) / 255
    for t, (x, y, w, h, uw, uh) in g.items(): M[t] = (G[y:y + h, x:x + w], uw, uh)
    NW, NH = nen.shape[1], nen.shape[0]; o = {}; day = [(NW + 6, 2, RONG, 0)]  # xếp theo hàng: cột phải trước, hết chỗ thì xuống dưới nền
    x, y, cao_h = NW + 6, 2, 0; trai = NW + 6
    for t in sorted(M, key=lambda t: -M[t][0].shape[0]):
        h, w = M[t][0].shape[:2]
        if x + w + 2 > RONG: x = trai; y += cao_h + 4; cao_h = 0
        if trai > 2 and y + h > NH: trai = x = 2; y = max(y, NH + 6); cao_h = 0
        o[t] = (x, y, w, h); x += w + 4; cao_h = max(cao_h, h)
    H = -(-max(NH + 4, y + cao_h + 2) // 4) * 4; A = np.zeros((H, RONG, 4), np.float32); A[2:2 + NH, 2:2 + NW, :3] = nen / 255.0; A[2:2 + NH, 2:2 + NW, 3] = 1
    for t, (x, y, w, h) in o.items(): A[y:y + h, x:x + w] = M[t][0]
    p = GOC + "/assets/nui.webp"; Image.fromarray((A * 255 + .5).clip(0, 255).astype(np.uint8), "RGBA").save(p, "WEBP", quality=88, alpha_quality=95, method=6, exact=True)
    with open(GOC + "/src/nui_bang.rs", "w") as f:
        f.write("// Sinh ra bởi tools/tranh_ai/map.py, đừng sửa tay.\npub const CAO: f32 = %d.0;\n/// nền núi: ô trong ảnh (x, y, rộng, cao điểm ảnh) và cỡ trong game\npub const NEN: [f32; 6] = [2.0, 2.0, %.1f, %.1f, %.1f, %.1f];\n/// tranh rời: tên, ô trong ảnh, cỡ trong game; tòa nhà có gốc ở giữa mép dưới\npub const T: [(&str, [f32; 6]); %d] = [\n" % (H, NW, NH, MW, MH, len(o)))
        for t in sorted(o): f.write('    ("%s", [%s]),\n' % (t, ", ".join("%.1f" % v for v in (*o[t], *M[t][1:]))))
        f.write("];\n")
    print(len(o), "tranh", (RONG, H), os.path.getsize(p) // 1024, "KB")
if __name__ == "__main__": main(sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)
