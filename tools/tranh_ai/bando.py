"""Ghép bốn bản đồ giới: tranh biển + từng đảo đã tách nền, nối bằng dòng nước vàng. Vị trí đảo đọc thẳng từ bảng CHO trong src/gioi.rs.
dùng: python3 -I bando.py <thư mục tranh: bien0..3.png, dao01..25_t.png> <thư mục ra: g1..g4.png, cỡ 576x1024>
Lời tả tranh: loi_bando.py. Bản _to.png đã đủ cỡ: lưu thẳng thành assets/phong/g*.webp (chất lượng 84), khỏi qua phongto.py."""
import os, re, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageChops
D, R = sys.argv[1], sys.argv[2]; os.makedirs(R, exist_ok=True); GOC = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "src", "gioi.rs")
s = open(GOC, encoding="utf8").read(); CHO = [(float(a), float(b)) for a, b in re.findall(r"\((0\.\d+), (0\.\d+)\)", s[s.index("pub const CHO"):s.index("];", s.index("pub const CHO"))])]; assert len(CHO) == 25
def sach(t):  # bỏ các mảnh bọt sóng rời quanh đảo
    from scipy import ndimage as nd
    m = np.asarray(t).copy(); l, n = nd.label(m[..., 3] > 40)
    if n > 1: d = np.bincount(l.ravel())[1:]; m[..., 3] = np.where(np.isin(l, 1 + np.flatnonzero(d > .02 * d.max())) | (l == 0) & nd.binary_dilation(np.isin(l, 1 + np.flatnonzero(d > .02 * d.max())), iterations=4), m[..., 3], 0)
    return Image.fromarray(m)
GI = [(0, 9, .385), (10, 17, .41), (18, 22, .50), (23, 24, .64)]; W, H = 1152, 2048
MAU = [(255, 214, 90), (255, 196, 90), (255, 200, 80), (190, 130, 255)]
for g, (a, z, co) in enumerate(GI):
    n = Image.open(f"{D}/bien{g}.png").convert("RGB"); k = max(W / n.width, H / n.height); n = n.resize((round(n.width * k), round(n.height * k)), Image.LANCZOS); x = (n.width - W) // 2; n = n.crop((x, 0, x + W, H))
    if g == 0: n = ImageChops.multiply(n, Image.new("RGB", n.size, (140, 205, 218)))  # biển vẽ ra hơi chói
    P = [(CHO[i][0] * W, CHO[i][1] * H) for i in range(a, z + 1)]
    # dòng nước vàng nằm dưới đảo; đường cong giống công thức trong gioi.rs
    l = Image.new("L", (W, H)); d = ImageDraw.Draw(l)
    for u, v in zip(P, P[1:]):
        m = ((u[0] + v[0]) / 2, (u[1] + v[1]) / 2); c = (v[0] + (m[0] - v[0]) * .45, u[1] + (m[1] - u[1]) * .45); q = [tuple((1 - t) ** 2 * u[j] + 2 * t * (1 - t) * c[j] + t * t * v[j] for j in (0, 1)) for t in np.linspace(0, 1, 60)]; d.line(q, fill=255, width=13, joint="curve")
    to = l.filter(ImageFilter.GaussianBlur(20)).point(lambda v: min(255, int(v * 1.5))); n.paste(MAU[g], (0, 0), to.point(lambda v: int(v * .95))); n.paste((255, 240, 170), (0, 0), l.filter(ImageFilter.GaussianBlur(3)))
    for i in sorted(range(a, z + 1), key=lambda i: CHO[i][1]):
        t = Image.open(f"{D}/dao{i + 1:02d}_t.png").convert("RGBA"); t = sach(t); t = t.crop(t.getchannel("A").point(lambda v: 255 if v > 40 else 0).getbbox()); w = co * W * (1.12 if i == z else 1.0); k = min(w / t.width, w * .86 / t.height); t = t.resize((round(t.width * k), round(t.height * k)), Image.LANCZOS)
        al = t.getchannel("A"); x, y = round(CHO[i][0] * W - t.width / 2), round(CHO[i][1] * H - t.height * .52); x = max(-20, min(W - t.width + 20, x))
        # bọt sáng quanh bờ và bóng nước dưới đảo
        r = 34; o = Image.new("L", (t.width + 2 * r, t.height + 2 * r)); o.paste(al, (r, r)); bo = o.filter(ImageFilter.MaxFilter(9)).filter(ImageFilter.GaussianBlur(7)); bg = o.filter(ImageFilter.GaussianBlur(17)); n.paste((8, 30, 52), (x - r + 6, y - r + 16), bg.point(lambda v: int(v * .55))); n.paste((236, 252, 255), (x - r, y - r), bo.point(lambda v: int(v * .45)))
        n.paste(t.convert("RGB"), (x, y), al)
    n.resize((576, 1024), Image.LANCZOS).save(f"{R}/g{g + 1}.png"); n.save(f"{R}/g{g + 1}_to.png"); print(g + 1, n.size)
