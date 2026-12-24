#!/usr/bin/env python3
"""Tranh cá (đã tách nền, thân đỏ ngọc, vây xanh lam, bụng trắng) -> assets/ca.webp và src/ca_bang.rs

dùng: python3 ca.py nuong <thư mục tranh>            ghi vào game
      python3 ca.py xem <thư mục tranh> <ra.png> [loài,loài]   xem thử: tranh gốc, mặt nạ, ba màu gen
Tên tệp: <loài>.png hoặc <loài>.webp (RGBA, cá quay mặt sang trái).

Ba kênh màu của ca.webp không phải màu thật: R là chỗ thuộc thân, G là chỗ thuộc vây, B là phần trung tính (bụng, mắt, ánh sáng).
Shader `ca()` nhân từng kênh với màu gen. Alpha nhân sẵn; vây càng về ngọn càng trong, shader dùng chính độ trong đó để chuyển màu gốc vây sang ngọn vây.
"""
import os, sys, math
import numpy as np
import cv2

DEN = {"lden": (66, 12)}                                # chỗ phát sáng (đèn của cá lồng đèn), điểm ảnh trong ô
MAT = {"neon": (69, 150, 20), "long": (102, 178, 13), "nguavan": (59, 149, 19), "ngu": (75, 152, 14), "trang": (69, 149, 14), "rbien": (102, 122, 8), "hsa": (93, 147, 10), "tolongn": (101, 164, 10)}                                # mắt đặt tay khi máy dò sai: x, y, bán kính trong ô
COT, HANG, CW, CH = 8, 8, 512, 304      # lưới ô của ảnh
TRAM = 9                                # số trạm đo lưng, bụng
GOC = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def doc(p):
    im = cv2.imread(p, cv2.IMREAD_UNCHANGED)
    assert im is not None and im.shape[2] == 4, p
    return im[:, :, [2, 1, 0, 3]].astype(np.float32) / 255


def phan(im):
    """tách ba phần: thân, vây, trung tính (0..1, chưa nhân alpha)"""
    r, g, b = im[..., 0], im[..., 1], im[..., 2]
    V, W = im[..., :3].max(2), im[..., :3].min(2)
    C = V - W
    h = np.zeros_like(V)
    c = np.maximum(C, 1e-4)
    h = np.where(V == r, ((g - b) / c) % 6, np.where(V == g, (b - r) / c + 2, (r - g) / c + 4)) * 60
    xanh = smooth(150, 185, h) * (1 - smooth(275, 318, h))        # lam, chàm, tím xanh
    cam = smooth(16, 30, h) * (1 - smooth(75, 110, h)) * smooth(.30, .55, C)  # lửa cam vàng đi theo vây
    vay = np.clip(xanh + cam, 0, 1)
    luc = smooth(75, 110, h) * (1 - smooth(150, 185, h))
    vay = np.clip(vay + luc, 0, 1)
    # vùng nhạt màu thì sắc độ không đáng tin: mượn của hàng xóm có màu
    tin = smooth(.05, .22, C) * im[..., 3]
    k = (0, 0)
    lan = cv2.GaussianBlur(vay * tin, k, 3) / np.maximum(cv2.GaussianBlur(tin, k, 3), 1e-3)
    vay = vay * smooth(.05, .22, C) + lan * (1 - smooth(.05, .22, C))
    return (1 - vay) * C, vay * C, W, vay


def khoi_than(vay, C, al):
    """khối thân (bỏ vây, râu, sừng): mảng lớn nhất sau khi gọt phần mảnh"""
    m = ((al > .6) & (vay < .45)).astype(np.uint8)
    L = math.sqrt(m.sum())
    k = max(3, int(L * .075)) | 1
    e = cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (k, k))
    m = cv2.morphologyEx(cv2.morphologyEx(m, cv2.MORPH_CLOSE, np.ones((3, 3), np.uint8)), cv2.MORPH_OPEN, e)
    n, lb, st, _ = cv2.connectedComponentsWithStats(m)
    if n < 2:
        return m
    return (lb == 1 + int(np.argmax(st[1:, cv2.CC_STAT_AREA]))).astype(np.uint8)


def xoay(im, goc, tam):
    h, w = im.shape[:2]
    M = cv2.getRotationMatrix2D(tam, goc, 1.0)
    p = im.copy()
    p[..., :3] *= p[..., 3:]
    p = cv2.copyMakeBorder(p, 80, 80, 80, 80, cv2.BORDER_CONSTANT)
    M[:, 2] += 80 - (M[:, :2] @ np.array([80., 80.]))
    p = cv2.warpAffine(p, M, (w + 160, h + 160), flags=cv2.INTER_CUBIC)
    p = np.clip(p, 0, 1)
    p[..., :3] /= np.maximum(p[..., 3:], 1e-3)
    return np.clip(p, 0, 1)


def mat_ca(im, th, x0, x1):
    """dò mắt: đốm đen tròn có chấm sáng ở nửa đầu"""
    V = im[..., :3].max(2)
    H, W = V.shape
    toi = ((V < .30) & (im[..., 3] > .9)).astype(np.uint8)
    toi[:, int(x0 + (x1 - x0) * .42):] = 0
    toi[:, :int(x0 + (x1 - x0) * .07)] = 0            # lỗ mũi
    trong = np.zeros_like(toi)                       # chỉ tìm trong khối thân, dưới đường lưng một chút
    for x in range(int(x0), int(x0 + (x1 - x0) * .42) + 1):
        c = np.nonzero(th[:, min(W - 1, x)])[0]
        if len(c):
            trong[c[0] + int((c[-1] - c[0]) * .10):c[-1] + 1, min(W - 1, x)] = 1
    toi *= trong
    n, lb, st, ct = cv2.connectedComponentsWithStats(cv2.morphologyEx(toi, cv2.MORPH_OPEN, np.ones((3, 3), np.uint8)))
    A = max(1, th.sum()); tot = (0, None)
    for i in range(1, n):
        x, y, w, h, a = st[i]
        if a < A * .0008 or a > A * .05 or max(w, h) > 2.1 * min(w, h):
            continue
        tron = a / (math.pi / 4 * w * h)
        r = (w + h) / 4
        cx, cy = x + w / 2, y + h / 2
        rr = r * .75
        o = im[max(0, int(cy - rr)):int(cy + rr) + 1, max(0, int(cx - rr)):int(cx + rr) + 1, :3].min(2)
        sang = float(np.percentile(o, 98)) if o.size else 0
        cot_ = np.nonzero(th[:, min(W - 1, int(cx))])[0]
        cao = 1.0 if len(cot_) and cy < cot_[0] + (cot_[-1] - cot_[0]) * .62 else .25
        diem = tron ** 2 * (0.05 + sang ** 1.5) * a ** .35 * cao
        if diem > tot[0]:
            tot = (diem, (cx, cy, r * 1.12))
    return tot[1]


def lam(p):
    im = doc(p)
    # bỏ mảnh vụn rời xa cá
    m = (im[..., 3] > .25).astype(np.uint8)
    n, lb, st, _ = cv2.connectedComponentsWithStats(m)
    to = st[1:, cv2.CC_STAT_AREA].max()
    for i in range(1, n):
        if st[i, cv2.CC_STAT_AREA] < to * .004:
            im[..., 3][lb == i] = 0
    th_, vy_, tt_, vay = phan(im)
    kh = khoi_than(vay, None, im[..., 3])
    xs = np.nonzero(kh.any(0))[0]
    a, b = xs[0], xs[-1]
    cot = np.arange(int(a + (b - a) * .10), int(a + (b - a) * .92))
    giua = np.array([np.nonzero(kh[:, x])[0].mean() for x in cot])
    doc_ = np.polyfit(cot, giua, 1)[0]
    goc = max(-14, min(14, math.degrees(math.atan(doc_))))
    im = xoay(im, goc * .85, ((a + b) / 2, float(giua.mean())))
    th, vy, tt, vay = phan(im)
    al = im[..., 3]
    kh = khoi_than(vay, None, al)
    xs = np.nonzero(kh.any(0))[0]
    x0, x1 = int(xs[0]), int(xs[-1])           # mũi, gốc đuôi
    # chuẩn hoá độ sáng của thân và của vây
    trong = kh > 0
    kb = np.percentile(th[trong], 93) if trong.any() else 1
    mv = (al > .8) & (vay > .6)
    kv = np.percentile(vy[mv], 90) if mv.sum() > 50 else 1
    R = np.clip(th / kb, 0, 1.15) ** .82 * .95
    G = np.clip(vy / kv, 0, 1.15) ** .85 * .95
    B = np.clip(tt, 0, 1)
    # vây: càng xa thân càng trong
    xa = cv2.distanceTransform((1 - cv2.dilate(kh, np.ones((3, 3), np.uint8))).astype(np.uint8), cv2.DIST_L2, 5)
    n, lb = cv2.connectedComponents(((vay > .5) & (al > .3)).astype(np.uint8))
    q = np.zeros_like(xa)
    for i in range(1, n):
        o = lb == i
        if o.sum() > 30:
            q[o] = xa[o] / max(12., np.percentile(xa[o], 97))
    q = cv2.GaussianBlur(np.clip(q, 0, 1), (0, 0), 2) * vay
    al2 = al * (1 - .42 * smooth(.05, 1.0, q))
    o = np.dstack([R, G, B]) * al2[..., None]
    o = np.dstack([np.clip(o, 0, 1), al2])
    # cắt sát, đưa vào ô
    ys, xs = np.nonzero(al2 > .03)
    X0, X1, Y0, Y1 = xs.min() - 1, xs.max() + 2, ys.min() - 1, ys.max() + 2
    k = min((CW - 8) / (X1 - X0), (CH - 8) / (Y1 - Y0))
    cat = o[max(0, Y0):Y1, max(0, X0):X1]
    w, h = int(round((X1 - X0) * k)), int(round((Y1 - Y0) * k))
    nho = cv2.resize(cat, (w, h), interpolation=cv2.INTER_AREA if k < 1 else cv2.INTER_CUBIC)
    ox, oy = 4, (CH - h) // 2
    cell = np.zeros((CH, CW, 4), np.float32)
    cell[oy:oy + h, ox:ox + w] = np.clip(nho, 0, 1)
    d = lambda x, y: (float((x - X0) * k + ox), float((y - Y0) * k + oy))
    # lưng, bụng: đo từng cột, lấp chỗ bị vây ngực che, làm mượt rồi lấy ở các trạm (trạm 0 là gốc đuôi, trạm cuối là mũi)
    N = 65
    lt, lb_ = np.full(N, np.nan), np.full(N, np.nan)
    for j in range(N):
        z = np.nonzero(kh[:, int(round(x1 + (x0 - x1) * j / (N - 1)))])[0]
        if len(z):
            lt[j], lb_[j] = z[0], z[-1]
    day = lambda v: np.interp(range(N), np.nonzero(~np.isnan(v))[0], v[~np.isnan(v)])
    lt, lb_ = day(lt), day(lb_)
    # trục tạm: thẳng từ giữa gốc đuôi tới giữa mũi
    giua_ = np.linspace((lt[2:6].mean() + lb_[2:6].mean()) / 2, (lt[-6:-2].mean() + lb_[-6:-2].mean()) / 2, N)
    def muot(cao):
        """đường cong trơn nằm sát dưới số đo: chỗ nhô lên là gốc vây nên gần như không tính, chỗ lõm là bị vây che thì tính ít"""
        t_ = np.linspace(-1, 1, N); W = np.ones(N)
        for _ in range(25):
            c = np.polyfit(t_, cao, 4, w=np.sqrt(W)); d_ = cao - np.polyval(c, t_)
            W = np.where(d_ > L_ * .004, .05, np.where(d_ < -L_ * .05, .1, 1.)); W[:4] = 1.2; W[-4:] = .8
        return np.polyval(c, t_)
    L_ = x1 - x0
    lt, lb_ = giua_ - muot(giua_ - lt), giua_ + muot(lb_ - giua_)
    ch = np.linspace(0, N - 1, TRAM).round().astype(int)
    tr, du = lt[ch], lb_[ch]
    truc = float(np.mean((tr + du) / 2))
    e = mat_ca(im, kh, x0, x1)
    if e is None:
        e = (x0 + (x1 - x0) * .16, truc - (truc - tr[TRAM - 2]) * .3, (x1 - x0) * .03)
    ex, ey = d(e[0], e[1])
    n0, _ = d(x0, 0); n1, ty = d(x1, truc)
    bang = dict(bo=(ox - 1, oy - 1, ox + w + 1, oy + h + 1), mui=n0, duoi=n1, truc=ty, tr=[float(ty - d(0, z)[1]) for z in tr], du=[float(d(0, z)[1] - ty) for z in du], mat=(ex, ey, float(e[2] * k)), w=w, h=h, oy=oy)
    r = (max(bang["tr"]) + max(bang["du"])) / (n1 - n0)
    bang["co"] = float(np.clip((.42 / r) ** .4, .74, 1.12))      # loài tròn thì thu lại, loài dài thì nới ra, cho đàn cá cân nhau
    return cell, bang


def manh(p, goc):
    """mảnh rời (vây bướm, sừng): không đo thân, chỉ tách màu; goc là gốc gắn theo phần của khung"""
    im = doc(p)
    th, vy, tt, vay = phan(im)
    al = im[..., 3]
    kb = np.percentile(th[(al > .8) & (vay < .4)], 93) if ((al > .8) & (vay < .4)).sum() > 50 else 1
    kv = np.percentile(vy[(al > .8) & (vay > .6)], 90) if ((al > .8) & (vay > .6)).sum() > 50 else 1
    ys, xs = np.nonzero(al > .05)
    X0, X1, Y0, Y1 = xs.min(), xs.max() + 1, ys.min(), ys.max() + 1
    g = (X0 + (X1 - X0) * goc[0], Y0 + (Y1 - Y0) * goc[1])
    yy, xx = np.mgrid[0:al.shape[0], 0:al.shape[1]]
    q = np.hypot(xx - g[0], yy - g[1]) / math.hypot(X1 - X0, Y1 - Y0)
    al2 = al * (1 - .42 * smooth(.15, 1.0, q) * vay)
    o = np.dstack([np.clip(np.dstack([np.clip(th / kb, 0, 1.15) ** .82 * .95, np.clip(vy / kv, 0, 1.15) ** .85 * .95, tt]), 0, 1) * al2[..., None], al2])
    k = min((CW - 8) / (X1 - X0), (CH - 8) / (Y1 - Y0))
    w, h = int(round((X1 - X0) * k)), int(round((Y1 - Y0) * k))
    cell = np.zeros((CH, CW, 4), np.float32)
    cell[4:4 + h, 4:4 + w] = np.clip(cv2.resize(o[Y0:Y1, X0:X1], (w, h), interpolation=cv2.INTER_AREA if k < 1 else cv2.INTER_CUBIC), 0, 1)
    return cell, dict(bo=(3, 3, 5 + w, 5 + h), mui=0., duoi=496., truc=CH / 2, tr=[0.] * TRAM, du=[0.] * TRAM, mat=((g[0] - X0) * k + 4, (g[1] - Y0) * k + 4, 0.), co=1.)


GAN = {"_canh": (.04, .06), "_sung": (.26, .96)}   # gốc gắn của các mảnh rời


def nhuom(cell, a, b, kq, f0, f1, nen=(24, 84, 92)):
    """bắt chước shader để xem thử ngoài game"""
    R, G, B, A = [cell[..., i:i + 1] for i in range(4)]
    a, b, f0, f1 = [np.array(c, np.float32) / 255 for c in (a, b, f0, f1)]
    v = np.linspace(-1, 1, cell.shape[0])[:, None, None]
    z = smooth(-.3, .5, v)
    than = a * (1 - z) + b * z
    q = np.clip((1 - A) / .42, 0, 1)
    c = R * than * 1.35 + G * (f0 * (1 - q) + f1 * q) * 1.2 + B * (.6 + .4 * than)
    return np.clip(c + (1 - A) * np.array(nen, np.float32) / 255, 0, 1)


def tep(d):
    o = {}
    for f in sorted(os.listdir(d)):
        t, x = os.path.splitext(f)
        if x in (".png", ".webp"):
            o[t] = os.path.join(d, f)
    return o


def main():
    viec, d = sys.argv[1], sys.argv[2]
    T = tep(d)
    if viec == "xem":
        ks = sys.argv[4].split(",") if len(sys.argv) > 4 else list(T)
        hang = []
        M = [((140, 88, 30), (246, 226, 168), (232, 192, 106), (255, 241, 196)), ((36, 30, 70), (120, 100, 190), (70, 45, 140), (240, 220, 150)), ((150, 40, 40), (250, 210, 180), (230, 120, 60), (255, 230, 180))]
        for k in ks:
            cell, g = manh(T[k], GAN[k]) if k in GAN else lam(T[k]); g["mat"] = MAT.get(k, g["mat"])
            mask = cell[..., :3] + (1 - cell[..., 3:]) * .12
            mask = (np.clip(mask, 0, 1) * 255).astype(np.uint8).copy()
            x = lambda u: g["duoi"] + (g["mui"] - g["duoi"]) * u
            for j in range(TRAM):
                u = j / (TRAM - 1)
                cv2.circle(mask, (int(x(u)), int(g["truc"] - g["tr"][j])), 3, (255, 255, 0), -1)
                cv2.circle(mask, (int(x(u)), int(g["truc"] + g["du"][j])), 3, (0, 255, 255), -1)
            cv2.circle(mask, (int(g["mat"][0]), int(g["mat"][1])), max(3, int(g["mat"][2])), (255, 255, 255), 2)
            cv2.putText(mask, k, (6, 20), 0, .6, (255, 255, 255), 1, cv2.LINE_AA)
            hang.append(np.hstack([mask] + [(nhuom(cell, *(m[0], m[1], None, m[2], m[3])) * 255).astype(np.uint8) for m in M]))
        cv2.imwrite(sys.argv[3], np.vstack(hang)[:, :, ::-1])
        print(len(ks), "loài")
        return
    from PIL import Image
    ks = sorted(T)
    assert len(ks) <= COT * HANG
    A = np.zeros((CH * HANG, CW * COT, 4), np.float32)
    out = []
    for i, k in enumerate(ks):
        cell, g = manh(T[k], GAN[k]) if k in GAN else lam(T[k])
        x, y = i % COT * CW, i // COT * CH
        A[y:y + CH, x:x + CW] = cell
        g["mat"] = MAT.get(k, g["mat"]); g["den"] = DEN.get(k, (0, 0))
        out.append((k, i, g))
    p = os.path.join(GOC, "assets/ca.webp")
    Image.fromarray((A * 255 + .5).astype(np.uint8), "RGBA").save(p, "WEBP", quality=90, alpha_quality=92, method=6, exact=True, use_sharp_yuv=True)
    with open(os.path.join(GOC, "src/ca_bang.rs"), "w") as f:
        f.write("// Sinh ra bởi tools/tranh_ai/ca.py, đừng sửa tay.\n"
                "/// một loài trong ảnh ca.webp (cá quay mặt sang trái), đơn vị là điểm ảnh trong ô\n"
                "pub struct Cb { pub i: usize, /// x của mũi, x của gốc đuôi, y của trục thân\n    pub mui: f32, pub duoi: f32, pub truc: f32, /// từ trục lên lưng, từ trục xuống bụng; trạm 0 ở gốc đuôi, trạm cuối ở mũi\n"
                f"    pub tr: [f32; {TRAM}], pub du: [f32; {TRAM}], /// mắt: x, y, bán kính; khung chứa cả con cá; chỗ phát sáng (0, 0 là không có)\n    pub mat: [f32; 3], pub bo: [f32; 4], pub den: [f32; 2], /// hệ số cỡ\n    pub co: f32 }}\n"
                f"pub const COT: usize = {COT};\npub const HANG: usize = {HANG};\npub const CW: f32 = {CW}.0;\npub const CH: f32 = {CH}.0;\npub const T: [(&str, Cb); {len(out)}] = [\n")
        v = lambda l: "[" + ", ".join("%.1f" % z for z in l) + "]"
        for k, i, g in out:
            f.write(f'    ("{k}", Cb {{ i: {i}, mui: {g["mui"]:.1f}, duoi: {g["duoi"]:.1f}, truc: {g["truc"]:.1f}, tr: {v(g["tr"])}, du: {v(g["du"])}, mat: {v(g["mat"])}, bo: {v(g["bo"])}, den: {v(g["den"])}, co: {g["co"]:.3f} }}),\n')
        f.write("];\n")
    print(len(out), "loài", A.shape[1], "x", A.shape[0], os.path.getsize(p) // 1024, "KB")


if __name__ == "__main__":
    main()
