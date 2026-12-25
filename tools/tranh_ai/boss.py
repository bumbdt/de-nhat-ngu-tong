#!/usr/bin/env python3
"""Xếp tranh boss và nhân vật (đã tách nền, quay mặt sang trái) vào assets/boss.webp, ghi src/boss_bang.rs.

dùng: python3 boss.py nuong <thư mục tranh>
Tranh nào không có trong thư mục (25 di vật) thì lấy ở tools/tranh_ai/goc_boss.webp, vốn cắt từ bộ vẽ bằng mã trước bản 1.20.
Cỡ trong game của từng con giữ theo CO: rộng, cao tối đa tính bằng đơn vị.
Riêng phuon.png (lá cờ lụa trắng) được tách làm hai: phuon_vai là phần vải để nhuộm màu vị diện, phuon_can là cán và chỉ vàng giữ nguyên màu.
daurong, duoirong, lan (loi_map.py rong) là ba mảnh của rồng vàng 25 vảy: chỗ cổ bị khung cắt thì làm mờ dần, landen là vảy chưa có, nhuộm tối từ lan.
"""
import os, sys, json, math
import numpy as np
from PIL import Image

RONG = 4096
DPV = 2.3          # điểm ảnh trên một đơn vị, tranh mới
DAY = os.path.dirname(os.path.abspath(__file__))
GOC = os.path.join(DAY, "..", "..")
# khung lớn nhất trong game (rộng, cao); nhân vật đứng thì chủ yếu theo chiều cao
CO = {
    "cua": (300, 225), "ran": (262, 262), "muc": (286, 254), "huyet": (276, 276), "than": (268, 236), "phuong": (276, 284), "co": (236, 288), "loi": (290, 246),
    "long": (312, 304), "giao": (318, 318), "kinh": (340, 236), "xa": (330, 300), "ho": (322, 240), "hau": (286, 280), "sa": (300, 252), "ve": (252, 300), "do": (280, 296),
    "con": (388, 312), "roi": (214, 292), "sua": (274, 296), "quy": (344, 262), "bang": (324, 312), "mac": (250, 306), "cu": (316, 300), "khu": (350, 350),
    "rua": (170, 226), "ha": (172, 244), "su": (190, 258), "mon": (372, 340), "dien": (384, 340), "phuon_vai": (122, 156), "phuon_can": (122, 156),
    # mười chủ vị diện (loi_chu.py)
    "c1": (236, 290), "c2": (292, 292), "c3": (334, 272), "c4": (286, 322), "c5": (322, 292), "c6": (276, 308), "c7": (262, 318), "c8": (346, 272), "c9": (334, 292), "c10": (304, 314),
    "daurong": (164, 150), "duoirong": (112, 66), "lan": (52, 58), "landen": (52, 58), "thanrong": (150, 40),
}
NET = {"phuon_vai": 3.2, "phuon_can": 3.2, "daurong": 2.8, "duoirong": 2.8, "lan": 5.6, "landen": 5.6, "thanrong": 4.0}                                # tranh nhỏ mà có lúc phóng to
TAM = ("lan", "landen")                                                   # xoay quanh giữa tranh chứ không đứng trên chân
KHUNG = {"phuon_can": "phuon_vai"}                                        # hai tranh chồng lên nhau thì chung một khung
CHAN = {"kinh": 26, "ho": 24, "con": 26, "cu": 14, "sua": 8, "c3": 24, "c5": 20, "c9": 24}      # con nào bơi, bay lơ lửng thì gốc nằm dưới chân tranh bấy nhiêu đơn vị


def doc_goc():
    b = json.load(open(os.path.join(DAY, "goc_boss.json")))
    im = Image.open(os.path.join(DAY, "goc_boss.webp")).convert("RGBA")
    return {k: (im.crop((v[0], v[1], v[0] + v[2], v[1] + v[3])), v[4:]) for k, v in b.items()}


def tach_phuon(im):
    """lá cờ lụa trắng: (vải xám để nhuộm, cán và chỉ vàng)"""
    r, g, b, a = (im[..., i] for i in range(4))
    mx, mn = im[..., :3].max(-1), im[..., :3].min(-1)
    s = (mx - mn) / np.maximum(mx, 1e-3)
    m = lambda x, p, q: (lambda t: t * t * (3 - 2 * t))(np.clip((x - p) / (q - p), 0, 1))
    vang = m(s, .20, .40) * (r > b)                          # chỉ vàng, tua, mũi giáo
    cot = np.where((a > .5) & (np.arange(a.shape[0])[:, None] > a.shape[0] * .75), 1.0, 0.0).sum(0)      # cán nằm ở cột có nhiều điểm nhất dưới lá cờ
    x0 = float((cot * np.arange(a.shape[1])).sum() / max(1.0, cot.sum()))
    can = np.abs(np.arange(a.shape[1]) - x0)[None, :] < a.shape[1] * .024
    vang = np.maximum(vang, can * 1.0)
    l = .3 * r + .59 * g + .11 * b
    sang = np.percentile(l[(a > .9) & (vang < .1)], 92)
    l = np.clip(l / sang, 0, 1)
    return np.dstack([l, l, l, a]), np.dstack([r, g, b, a * vang])


def tach_rong(ds):
    """ba mảnh rồng vàng: cổ mờ dần ở mép phải và mép dưới, đuôi chỉ lấy đoạn từ đỉnh vòng cung tới chóp lửa, vảy chưa có thì tối và ngả tím"""
    if "daurong" in ds:
        a = ds["daurong"]; h, w = a.shape[:2]; y, x = np.mgrid[0:h, 0:w].astype(np.float32); m = lambda d: (lambda t: t * t * (3 - 2 * t))(np.clip(d, 0, 1))
        a[..., 3] *= m((w - 1 - x) / (w * .10)) * np.where(x > w * .5, m((h - 1 - y) / (h * .11)), 1)
    if "duoirong" in ds:
        a = ds["duoirong"]; h, w = a.shape[:2]; y, x = np.mgrid[0:h, 0:w].astype(np.float32)
        a[..., 3] *= np.where(x < w * .46, np.clip((h * .52 - y) / (h * .20), 0, 1), 1) * (y < h * .52)
    if "lan" in ds:
        a = ds["lan"].copy(); l = (.3 * a[..., 0] + .59 * a[..., 1] + .11 * a[..., 2])[..., None]; a[..., :3] = np.clip(l * np.array([.40, .34, .66]) + .02, 0, 1); ds["landen"] = a


def main():
    d = sys.argv[2]
    M = {}
    for k, (im, g) in doc_goc().items():                    # tranh cũ: alpha đã nhân sẵn
        M[k] = (np.asarray(im).astype(np.float32) / 255, g)
    ds = {}
    for f in sorted(os.listdir(d)):
        im = np.asarray(Image.open(os.path.join(d, f)).convert("RGBA")).astype(np.float32) / 255
        if f == "phuon.png":
            ds["phuon_vai"], ds["phuon_can"] = tach_phuon(im)
        else:
            ds[os.path.splitext(f)[0]] = im
    tach_rong(ds)
    for k, im in ds.items():
        ys, xs = np.nonzero(ds[KHUNG.get(k, k)][..., 3] > .04)
        im = im[max(0, ys.min() - 1):ys.max() + 2, max(0, xs.min() - 1):xs.max() + 2].copy()
        im[..., :3] *= im[..., 3:]
        h, w = im.shape[:2]
        rw, rh = CO[k]
        s = min(rw / w, rh / h)                             # đơn vị trên một điểm ảnh
        z = min(1.0, NET.get(k, DPV) * s)
        nw, nh = max(1, round(w * z)), max(1, round(h * z))
        kenh = [np.asarray(Image.fromarray(im[..., i]).resize((nw, nh), Image.LANCZOS)) for i in range(4)]
        a = np.clip(np.dstack(kenh), 0, 1)
        a[..., :3] = np.minimum(a[..., :3], a[..., 3:])
        # gốc ngang: trọng tâm phần chân (một phần ba dưới), để lắc quanh chỗ đứng
        duoi = a[int(nh * .66):, :, 3]
        cx = float((duoi.sum(0) * np.arange(nw)).sum() / max(1e-3, duoi.sum()))
        cx = .5 * cx + .5 * nw / 2
        if k in ("phuon_vai", "phuon_can"):                       # cờ thì gốc ở chân cán
            chan = M["phuon_vai"][0] if k == "phuon_can" else a
            chan = chan[int(nh * .86):, :, 3]
            cx = float((chan.sum(0) * np.arange(nw)).sum() / max(1e-3, chan.sum()))
        uw, uh = w * s, h * s
        if k in TAM:
            M[k] = (a, [round(uw, 1), round(uh, 1), round(uw / 2, 1), round(uh / 2, 1)])
            continue
        M[k] = (a, [round(uw, 1), round(uh, 1), round(cx / nw * uw, 1), round(uh - 5 + CHAN.get(k, 0), 1)])
    ds = sorted(M.items(), key=lambda q: -q[1][0].shape[0])
    y, dat = 2, []
    while ds:
        x, cao, con = 2, ds[0][1][0].shape[0], []
        for k, v in ds:
            h, w = v[0].shape[:2]
            if x + w + 2 <= RONG:
                dat.append((k, v, x, y)); x += w + 3
            else:
                con.append((k, v))
        ds, y = con, y + cao + 3
    CAO = (y + 63) // 64 * 64
    A = np.zeros((CAO, RONG, 4), np.float32)
    o = {}
    for k, (a, g), x, yy in dat:
        h, w = a.shape[:2]
        A[yy:yy + h, x:x + w] = a
        o[k] = [x, yy, w, h] + list(g)
    p = os.path.join(GOC, "assets/boss.webp")
    Image.fromarray((A * 255 + .5).astype(np.uint8), "RGBA").save(p, "WEBP", quality=88, alpha_quality=95, method=6, exact=True)
    with open(os.path.join(GOC, "src/boss_bang.rs"), "w") as f:
        f.write("// Sinh ra bởi tools/tranh_ai/boss.py, đừng sửa tay.\n/// bề rộng, bề cao ảnh boss.webp\n"
                f"pub const RONG: f32 = {RONG}.0;\npub const CAO: f32 = {CAO}.0;\n"
                "/// tên, ô trong ảnh (x, y, rộng, cao điểm ảnh), cỡ (rộng, cao đơn vị), gốc tính từ góc trên trái\n"
                f"pub const T: [(&str, [f32; 8]); {len(o)}] = [\n")
        for k in sorted(o):
            f.write('    ("%s", [%s]),\n' % (k, ", ".join("%.1f" % v for v in o[k])))
        f.write("];\n")
    print(len(o), "tranh", RONG, "x", CAO, os.path.getsize(p) // 1024, "KB")


if __name__ == "__main__":
    main()
