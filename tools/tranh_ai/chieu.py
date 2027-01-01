"""Đóng gói tranh hiệu ứng (vẽ trên nền đen) và biểu tượng trạng thái: assets/chieu.webp, src/chieu_anh.rs.
dùng: python3 -I chieu.py nuong <thư mục tranh>      tên tệp là tên trong game, biểu tượng trạng thái bắt đầu bằng t_
      python3 -I chieu.py xem <thư mục> <ra.jpg>     xem thử trên nền sáng và nền tối
Nền đen thì điểm ảnh tự nó đã là màu nhân alpha, chỉ cần lấy độ sáng làm alpha. DAC là những vật đặc (đá, chuông, lò): lấp phần tối bên trong."""
import glob, os, sys
import cv2, numpy as np
from PIL import Image
DAY = os.path.dirname(os.path.abspath(__file__)); GOC = os.path.join(DAY, "..", ".."); RONG = 4096
# vật đặc: ngưỡng sáng để coi là thân vật (vật tối màu thì ngưỡng thấp)
DAC = {"ph3": .22, "ph4": .20, "tientu": .30, "nui": .20, "an": .34, "gai": .20, "chuongvang": .22, "lohong": .09, "riu": .22, "guong": .16, "bang": .40, "cay": .24, "dang": .16, "quy": .14, "tho": .26, "lan": .24, "chuong": .24, "phu": .20, "trongloi": .20, "thienthach": .22, "mieng": .10, "ho": .22, "xich": .18, "t_bat": .36, "thaicuc": .24, "con": .19, "rong": .14, "mat": .15, "tim": .22, "huyet": .15, "k_ma": .030, "k_dao": .085, "k_gio": .20}
CO = {"nho": 260, "vua": 330, "to": 400, "lon": 900, "nua": 620}
# vật đặc nhưng có lỗ thật (vòng dây leo, vòng trống): lỗ đen tuyền thì để trống
THUNG = {"ph3", "ph4", "ph6", "tientu", "dang", "trongloi", "cay", "lan", "dongho", "xich"}
# vật hộ kiếp có thân bị khoét nhầm, cần lấp
LAP = {"vk4"}
NHO = {"tim", "k_nhan", "phu", "tho", "la", "docvu", "guong", "xich", "tuyet", "trongloi", "giap"}
TO = {"k_ma", "k_de1", "k_de2", "k_de3", "k_dao", "k_hon", "song", "thuylong", "hoalong", "loilong", "phuong", "rong", "con", "mieng", "kiem", "cay", "mat", "hoalien", "lua", "nui"}


def la_vat(t): return t.startswith(("vk", "eq", "dq", "khung", "vien")) or t in ("f_rung", "ti", "ao", "dtr", "xtr", "tto")


def vat(p):
    """vật đã tách nền sẵn (vật hộ kiếp vk, pháp bảo eq, Thiên Ti, thiên y): giữ độ trong của tranh, lấp lỗ mà máy tách nền khoét nhầm bên trong"""
    a = np.asarray(Image.open(p)).astype(np.float32) / 255; al = a[..., 3].copy(); n, lb, st, _ = cv2.connectedComponentsWithStats((al < .5).astype(np.uint8)); vien = set(lb[0]) | set(lb[-1]) | set(lb[:, 0]) | set(lb[:, -1]); g = os.path.join(os.path.dirname(p), "goc", os.path.basename(p)); ho = np.zeros_like(al)
    for i in range(1, n):
        if i not in vien and st[i, 4] > 60 and os.path.basename(p)[:-4] in LAP: ho[lb == i] = 1
    if ho.any(): b = np.asarray(Image.open(g).convert("RGB")).astype(np.float32) / 255; ho = cv2.GaussianBlur(cv2.dilate(ho, np.ones((5, 5), np.uint8)), (0, 0), 1.0); a = a.copy(); a[..., :3] = a[..., :3] * (1 - ho[..., None]) + b * .62 * ho[..., None]; al = np.maximum(al, ho)
    return np.dstack([a[..., :3] * al[..., None], al])


def nen_o(p):
    """tranh nền xám của ô trang bị: dịu chỗ sáng giữa để món đồ nổi lên, mép mờ dần"""
    a = np.asarray(Image.open(p).convert("L")).astype(np.float32) / 255; h, w = a.shape; y, x = np.mgrid[0:h, 0:w]; r = np.hypot((x - w / 2) / (w / 2), (y - h / 2) / (h / 2)); v = np.clip((1.06 - r) / .30, 0, 1); a = a ** 1.25 * (.52 + .48 * np.clip(r / .62, 0, 1)) * v
    return np.dstack([a, a, a, v * .72])


def tach(p, ten):
    if ten[:3] == "nen" and ten[3:].isdigit(): return nen_o(p)
    if la_vat(ten): return vat(p)
    a = np.asarray(Image.open(p).convert("RGB")).astype(np.float32) / 255
    nen = np.percentile(np.concatenate([a[:6].reshape(-1, 3), a[-6:].reshape(-1, 3), a[:, :6].reshape(-1, 3), a[:, -6:].reshape(-1, 3)]), 60, axis=0)
    a = np.clip((a - nen - 0.012) / (1 - nen - 0.012), 0, 1); s = a.max(2)
    if ten.startswith("t_") or ten in DAC:
        # vật đặc: phần sáng khép kín lại rồi lấp lỗ bên trong
        m = (cv2.GaussianBlur(s, (0, 0), 1.2) > DAC.get(ten, .16)).astype(np.uint8); k = 3 if ten in THUNG else max(3, int(min(s.shape) * .018)) | 1; m = cv2.morphologyEx(m, cv2.MORPH_CLOSE, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (k, k)))
        n, lb, st, _ = cv2.connectedComponentsWithStats(1 - m); vien = set(lb[0]) | set(lb[-1]) | set(lb[:, 0]) | set(lb[:, -1])
        for i in range(1, n):
            if i not in vien and st[i, 4] < s.size * .05 and not (ten in THUNG and s[lb == i].mean() < .09): m[lb == i] = 1
        # bỏ đốm lẻ: bụi, tia lửa quanh vật thì để độ sáng lo
        n, lb, st, _ = cv2.connectedComponentsWithStats(m)
        for i in range(1, n):
            if st[i, 4] < s.size * .004: m[lb == i] = 0
        al = np.maximum(cv2.GaussianBlur(cv2.erode(m, np.ones((3, 3), np.uint8)).astype(np.float32), (0, 0), 1.3), np.clip(s * 1.3, 0, 1) ** .85)
    else:
        al = np.clip(s * 1.65, 0, 1) ** .80
    # mép tranh mờ hẳn, khỏi lộ đường cắt
    h, w = s.shape; v = np.minimum(np.minimum.outer(np.minimum(np.arange(h), np.arange(h)[::-1]), np.full(w, 1e9)), np.minimum(np.arange(w), np.arange(w)[::-1])[None]) / (min(h, w) * .035); v = np.clip(v, 0, 1); al = al * v; a = a * v[..., None]
    return np.dstack([np.minimum(a, np.maximum(al, s * v)[..., None]), al])


def cat(a, ten):
    m = a[..., 3] > .06; ys, xs = np.nonzero(m); y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1; a = a[y0:y1, x0:x1]
    z = 72 if ten.startswith("t_") else 300 if ten.startswith("khung") else 380 if ten in ("yngu", "ydem", "yguong", "ybut") else 236 if ten.startswith("vien") else 150 if ten[:3] == "nen" and ten[3:].isdigit() else 132 if la_vat(ten) else CO["lon" if ten.startswith("ph") and ten[2:].isdigit() or ten == "daitran" else "nua" if ten == "tientu" else "nho" if ten in NHO else "to" if ten in TO else "vua"]; k = min(1.0, z / max(a.shape[:2])); return cv2.resize(a, (max(1, round(a.shape[1] * k)), max(1, round(a.shape[0] * k))), interpolation=cv2.INTER_AREA)


def doc(d): return {os.path.basename(p)[:-4]: cat(tach(p, os.path.basename(p)[:-4]), os.path.basename(p)[:-4]) for p in sorted(glob.glob(d + "/*.png"))}


def nuong(d):
    M = doc(d); ds = sorted(M, key=lambda t: -M[t].shape[0]); x = y = 2; cao = 0; o = {}
    for t in ds:
        h, w = M[t].shape[:2]
        if x + w + 2 > RONG: x = 2; y += cao + 4; cao = 0
        o[t] = (x, y, w, h); x += w + 4; cao = max(cao, h)
    H = -(-(y + cao + 2) // 4) * 4; A = np.zeros((H, RONG, 4), np.float32)
    for t, (x, y, w, h) in o.items(): A[y:y + h, x:x + w] = M[t]
    p = GOC + "/assets/chieu.webp"; Image.fromarray((A * 255 + .5).clip(0, 255).astype(np.uint8), "RGBA").save(p, "WEBP", quality=84, alpha_quality=90, method=6, exact=True)
    with open(GOC + "/src/chieu_anh.rs", "w") as f:
        f.write("// Sinh ra bởi tools/tranh_ai/chieu.py, đừng sửa tay.\n/// tên, ô trong ảnh (x, y, rộng, cao điểm ảnh)\npub const RONG: f32 = %d.0;\npub const CAO: f32 = %d.0;\npub const T: [(&str, [f32; 4]); %d] = [\n" % (RONG, H, len(o)))
        for t in sorted(o): f.write('    ("%s", [%s]),\n' % (t, ", ".join("%d.0" % v for v in o[t])))
        f.write("];\n")
    print(len(o), "tranh", (RONG, H), os.path.getsize(p) // 1024, "KB")


def xem(d, ra):
    M = doc(d); W = 240; cot = 8; n = len(M); hg = -(-n // cot); C = np.zeros((hg * 2 * W, cot * W, 3), np.float32)
    for i, (t, a) in enumerate(M.items()):
        for j, nen in enumerate(((.62, .78, .80), (.05, .09, .13))):
            y, x = (i // cot * 2 + j) * W, i % cot * W; o = np.tile(np.array(nen, np.float32), (W, W, 1)); k = min((W - 12) / a.shape[0], (W - 12) / a.shape[1], 1.6); b = cv2.resize(a, None, fx=k, fy=k, interpolation=cv2.INTER_AREA if k < 1 else cv2.INTER_LINEAR); h, w = b.shape[:2]; yy, xx = (W - h) // 2, (W - w) // 2
            o[yy:yy + h, xx:xx + w] = o[yy:yy + h, xx:xx + w] * (1 - b[..., 3:]) + b[..., :3]; C[y:y + W, x:x + W] = o
    im = (C * 255).clip(0, 255).astype(np.uint8).copy()
    for i, t in enumerate(M): cv2.putText(im, t, (i % cot * W + 6, i // cot * 2 * W + 16), cv2.FONT_HERSHEY_SIMPLEX, .45, (255, 60, 40), 1, cv2.LINE_AA)
    Image.fromarray(im).save(ra, quality=88); print(n, im.shape)


if __name__ == "__main__": nuong(sys.argv[2]) if sys.argv[1] == "nuong" else xem(sys.argv[2], sys.argv[3])
