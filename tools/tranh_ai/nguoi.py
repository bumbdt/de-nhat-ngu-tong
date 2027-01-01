"""Đóng gói hình người khi cá hóa hình: assets/nguoi.webp (màu), assets/nguoi_mn.webp (mặt nạ) và src/nguoi_bang.rs.
dùng: python3 -I nguoi.py xem|nuong <thư mục tranh đã tách nền>   (tên tệp: tuong_0.png ... ve_1.png, 0 nam, 1 nữ)
Đỏ ngọc trong tranh là chỗ nhuộm màu thân cá, xanh lam là chỗ nhuộm màu vây: ở đây đổi thành xám và ghi vào mặt nạ."""
import json, os, sys
import cv2, numpy as np
DAY = os.path.dirname(os.path.abspath(__file__)); GOC = os.path.join(DAY, "..", ".."); VAI = ["tuong", "su", "tran", "sat", "ve"]
OW, OH, COT = 552, 750, 5            # ô của một hình, số cột
NX, NY = 9, 13                       # lưới uốn
# đo bằng tay trên tranh gốc: lat 1 là phải lật ngang cho mặt quay sang phải; dau, chan: đỉnh đầu và gót chân (phần của tranh); mat: tâm mặt và bán kính (chừa môi, má khỏi bị nhuộm); sang: chỗ lóe sáng; da, quan: ô phải đưa về màu da thuộc; chua: ô không nhuộm (bàn chân trần); ep: ô vải sáng quá phải nhuộm cho hết
DO = json.load(open(os.path.join(DAY, "nguoi.json"))) if os.path.exists(os.path.join(DAY, "nguoi.json")) else {}

def mat_na(a, mat=None, chua=(), ep=()):
    """a: BGRA uint8 -> (đỏ, lam) 0..1"""
    b, g, r, al = [a[..., i].astype(np.float32) / 255 for i in range(4)]; mx = np.maximum(np.maximum(r, g), b); mn = np.minimum(np.minimum(r, g), b); c = mx - mn; s = c / np.maximum(mx, 1e-3)
    m = lambda x, p, q: np.clip((x - p) / (q - p), 0, 1)
    h = (g - b) / np.maximum(c, 1e-3); nguong = .16 + .50 * np.clip(s - .5, 0, .4)      # sắc: 0 là đỏ thuần, càng lên càng ngả cam, vàng (da nâu .25, vàng kim .65)
    do = m(r - g, .05, .13) * m(s, .28, .44) * np.clip((nguong + .07 - h) / .07, 0, 1) * m(b - r, .11, .04)   # đỏ ngọc, kể cả mặt trong áo choàng ngả tím
    lam = m(b - r, .06, .16) * m(s, .10, .24) * m(b - g, -.10, .0)                      # xanh lam, kể cả chỗ lụa sáng gần trắng
    if mat is not None:
        h, w = do.shape; y, x = np.mgrid[0:h, 0:w]; d = np.hypot((x - mat[0]) / mat[2], (y - mat[1]) / (mat[2] * 1.25)); giu = np.clip((d - .85) / .3, 0, 1); do *= giu; lam *= np.maximum(giu, 0)
    H, W = do.shape
    def o(b): x0, y0, x1, y1 = b; k = np.zeros((H, W), np.float32); k[int(y0 * H):int(y1 * H), int(x0 * W):int(x1 * W)] = 1; return cv2.GaussianBlur(k, (0, 0), 5)
    for b_ in chua: do *= 1 - o(b_)
    for b_ in ep: do = np.maximum(do, o(b_) * m(r - b, .15, .30) * m(s, .35, .50))
    lam *= 1 - do; return cv2.GaussianBlur(do, (0, 0), .8) * (al > .02), cv2.GaussianBlur(lam, (0, 0), .8) * (al > .02)

def mot(f, ten):
    a = cv2.imread(f, cv2.IMREAD_UNCHANGED); q = DO.get(ten, {}); H, W = a.shape[:2]; a[..., 3] = (np.clip((a[..., 3].astype(np.float32) / 255 - .04) / .50, 0, 1) * 255).astype(np.uint8)  # chỗ tách nền còn trong mờ (ủng, lụa) thì cho đặc lại
    for ten_o in ("da", "quan"):  # da: chỗ máy vẽ nhuốm xanh mà đáng ra là da thuộc sẫm (ủng); quan: chỗ hở đùi thì thành quần da. Đưa về màu da thuộc, khỏi bị nhuộm
        for x0, y0, x1, y1 in q.get(ten_o, []):
            m = np.zeros((H, W), np.float32); m[int(y0 * H):int(y1 * H), int(x0 * W):int(x1 * W)] = 1; m = cv2.GaussianBlur(m, (0, 0), 7); c = a[..., :3].astype(np.float32); l = c @ np.array([.11, .59, .30], np.float32)
            if ten_o == "quan": mx, mn = c.max(-1), c.min(-1); h = (c[..., 1] - c[..., 0]) / np.maximum(c[..., 2] - c[..., 0], 1); m = np.minimum(1, m * 1.3) * cv2.GaussianBlur(((h > .20) & (h < .75) & (mx > 105) & (mx - mn > 12)).astype(np.float32), (0, 0), 1.6).clip(0, .5) * 2
            m = m[..., None]; a[..., :3] = (c * (1 - m) + (24 + .30 * l)[..., None] * np.array([1.04, .98, .95], np.float32) * m).clip(0, 255).astype(np.uint8)
    al = a[..., 3]; ys, xs = np.nonzero(al > 12); x0, x1, y0, y1 = xs.min(), xs.max() + 1, ys.min(), ys.max() + 1
    dau, chan = q.get("dau", y0 / H) * H, q.get("chan", y1 / H) * H; mat = [q["mat"][0] * W, q["mat"][1] * H, q["mat"][2] * W] if "mat" in q else None
    do, lam = mat_na(a, mat, q.get("chua", ()), q.get("ep", ())); rgb = a[..., 2::-1].astype(np.float32) / 255; v = rgb.max(-1)
    for m, day in ((do, .50), (lam, .58)):  # màu gốc -> xám, độ sáng trung bình đưa về mức giữa để nhuộm màu nào cũng đủ khối
        w = m * (al / 255.0); tb = (v * w).sum() / max(w.sum(), 1); x = np.clip(v / max(tb, .05) * day, 0, 1.25); x = np.where(x > .8, .8 + (x - .8) * .45, x); rgb = rgb * (1 - m[..., None]) + x[..., None] * m[..., None]
    a = np.dstack([rgb, al / 255.0, do, lam]); a[..., :3] *= a[..., 3:4]; sang = [p[:] for p in q.get("sang", [])]; mt = (mat or [W / 2, dau + (chan - dau) * .08, 30])[:2]; a = a[y0:y1, x0:x1]; dau -= y0; chan -= y0; mt = [mt[0] - x0, mt[1] - y0]; sang = [[p[0] * W - x0, p[1] * H - y0] for p in sang]; tam = q.get("tam", None); tam = (tam * W - x0) if tam else mt[0]
    goc = (x0, y0, q.get("lat", 0), a.shape[1])
    if q.get("lat"): a = a[:, ::-1].copy(); w = a.shape[1]; mt[0] = w - mt[0]; tam = w - tam; sang = [[w - p[0], p[1]] for p in sang]
    k = min(620 / (chan - dau), (OW - 6) / a.shape[1], (OH - 6) / a.shape[0]); a = np.dstack([cv2.resize(a[..., i:i + 3], (round(a.shape[1] * k), round(a.shape[0] * k)), interpolation=cv2.INTER_AREA) for i in (0, 3)]).clip(0, 1)
    # độ bay của từng nút lưới: vải và dải lụa ở xa phần cứng (da, giáp, binh khí) thì bay nhiều
    h, w = a.shape[:2]; cung = ((a[..., 3] > .5) & (a[..., 4] + a[..., 5] < .4)).astype(np.uint8); cung = cv2.morphologyEx(cung, cv2.MORPH_OPEN, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (17, 17))); xa = cv2.distanceTransform(1 - cung, cv2.DIST_L2, 5)
    gx = np.linspace(0, w - 1, NX).round().astype(int); gy = np.linspace(0, h - 1, NY).round().astype(int); bay = np.clip((cv2.GaussianBlur(xa, (0, 0), 12)[np.ix_(gy, gx)] - 12) / 130, 0, 1) ** 1.1
    return a, dict(goc=goc, k=k, tam=[tam * k, (dau + chan) / 2 * k], cao=(chan - dau) * k, dau=[mt[0] * k, mt[1] * k], sang=[[p[0] * k, p[1] * k] for p in sang], bay=(bay * 255).round().astype(int))

def main(d, xem, lop=()):
    from PIL import Image
    ten = [f"{v}_{g}" for g in (0, 1) for v in VAI]; hang = 2; W, H = OW * COT, OH * hang; A = np.zeros((H, W, 6), np.float32); D = {}
    for i, t in enumerate(ten):
        a, q = mot(f"{d}/{t}.png", t); h, w = a.shape[:2]; x = (i % COT) * OW + (OW - w) // 2; y = (i // COT) * OH + (OH - h) // 2; A[y:y + h, x:x + w] = a; D[t] = (q, [x, y, w, h]); print(t, w, h, "cỡ %.2f" % q["k"])
    if lop:  # đồ mặc thêm (mac.py): xếp nối xuống dưới, cao trước thấp sau
        v = sorted([(c[0].shape[0], i, mn) for i, (_, ch) in enumerate(lop) for mn, c in ch.items()], reverse=True); x = y = 2; cao = 0; o = {}
        for h, i, mn in v:
            w = lop[i][1][mn][0].shape[1]
            if x + w + 2 > W: x = 2; y += cao + 4; cao = 0
            o[i, mn] = (x, y); x += w + 4; cao = max(cao, h)
        H2 = -(-(H + y + cao + 2) // 12) * 12; A = np.vstack([A, np.zeros((H2 - H, W, 6), np.float32)]); T = []
        for i, (t, ch) in enumerate(lop):
            d = []
            for mn in ("quan", "giap", "boi", "bao"):
                if mn not in ch: d.append("[0.0; 8]"); continue
                b, g = ch[mn]; x, y = o[i, mn]; h, w = b.shape[:2]; A[H + y:H + y + h, x:x + w] = b; d.append("[" + ", ".join("%.1f" % z for z in (x, H + y, w, h, *g)) + "]")
            T.append('    ("%s", [%s]),\n' % (t, ", ".join(d)))
        H = H2
        if not xem: open(GOC + "/src/mac_bang.rs", "w").write("// Sinh ra bởi tools/tranh_ai/mac.py, đừng sửa tay.\n/// đồ mặc thêm của từng hình, thứ tự ngọc quan, giáp, ngọc bội, áo bào: ô trong ảnh (x, y, rộng, cao), chỗ đặt tính từ góc ô của hình gốc (x, y, rộng, cao)\npub static LOP: [(&str, [[f32; 8]; 4]); %d] = [\n" % len(T) + "".join(T) + "];\n")
    mau = (A[..., :4] * 255 + .5).clip(0, 255).astype(np.uint8); mn = cv2.resize(A[..., 4:6] * (A[..., 3:4] > .01), (W, H // 3), interpolation=cv2.INTER_AREA); mn = np.dstack([(mn * 255 + .5).clip(0, 255).astype(np.uint8), np.zeros((H // 3, W), np.uint8)])
    if xem:
        def nh(c, g): c = np.array(c, np.float32); return np.where(g < .5, c * 2 * g, c + (1 - c) * (2 * g - 1))
        ra = []
        for c1, c2 in (((.95, .42, .12), (1.0, .70, .35)), ((.16, .30, .62), (.45, .80, 1.0)), ((.93, .93, .96), (1.0, .62, .72)), ((.16, .15, .20), (.80, .25, .30))):
            al = A[..., 3:4]; c = A[..., :3] / np.maximum(al, .004); g = c.mean(-1, keepdims=True); r, l = A[..., 4:5], A[..., 5:6]; o = c * (1 - np.clip(r + l, 0, 1)) + nh(c1, g) * r + nh(c2, g) * l; ra.append((o * al + np.array([.20, .34, .40]) * (1 - al)).clip(0, 1))
        Image.fromarray((np.vstack(ra) * 255).astype(np.uint8)).resize((W // 2, H * len(ra) // 2)).save(xem); return
    Image.fromarray(mau, "RGBA").save(GOC + "/assets/nguoi.webp", "WEBP", quality=90, alpha_quality=95, method=6, exact=True); Image.fromarray(mn, "RGB").save(GOC + "/assets/nguoi_mn.webp", "WEBP", lossless=True, method=6)
    with open(GOC + "/src/nguoi_bang.rs", "w") as f:
        f.write("// Sinh ra bởi tools/tranh_ai/nguoi.py, đừng sửa tay.\n/// cỡ ảnh màu, lưới uốn\npub const RONG: usize = %d;\npub const CAO: usize = %d;\npub const NX: usize = %d;\npub const NY: usize = %d;\n" % (W, H, NX, NY))
        f.write("/// một hình: ô trong ảnh (x, y, rộng, cao), tâm thân người, tâm đầu, chỗ lóe sáng (đều tính từ góc ô, điểm ảnh), chiều cao người, độ bay của từng nút lưới\npub struct Hinh { pub o: [f32; 4], pub tam: [f32; 2], pub dau: [f32; 2], pub sang: [f32; 2], pub cao: f32, pub bay: [u8; NX * NY] }\npub static HINH: [(&str, Hinh); %d] = [\n" % len(ten))
        for t in ten:
            q, o = D[t]; s = (q["sang"] or [q["dau"]])[0]; fm = lambda v: ", ".join("%.1f" % x for x in v)
            f.write('    ("%s", Hinh { o: [%s], tam: [%s], dau: [%s], sang: [%s], cao: %.1f, bay: [%s] }),\n' % (t, fm(o), fm(q["tam"]), fm(q["dau"]), fm(s), q["cao"], ", ".join(str(x) for x in q["bay"].ravel())))
        f.write("];\n")
    print((W, H), os.path.getsize(GOC + "/assets/nguoi.webp") // 1024, "+", os.path.getsize(GOC + "/assets/nguoi_mn.webp") // 1024, "KB")
if __name__ == "__main__": main(sys.argv[2], sys.argv[3] if sys.argv[1] == "xem" and len(sys.argv) > 3 else "/tmp/nguoi.png" if sys.argv[1] == "xem" else None)
