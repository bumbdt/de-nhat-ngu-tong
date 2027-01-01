"""Trộn bộ tiếng của game: mỗi tiếng là vài lớp (tiếng thu thật CC0 của FSD50K qua sfx-skill, tiếng CC0 của plinkfx, tiếng chuông và trống tự tạo) rồi cân độ to.
Dùng: python3 lam.py <thư mục thư viện sfx-skill> <thư mục wav plinkfx> <thư mục ra>. Ra: wav nghe thử, assets/am.bin (ogg gói chung), nguon.txt (nguồn từng bản thu)."""
import sys, os, glob, json, struct, subprocess, numpy as np
from scipy import signal as sg
SR = 44100; LIB, PLK, RA = sys.argv[1:4]; GOC = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."); RN = np.random.default_rng(7); DUNG = set()
D4 = 293.66; NOT = lambda i: D4 * 2 ** (([0, 2, 4, 7, 9][i % 5] + 12 * (i // 5)) / 12)  # ngũ cung Rê, cùng giọng với nhạc nền
_k = {}
def doc(p):
    if p not in _k: _k[p] = np.frombuffer(subprocess.run(["ffmpeg", "-v", "error", "-i", p, "-ac", "1", "-ar", str(SR), "-f", "f32le", "-"], capture_output=True).stdout, np.float32).astype(np.float64)
    return _k[p]
def loc(x, hp=0, lp=0):
    if hp: x = sg.sosfilt(sg.butter(2, hp, "hp", fs=SR, output="sos"), x)
    if lp: x = sg.sosfilt(sg.butter(2, min(lp, 20000), "lp", fs=SR, output="sos"), x)
    return x
def cat(x, tu, den, semi, hp, lp, g, tat, keo):
    x = x[int(tu * SR):int(den * SR) if den else None].copy()
    if semi: k = 2 ** (-semi / 12); x = sg.resample(x, max(8, int(len(x) * k)))
    m = np.abs(x).max() + 1e-9
    if not keo: d = np.argmax(np.abs(x) > m * .03); x = x[max(0, d - 90):]  # bỏ khoảng lặng đầu để tiếng khớp với đòn
    x = loc(x, hp, lp); x = x / (np.abs(x).max() + 1e-9) * g; n = len(x); v = min(64, n); x[:v] *= np.linspace(0, 1, v); t = min(int((tat or .03) * SR), n); x[-t:] *= np.cos(np.linspace(0, np.pi / 2, t)) ** 2
    return x
def R(id, g=1., tu=0, den=None, semi=0, hp=0, lp=0, at=0, tat=0, keo=False):
    DUNG.add("fsd50k-" + id); s, n = id.split("/"); return at, cat(doc(glob.glob(f"{LIB}/fsd50k-{s}/{n}.*")[0]), tu, den, semi, hp, lp, g, tat, keo)
def P(t, g=1., semi=0, at=0, hp=0, lp=0, tu=0, den=None, tat=0): return at, cat(doc(glob.glob(f"{PLK}/*/{t}.wav")[0]), tu, den, semi, hp, lp, g, tat, False)
def _e(n, a, d): t = np.arange(n) / SR; return np.minimum(1, t / a) * np.exp(-t / d)
def chuong(f, d=1.2, g=.5, at=0, am=1.):
    """chuông đồng: các bội lệch, tiếng cao tắt trước"""
    n = int(d * 3.2 * SR); t = np.arange(n) / SR; x = sum(a * np.sin(2 * np.pi * f * r * t + q) * np.exp(-t / (d / (1 + .55 * i))) for i, (r, a, q) in enumerate([(1, 1, 0), (1.003, .5, 1), (2.01, .45 * am, 0), (2.76, .30 * am, 2), (4.07, .16 * am, 1), (5.43, .09 * am, 0)])); return at, x / 1.9 * g * np.minimum(1, t / .002) * np.minimum(1, (n - np.arange(n)) / 2000)
def gay(f, d=1.1, g=.5, at=0):
    """dây gảy (đàn tranh)"""
    n = int(d * 2.4 * SR); p = int(SR / f); b = RN.uniform(-1, 1, p); b = np.convolve(np.r_[b, b], [.25, .5, .25], "same")[:p]; x = np.zeros(n + p); x[:p] = b - b.mean(); a = np.zeros(p + 2); k = 0.5 ** (p / SR / d * 2.4)
    y = sg.lfilter([1.0], np.r_[1.0, np.zeros(p - 1), -.5 * k, -.5 * k], np.r_[x[:p], np.zeros(n - p)]); y /= np.abs(y).max() + 1e-9; return at, y * g * np.minimum(1, (n - np.arange(n)) / 3000)
def tram(f0=120, f1=42, d=.35, g=.9, at=0): n = int(d * 4 * SR); t = np.arange(n) / SR; f = f1 + (f0 - f1) * np.exp(-t * 24); return at, np.sin(2 * np.pi * np.cumsum(f) / SR) * _e(n, .002, d) * g
def gio(d, f0, f1, g=.5, at=0, dinh=.7, q=1.2):
    """luồng gió quét tần số, lớn dần tới phần dinh rồi tắt"""
    n = int(d * SR); x = RN.standard_normal(n); o = np.zeros(n); B = 512; z = None
    for i in range(0, n, B): f = f0 * (f1 / f0) ** (i / n); s = sg.butter(1, [f / (1 + .5 / q), min(f * (1 + .5 / q), 20000)], "bp", fs=SR, output="sos"); z = np.zeros((1, 2)) if z is None else z; o[i:i + B], z = sg.sosfilt(s, x[i:i + B], zi=z)
    u = np.arange(n) / n; e = np.where(u < dinh, (u / dinh) ** 2, np.cos((u - dinh) / (1 - dinh) * np.pi / 2) ** 2); return at, o / (np.abs(o).max() + 1e-9) * e * g
def am(f0, f1, d, g=.4, at=0, rung=0.): n = int(d * SR); t = np.arange(n) / SR; f = np.geomspace(f0, f1, n) * (1 + .012 * rung * np.sin(t * 34)); p = 2 * np.pi * np.cumsum(f) / SR; return at, (np.sin(p) + .3 * np.sin(2 * p)) * np.sin(np.pi * np.arange(n) / n) ** .8 * g
def vang(x, d, u):
    """tiếng vang hang động: đáp ứng nhiễu tắt dần, tối dần"""
    n = int(d * SR); t = np.arange(n) / SR; ir = loc(RN.standard_normal(n) * np.exp(-t * 6.9 / d), 180, 5200) * np.minimum(1, t / .012); ir /= np.sqrt((ir ** 2).sum()); return np.r_[x, np.zeros(n)] + np.r_[sg.fftconvolve(x, ir), [0.0]] * u
def to(x):
    """độ to: đoạn 100 ms to nhất sau khi lọc theo tai người"""
    y = sg.sosfilt(sg.butter(2, 230, "hp", fs=SR, output="sos"), x); y = y + .6 * loc(y, 1800); w = int(.1 * SR); y = np.r_[y, np.zeros(w)]; return 10 * np.log10(np.convolve(y ** 2, np.ones(w) / w, "valid").max() + 1e-12)
def tron(l, db, vg=None, dai=None):
    n = max(int(a * SR) + len(x) for a, x in l); o = np.zeros(n)
    for a, x in l: i = int(a * SR); o[i:i + len(x)] += x
    if vg: o = vang(o, *vg)
    if dai and len(o) > dai * SR: o = o[:int(dai * SR)]; t = int(min(.5, dai * .4) * SR); o[-t:] *= np.cos(np.linspace(0, np.pi / 2, t)) ** 2
    # loa điện thoại không kêu được tiếng trầm: bớt tiếng trầm thật, thay bằng họa âm của nó để tai vẫn nghe ra cú dập
    o /= np.abs(o).max() + 1e-9; lo = sg.sosfiltfilt(sg.butter(2, 190, "lp", fs=SR, output="sos"), o); ha = np.tanh(5 * lo) - .5 * np.tanh(2.2 * np.abs(lo)); o = (o - lo) * 1.25 + loc(lo, 45) * .5 + loc(ha, 210, 1500) * .42
    o = loc(o, 32); o *= 10 ** ((db - to(o)) / 20); k = np.abs(o).max()
    if k > .9: a = np.abs(o); o = np.sign(o) * np.where(a < .6, a, .6 + .34 * np.tanh((a - .6) / .34))
    c = np.nonzero(np.abs(o) > .0012)[0]; o = o[:c[-1] + 200] if len(c) else o; t = min(600, len(o)); o[-t:] *= np.linspace(1, 0, t); return o
PHONG = (1.1, .22); DIEN = (2.0, .38)  # phòng nhỏ, đại điện
B = {
 # giao diện: gõ gỗ nhẹ, giọt nước, khẽ để bấm nhiều không mệt
 "tap": [([P("click-soft", .5, -2), R("eval/249324", .35, .4, .62, 5, 400)], -31), ([P("click-soft", .5, 0), R("dev/420220", .35, 1.05, 1.25, 4, 400)], -31), ([P("click-soft", .5, -4), R("eval/387904", .35, 0, .22, 6, 400)], -31)],
 "tick": [([P("plink", .7), P("tick", .5)], -29)],
 "coin": [([R("dev/349278", .9, semi=-1), P("coin-soft", .25, 2, .03)], -24), ([R("dev/349274", .9), P("coin-soft", .25, 4, .03)], -24), ([R("dev/349283", .9, semi=1), P("coin-soft", .25, -1, .03)], -24), ([R("dev/349279", .9, semi=-2), R("dev/349277", .6, at=.07), P("coin-soft", .2, 0, .05)], -24)],
 "eat": [([R("eval/249324", .9, 1.3, 1.75, -4), P("pop", .5, -3)], -25), ([R("eval/387904", .9, 1.6, 2.2, -5), P("pop", .5, 0)], -25)],
 "drop": [([R("eval/249324", 1, .4, .95, -1), R("dev/164596", .25, .5, 1.4, 3, 700, 0, .02)], -26, PHONG), ([R("eval/387904", 1, 0, .6, 1), R("dev/164595", .25, 1., 1.9, 4, 700, 0, .02)], -26, PHONG), ([R("dev/420223", .8, 0, .9, 3, 300)], -27, PHONG)],
 "bad": [([P("deny", .5, -5, 0, 0, 1800), R("eval/202231", .8, 0, .35, -3)], -26)],
 "deo": [([R("dev/387957", .7, .4, 1.1, 0, 500), R("dev/164561", .5, semi=3, at=.10), P("equip", .35)], -24, PHONG), ([R("dev/389690", .6, .3, .9), R("dev/164561", .5, semi=5, at=.08), P("equip", .35, 2)], -24, PHONG)],
 "ren": [([R("dev/386116", 1, 0, 1.6, tat=.5), R("dev/422742", .3, .1, 1., hp=900, at=.03), tram(150, 60, .10, .5)], -20, (1.3, .2)), ([R("dev/386111", 1, 0, 1.6, tat=.5), R("dev/422742", .3, 1., 1.9, hp=900, at=.03), tram(150, 60, .10, .5)], -20, (1.3, .2))],
 # mừng: đàn tranh, chuông, bát xoay theo ngũ cung Rê
 "lv": [([gay(NOT(i), .9, .6, j * .085) for j, i in enumerate((2, 3, 5, 7, 10))] + [chuong(NOT(10), 1.0, .30, .36), tram(110, 55, .18, .4, .34)], -20, DIEN)],
 "rare": [([chuong(NOT(5), 1.2, .5), chuong(NOT(8), 1.2, .45, .10), chuong(NOT(10), 1.3, .45, .20), chuong(NOT(12), 1.5, .4, .32), R("eval/169855", .35, 0, 2.6, -3, 900, at=.1, tat=.8), gay(NOT(0), 1.4, .5)], -20, DIEN)],
 "magic": [([gay(NOT(i), .55, .5, j * .05) for j, i in enumerate((5, 7, 8, 10, 12))] + [P("sparkle", .3, 0, .08), gio(.5, 800, 5000, .15)], -23, DIEN), ([gay(NOT(i), .55, .5, j * .05) for j, i in enumerate((6, 8, 9, 11, 13))] + [P("sparkle", .3, 2, .08), gio(.5, 800, 5000, .15)], -23, DIEN)],
 "bloom": [([R("dev/411481", .9, 0, 3.4, 0, tat=1.4), chuong(NOT(5), 1.6, .35, .06), chuong(NOT(8), 1.6, .30, .16), chuong(NOT(12), 1.4, .2, .30), R("eval/246055", .22, 7.5, 9.8, 0, 1200, at=.2, tat=.9), gio(1.2, 300, 3500, .22, 0, .35)], -19, DIEN, 4.2)],
 "win": [([R("eval/112507", .8, 0, 4.2, 2, tat=2), tram(130, 52, .3, .9), tram(130, 52, .3, .8, .22), tram(140, 52, .4, 1., .44)] + [gay(NOT(i), 1.1, .5, .44 + j * .11) for j, i in enumerate((5, 7, 8, 10, 12))] + [chuong(NOT(10), 1.5, .35, .95)], -17, DIEN, 4.5)],
 "lose": [([R("eval/389783", .8, .8, 5., -4, tat=2.2), tram(90, 38, .5, .9), gay(NOT(3) / 2, 1.6, .5, .1), gay(NOT(1) / 2, 1.8, .5, .6), gay(NOT(0) / 2, 2., .5, 1.15)], -20, DIEN, 4.6)],
 # đòn đánh: cú chạm thật, thân, tiếng trầm
 "hit": [([R("dev/348244", .9, 0, .3, 0), P("punch", .55, 0), R("eval/72189", .30, 0, .35, 0, 500), tram(170, 75, .05, .25)], -22), ([R("dev/71274", .9, .05, .5, 1, 200), P("punch", .45, 3), tram(170, 75, .05, .25)], -22), ([R("eval/202231", .8, .08, .3, -1, 200), R("eval/72189", .5, 0, .4, -2), P("hit-heavy", .35, -2), tram(170, 75, .05, .2)], -22), ([R("dev/348244", .9, 0, .3, 4), R("dev/60013", .5), P("punch", .45, -3), tram(185, 80, .05, .2)], -22)],
 "crit": [([R("dev/348244", 1, 0, .3, -5), R("dev/326802", .55, 0, .9, -2, 600), R("dev/94185", .5, 0, 1., 2), tram(190, 42, .22, 1.)], -16, (1.2, .18), 1.6), ([R("dev/71274", 1, .05, .5, -5), R("dev/326802", .55, .3, 1.2, 1, 600), R("dev/94185", .5, 0, 1., 0), tram(190, 40, .24, 1.)], -16, (1.2, .18), 1.6)],
 "kim": [([R("dev/395264", .7, semi=-2), R("dev/326802", .9, 0, 1.1, -3, 350, at=.05), chuong(1570, .5, .18, .06), tram(160, 60, .10, .5, .05)], -18, (1.3, .2), 1.9), ([R("dev/395265", .7), R("eval/118799", .9, 0, 1.2, -4, at=.05), chuong(1760, .5, .18, .06), tram(160, 60, .10, .5, .05)], -18, (1.3, .2), 1.9), ([R("dev/60004", .7), R("dev/386114", .7, 0, .7, 4, 500, at=.07), R("dev/326802", .5, .2, 1.1, 2, 800, at=.07), tram(170, 60, .10, .5, .06)], -18, (1.3, .2), 1.9)],
 "thuy": [([R("dev/418417", 1, 0, 1.5, -4, tat=.6), R("dev/212143", .6, semi=-7), tram(110, 40, .25, .7)], -18, (1.1, .15), 2.0), ([R("dev/212143", 1, 0, 1.6, -3, tat=.5), R("dev/164595", .5, 1., 2.2, -5), tram(110, 40, .25, .7)], -18, (1.1, .15), 2.0), ([R("dev/174798", 1, .1, 1.5, -5, tat=.5), R("eval/390005", .6, 0, 1., -4), tram(120, 42, .22, .7)], -18, (1.1, .15), 2.0)],
 "hoa": [([R("dev/244926", .8, 0, 1.5, -3, tat=.8), R("dev/268554", .8, 0, 1.4, 1, tat=.6), tram(120, 36, .28, .8)], -17, (1.1, .12), 2.0), ([R("dev/33943", .8, 3.1, 4.7, -2, tat=.9), R("dev/94185", .9, 0, 1.3, -1), tram(120, 36, .28, .8)], -17, (1.1, .12), 2.0), ([P("fireball", .5, -5), R("dev/244926", .7, .8, 2.1, 0, tat=.7), R("eval/380444", .8, 0, 1.3, 2, tat=.6), tram(130, 38, .26, .7)], -17, (1.1, .12), 2.0)],
 "tho": [([R("dev/381156", .7, 0, .8, -9), R("dev/204110", .5, 1., 2.0, -7, tat=.5, at=.06), tram(95, 30, .35, 1.1)], -17, (1.2, .15), 1.9), ([P("rock-crumble", .8, -5), R("dev/183451", .5, .5, 1., -10), tram(90, 29, .38, 1.1)], -17, (1.2, .15), 1.9), ([R("dev/204110", .7, 2., 3.1, -10, tat=.5), R("dev/381156", .6, 0, .8, -5), tram(100, 31, .34, 1.1)], -17, (1.2, .15), 1.9)],
 "loi": [([P("thunder-crack", .7, 1), R("dev/74892", .9, 1.6, 2.9, 3, 120, tat=.8), P("lightning", .4, -2), tram(140, 40, .20, .7)], -17, (1.2, .15), 1.8), ([P("thunder-crack", .7, -2), R("eval/399656", .9, 0, 1.3, 4, 120, tat=.8), P("lightning", .4, 1), tram(140, 40, .20, .7)], -17, (1.2, .15), 1.8)],
 "thunder": [([R("dev/74892", 1, 1.5, 5.2, 0, tat=2.2), P("lightning", .35, -3), tram(85, 30, .6, .9)], -14, (2.2, .25), 4.0), ([R("eval/399656", 1, 0, 3.8, -1, tat=2.), P("thunder-crack", .5, -2), tram(80, 29, .6, .9)], -14, (2.2, .25), 4.0), ([R("eval/397952", 1, .3, 4.2, 0, tat=2.2), P("thunder-crack", .6, 0), tram(82, 28, .7, .9)], -14, (2.2, .25), 4.0)],
 "boom": [([R("dev/251759", 1, 0, 2.4, -3, tat=1), R("dev/264031", .8, 0, 3.6, -4, tat=2), R("eval/121800", .30, 0, 3.5, -5, tat=2), tram(110, 26, .8, 1.3)], -12, (2.4, .25), 4.0), ([R("dev/268554", 1, 0, 3.4, -4, tat=1.6), R("dev/394127", .9, 0, 3., -3, tat=1.5), tram(105, 25, .85, 1.3)], -12, (2.4, .25), 4.0)],
 "die": [([R("dev/389804", .5, .25, .9, -2, 600), P("dispel", .5, -4), gio(.9, 2600, 260, .5, 0, .08), am(520, 130, .7, .25, 0, 1)], -22, DIEN, 1.8), ([R("dev/273647", .45, .4, 1.1, -4, 600), P("dispel", .5, -7), gio(.9, 2200, 220, .5, 0, .08), am(440, 110, .7, .25, 0, 1)], -22, DIEN, 1.8)],
 "cast": [([R("eval/398608", .6, 0, .8, -5), gio(.75, 260, 3400, .7), P("spell-cast", .35, -5, .05), am(147, 587, .6, .30), tram(90, 45, .3, .8, .5), chuong(NOT(5), .8, .22, .52)], -20, DIEN, 2.2), ([R("dev/393943", .6, 1., 1.6, -5), gio(.75, 300, 3900, .7), P("summon", .35, -3), am(165, 659, .6, .30), tram(90, 45, .3, .8, .5), chuong(NOT(6), .8, .22, .52)], -20, DIEN, 2.2)],
 "crack": [([R("dev/336619", 1, 0, .6, -4), R("dev/244736", .7, .1, .6, -6), tram(160, 80, .05, .4)], -21, PHONG), ([R("dev/336625", 1, .2, .9, -4), R("eval/403642", .6, 0, .5, -3), tram(160, 80, .05, .4)], -21, PHONG), ([R("dev/336630", 1, .5, 1.2, -5), R("eval/403645", .6, 0, .5, -4), tram(160, 80, .05, .4)], -21, PHONG)],
 "gather": [([gio(1.7, 120, 2600, .7, 0, .92), R("dev/104078", .8, 0, 2.3, 0, keo=True), am(73.4, 220, 1.7, .45, 0, .6), am(110, 440, 1.7, .22, .0, 1.), P("charge-up", .18, -7)], -19, DIEN, 2.8)],
 "gam": [([R("dev/53759", 1, .2, 2.5, -7, tat=.8), R("dev/341178", .6, .2, 1.8, -12, tat=.6), tram(70, 34, .9, .9), R("dev/104078", .4, .2, 1.8, -5)], -14, (2.4, .32), 4.0), ([R("dev/53760", 1, 3.4, 6., -9, tat=.9), R("dev/341178", .6, 5.5, 7.5, -12, tat=.6), tram(66, 32, .9, .9)], -14, (2.4, .32), 4.0)],
 "chieng": [([R("eval/240382", 1, .2, 5., 0, tat=2.5), tram(95, 42, .5, .7)], -18, None, 4.6)],
}
if __name__ == "__main__":
    os.makedirs(RA, exist_ok=True); goi = []; tong = 0
    for k, l in B.items():
        for i, v in enumerate(l):
            x = tron(*v); p = f"{RA}/{k}_{i + 1}.wav"; import wave; w = wave.open(p, "wb"); w.setnchannels(1); w.setsampwidth(2); w.setframerate(SR); w.writeframes((x * 32000).astype("<i2").tobytes()); w.close()
            q = p[:-3] + "ogg"; subprocess.run(["ffmpeg", "-y", "-v", "error", "-i", p, "-c:a", "libvorbis", "-q:a", "3", "-map_metadata", "-1", q], check=True); b = open(q, "rb").read(); goi.append((k, b)); tong += len(x) / SR; print(f"{k}_{i + 1:<3} {len(x) / SR:5.2f}s đỉnh {np.abs(x).max():.2f} to {to(x):6.1f} đầu {np.argmax(np.abs(x) > np.abs(x).max() * .3) / SR * 1000:4.0f}ms {len(b) // 1024} KB")
    with open(GOC + "/assets/am.bin", "wb") as f:
        f.write(struct.pack("<I", len(goi)))
        for k, b in goi: f.write(struct.pack("<B", len(k)) + k.encode() + struct.pack("<I", len(b)) + b)
    print(len(goi), "tiếng", round(tong, 1), "giây", os.path.getsize(GOC + "/assets/am.bin") // 1024, "KB")
    ten = json.load(open(LIB + "/index.json")); ten = ten.get("files", ten); D = {}
    for r in (ten.values() if isinstance(ten, dict) else ten):
        if isinstance(r, dict): D[f"{r.get('library')}/{r.get('file')}"] = r
    with open(os.path.dirname(os.path.abspath(__file__)) + "/nguon.txt", "w") as f:
        f.write("Tiếng thu dùng trong game, giấy phép CC0 1.0. Chọn từ FSD50K (https://doi.org/10.5281/zenodo.4060432) qua github.com/owoevan-dev/sfx-skill. Các lớp còn lại: plinkfx (github.com/maximilianfeix/plinkfx, tiếng CC0) và tự tạo.\n")
        for d in sorted(DUNG): r = D.get(d, {}); f.write(f"{d}  https://freesound.org/s/{d.split('/')[1]}/  {r.get('title', '')}  {r.get('author', '')}\n")
