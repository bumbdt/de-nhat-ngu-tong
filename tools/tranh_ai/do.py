"""Đóng gói đồ trang trí trong bể và đạo cụ các cảnh: assets/canh.webp (alpha nhân sẵn) và src/canh_bang.rs.
dùng: python3 -I do.py nuong <thư mục tranh đã tách nền>
Tên tệp là khóa của CO. Bong bóng và lưới (goc_canh) là tranh vẽ bằng công thức từ trước, trong suốt nên giữ lại."""
import json, os, sys
import cv2, numpy as np
DAY = os.path.dirname(os.path.abspath(__file__)); GOC = os.path.join(DAY, "..", ".."); DPV, RONG = 3.0, 2048
# tên trong tệp: (tên trong game, rộng, cao tối đa tính bằng đơn vị, gốc đặt ở đâu)
CO = {"cung": ("d_cung", 226, 178, "day"), "thap": ("d_thap", 112, 156, "day"), "mon": ("d_mon", 196, 152, "day"), "cau": ("d_cau", 158, 80, "day"), "tau": ("d_tau", 176, 128, "day"),
      "cay": ("d_cay", 176, 168, "day"), "nui": ("d_nui", 164, 118, "day"), "ruong": ("d_ruong", 100, 82, "day"), "sen": ("d_sen", 122, 82, "day"), "so": ("d_so", 74, 60, "day"),
      "san": ("d_san", 104, 98, "day"), "neo": ("d_neo", 78, 98, "day"), "sao": ("d_sao", 54, 50, "day"), "sui": ("d_sui", 62, 60, "day"), "chau": ("d_chau", 76, 86, "day"),
      "den": ("d_den", 60, 110, "treo"), "sua": ("d_sua", 88, 128, "sua"), "rong": ("rong", 60, 132, "day"), "da": ("da", 92, 56, "day"), "ngai": ("ngai", 152, 114, "day"),
      "lodan": ("lo_dan", 198, 206, "day"), "denthan": ("den_than", 190, 132, "day"), "nhim": ("nhim", 78, 78, "giua"), "damo": ("da_mo", 200, 156, "giua")}

def main(d):
    M = {}
    for f, (ten, w0, h0, goc) in CO.items():
        p = f"{d}/{f}.png"
        if not os.path.exists(p): print("thiếu", f); continue
        a = cv2.imread(p, cv2.IMREAD_UNCHANGED).astype(np.float32) / 255; al = a[..., 3]; ys, xs = np.nonzero(al > .05); a = a[ys.min():ys.max() + 1, xs.min():xs.max() + 1]; a = np.dstack([a[..., 2::-1] * a[..., 3:], a[..., 3:]])
        k = min(w0 / a.shape[1], h0 / a.shape[0]); w, h = a.shape[1] * k, a.shape[0] * k; z = min(1.0, DPV * k); a = cv2.resize(a, (max(1, round(a.shape[1] * z)), max(1, round(a.shape[0] * z))), interpolation=cv2.INTER_AREA)
        chan = a[int(a.shape[0] * .72):, :, 3].sum(0); cx = float((chan * np.arange(len(chan))).sum() / max(chan.sum(), 1e-3)) / a.shape[1] * w
        ox, oy = {"day": ((cx + w / 2) / 2, h - 3), "treo": (w / 2, 4.0), "sua": (w / 2, h * .36), "giua": (w / 2, h / 2)}[goc]
        M[ten] = (a, w, h, ox, oy)
    g = json.load(open(DAY + "/goc_canh.json")); G = cv2.imread(DAY + "/goc_canh.webp", cv2.IMREAD_UNCHANGED).astype(np.float32)[..., [2, 1, 0, 3]] / 255
    for t, (x, y, w, h, uw, uh, ox, oy) in g.items(): M[t] = (G[y:y + h, x:x + w], uw, uh, ox, oy)
    ds = sorted(M, key=lambda t: -M[t][0].shape[0]); x = y = 2; cao = 0; o = {}
    for t in ds:
        h, w = M[t][0].shape[:2]
        if x + w + 2 > RONG: x = 2; y += cao + 4; cao = 0
        o[t] = (x, y, w, h); x += w + 4; cao = max(cao, h)
    H = -(-(y + cao + 2) // 4) * 4; A = np.zeros((H, RONG, 4), np.float32)
    for t, (x, y, w, h) in o.items(): A[y:y + h, x:x + w] = M[t][0]
    from PIL import Image
    p = GOC + "/assets/canh.webp"; Image.fromarray((A * 255 + .5).clip(0, 255).astype(np.uint8), "RGBA").save(p, "WEBP", quality=88, alpha_quality=95, method=6, exact=True)
    with open(GOC + "/src/canh_bang.rs", "w") as f:
        f.write("// Sinh ra bởi tools/tranh_ai/do.py, đừng sửa tay.\n/// tên, ô trong ảnh (x, y, rộng, cao điểm ảnh), cỡ trong game (rộng, cao), gốc (x, y) tính từ góc trên trái\npub const CAO: f32 = %d.0;\npub const T: [(&str, [f32; 8]); %d] = [\n" % (H, len(o)))
        for t in sorted(o): f.write('    ("%s", [%s]),\n' % (t, ", ".join("%.1f" % v for v in (*o[t], *M[t][1:]))))
        f.write("];\n")
    print(len(o), "tranh", (RONG, H), os.path.getsize(p) // 1024, "KB")
if __name__ == "__main__": main(sys.argv[2])
