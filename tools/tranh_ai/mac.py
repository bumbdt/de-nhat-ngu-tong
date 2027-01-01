"""Tách đồ mặc thêm khỏi tranh đã sửa (loi_mac.py) thành lớp: ngọc quan, giáp, ngọc bội, áo bào; xếp nối dưới các hình gốc trong assets/nguoi.webp, ghi src/mac_bang.rs.
dùng: python3 -I mac.py xem|nuong <thư mục hình gốc đã tách nền> <thư mục tranh sửa>     tranh sửa: mac_b_<hình>_1.png và _t.png (giáp, quan, bội), mac_c_<hình>_1 (áo bào)
Tranh sửa giữ nguyên dáng nên chỉ cần lấy chỗ khác với hình gốc, trong vùng của từng món (mac.json, phần của tranh)."""
import json, os, sys
import cv2, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import nguoi as N
VUNG = json.load(open(os.path.join(N.DAY, "mac.json"))); CO_BAO = .80
m_ = lambda x, p, q: np.clip((x - p) / (q - p), 0, 1)

def khac(a, g, e):
    """a tranh sửa, g tranh gốc (cùng nền xám), e độ che của tranh sửa -> chỗ thay đổi 0..1"""
    d = np.abs(cv2.GaussianBlur(a, (0, 0), 1.5) - cv2.GaussianBlur(g, (0, 0), 1.5)).max(-1); k = (d > .085).astype(np.uint8); k = cv2.morphologyEx(k, cv2.MORPH_CLOSE, np.ones((9, 9), np.uint8)); k = cv2.morphologyEx(k, cv2.MORPH_OPEN, np.ones((5, 5), np.uint8)); return k

def lon(k, it):
    n, lb, st, _ = cv2.connectedComponentsWithStats(k); o = np.zeros_like(k)
    for i in range(1, n):
        if st[i, 4] >= it: o[lb == i] = 1
    inv, lb, st, _ = cv2.connectedComponentsWithStats(1 - o); vien = set(lb[0]) | set(lb[-1]) | set(lb[:, 0]) | set(lb[:, -1])
    for i in range(1, inv):
        if i not in vien and st[i, 4] < 900: o[lb == i] = 1
    return o

def vung(H, W, ps):
    k = np.zeros((H, W), np.uint8)
    for p in ps: cv2.fillPoly(k, [np.array([[int(x * W), int(y * H)] for x, y in p], np.int32)], 1)
    return k

def lop(ten, goc, sua):
    g = cv2.imread(f"{sua}/../mac/{ten}.png").astype(np.float32) / 255; H, W = g.shape[:2]; q = VUNG[ten]; ra = {}
    for kieu, mon in (("b", ("quan", "giap", "boi")), ("c", ("bao",))):
        p = f"{sua}/mac_{kieu}_{ten}_1.png"
        if not os.path.exists(p): continue
        a = cv2.imread(p).astype(np.float32) / 255; e = cv2.imread(p[:-4] + "_t.png", cv2.IMREAD_UNCHANGED)[..., 3].astype(np.float32) / 255; k = khac(a, g, e)
        t = cv2.imread(p[:-4] + "_t.png", cv2.IMREAD_UNCHANGED).astype(np.float32) / 255
        for mn in mon:
            v = vung(H, W, q[mn]) if mn in q else np.ones((H, W), np.uint8)
            for p_ in q.get("chua_" + mn, []): v &= 1 - vung(H, W, [p_])
            do, lam = N.mat_na((t * 255).clip(0, 255).astype(np.uint8)); k_ = k.copy()
            if mn == "bao":  # lấy trọn phần vải, kể cả chỗ máy giữ nguyên (không thì lộ màu áo cũ thành mảng vá); bỏ gươm, khiên và lụa bạc chỉ đổi sắc chút ít
                bac = lambda x: ((x.max(-1) - x.min(-1)) / np.maximum(x.max(-1), 1e-3) < .20) & (x.max(-1) > .34); k_ = (k_ | (do > .35)) & (1 - cv2.morphologyEx((bac(a) & bac(g)).astype(np.uint8), cv2.MORPH_OPEN, np.ones((3, 3), np.uint8))); k_ = cv2.morphologyEx(k_, cv2.MORPH_CLOSE, np.ones((7, 7), np.uint8))
            else: k_ &= 1 - cv2.dilate((lam > .35).astype(np.uint8), np.ones((3, 3), np.uint8))  # lụa xanh và vây tai không phải đồ mặc thêm
            z = lon((k_ & v & (e > .25)).astype(np.uint8), {"boi": 300, "bao": 700}.get(mn, 420)); al = cv2.GaussianBlur(cv2.dilate(z, np.ones((3, 3), np.uint8)).astype(np.float32), (0, 0), 1.1) * m_(e, .04, .5)
            o = t.copy(); o[..., 3] = al
            if mn == "boi":  # chừa vải đỏ của áo lẫn vào giữa các chuỗi ngọc
                do = N.mat_na((o * 255).clip(0, 255).astype(np.uint8))[0]; o[..., 3] = al * (1 - np.clip(cv2.GaussianBlur(do, (0, 0), 1.0) * 1.6, 0, 1))
            ra[mn] = o
    return ra

def nhuom(mn, a):
    """mặt nạ: đỏ là vải nhuộm màu sẫm của phẩm, lam là kim loại hay ngọc nhuộm màu sáng"""
    b, g, r, al = [a[..., i] for i in range(4)]; mx = a[..., :3].max(-1); mn_ = a[..., :3].min(-1); s = (mx - mn_) / np.maximum(mx, 1e-3); u = (np.dstack([a[..., :3], al]) * 255).clip(0, 255).astype(np.uint8); do, lam = N.mat_na(u)
    if mn == "bao": return do, lam * 0
    bac = (1 - m_(s, .16, .30)) * m_(mx, .10, .22)
    if mn == "boi": ngoc = m_(g - np.maximum(r, b), .03, .12); return do * 0, np.clip(ngoc, 0, 1)
    return do, np.clip(bac * (.80 if mn == "giap" else .55), 0, 1) * (1 - do)

def goi(goc, sua):
    ten = [f"{v}_{g}" for g in (0, 1) for v in N.VAI]; R = []
    for t in ten:
        if t not in VUNG: continue
        L = lop(t, goc, sua); ch = {}; a, q = N.mot(f"{goc}/{t}.png", t); k = q["k"]; x0, y0, lat, w = q["goc"]
        for mn, o in L.items():
            do, lam = nhuom(mn, o); al = o[..., 3]; rgb = o[..., 2::-1].copy(); v = rgb.max(-1)
            for m, day in ((do, .50), (lam, .60)):
                wg = m * al; tb = (v * wg).sum() / max(wg.sum(), 1); x = np.clip(v / max(tb, .05) * day, 0, 1.3); x = np.where(x > .8, .8 + (x - .8) * .5, x); rgb = rgb * (1 - m[..., None]) + x[..., None] * m[..., None]
            b = np.dstack([rgb * al[..., None], al, do, lam]); ys, xs = np.nonzero(al > .04)
            if len(ys) < 50: continue
            X0, X1, Y0, Y1 = xs.min(), xs.max() + 1, ys.min(), ys.max() + 1; b = b[Y0:Y1, X0:X1]; gx, gy = X0 - x0, Y0 - y0
            if lat: b = b[:, ::-1].copy(); gx = w - gx - (X1 - X0)
            kk = k * (CO_BAO if mn == "bao" else 1); h_, w_ = max(1, round(b.shape[0] * kk)), max(1, round(b.shape[1] * kk)); b = np.dstack([cv2.resize(b[..., i:i + 3], (w_, h_), interpolation=cv2.INTER_AREA) for i in (0, 3)]).clip(0, 1); ch[mn] = (b, [gx * k, gy * k, (X1 - X0) * k, (Y1 - Y0) * k])
        R.append((t, ch)); print(t, {m: c[0].shape[:2] for m, c in ch.items()})
    return R

if __name__ == "__main__":
    R = goi(sys.argv[2], sys.argv[3]); N.main(sys.argv[2], sys.argv[4] if sys.argv[1] == "xem" else None, R)
