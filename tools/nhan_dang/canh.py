# Tranh cỡ lớn: đồ trang trí trong bể và đạo cụ của các cảnh. Mỗi tranh có cỡ riêng (đơn vị bằng một điểm trong game), nướng ở tỉ lệ TL vào assets/canh.png.
# Gốc toạ độ: giữa đáy tranh (đồ đứng), hoặc chỗ ghi ở N[tên].
import kit, sys, os, random
from bt import *
TL = 2.75          # số điểm ảnh trên một đơn vị
N = {}             # tên -> (hàm, rộng, cao, gốc x, gốc y)
def t(ten, w, h, ox=None, oy=None):
    def d(f): N[ten] = (f, w, h, w/2 if ox is None else ox, h-3 if oy is None else oy); return f
    return d
def poly(P, pts, cols, a=None, b=None, w=2.4, r=0, up=.4, dn=.4):
    q = np.array([p[:2] for p in pts], float); a = a or (q[:,0].mean(), q[:,1].min()); b = b or (q[:,0].mean(), q[:,1].max()); P.grad(topath(q), a, b, cols)
    if r: P.vol(topath(q), r, up, dn)
    if w: P.outline(q, w, OL, .96)
    return q
def cong_(P, pts, cols, a=None, b=None, w=2.4, r=6, up=.4, dn=.4):
    q = pth(pts); a = a or (q[:,0].mean(), q[:,1].min()); b = b or (q[:,0].mean(), q[:,1].max()); P.grad(topath(q), a, b, cols)
    if r: P.vol(topath(q), r, up, dn)
    if w: P.outline(q, w, OL, .96)
    return q
def da(P, pts, c='#8a94a0', seed=1, moss=None, w=2.6, n=26):
    """khối đá: nhiều mặt gãy, sáng từ trên trái"""
    q = pth(pts, n=8); p = topath(q); x0, y0 = q.min(axis=0); x1, y1 = q.max(axis=0); P.grad(p, (x0,y0), (x1*.6+x0*.4,y1), [lt(c,.42), c, dk(c,.55)]); rng = np.random.RandomState(seed); P.clip(p)
    for _ in range(n):
        x, y = rng.uniform(x0,x1), rng.uniform(y0,y1); s = rng.uniform(.10,.26)*max(x1-x0, y1-y0); a = np.sort(rng.uniform(0,2*math.pi,rng.randint(3,6))); f = np.array([(x+math.cos(k)*s, y+math.sin(k)*s*.8) for k in a]); u = rng.rand()
        P.fill(topath(f), (1,1,1) if u < .45 else (.05,.05,.12), a=.05+.09*rng.rand())
    for _ in range(5): x, y = rng.uniform(x0,x1), rng.uniform(y0,y1); P.ink([(x,y),(x+rng.uniform(-8,8),y+rng.uniform(4,9)),(x+rng.uniform(-10,10),y+rng.uniform(10,20))], 1.3, dk(c,.75)[:3], .55, (.2,.7))
    if moss:
        for _ in range(int((x1-x0)/4)): x = rng.uniform(x0,x1); yy = y0+(y1-y0)*rng.uniform(.0,.34); P.fill(topath(ov(x,yy,rng.uniform(4,9),rng.uniform(2.4,5),0,16)), mix(moss, lt(moss,.5), rng.rand()), a=.75)
    P.unclip(); P.vol(p, 9, .45, .5); P.outline(q, w, OL, .96); return q
def mai(P, cx, yb, w, h, c='#2f7f8c', cong=9, song=True, goc='#ffd35a', w0=2.4):
    """mái ngói cong; yb: mép dưới, w: nửa rộng mép dưới, h: cao"""
    hw = w*.52; q = pth([(cx-w-6,yb-cong,1),(cx-w*.80,yb-h*.36),(cx-hw,yb-h,1),(cx+hw,yb-h,1),(cx+w*.80,yb-h*.36),(cx+w+6,yb-cong,1),(cx+w*.5,yb-1),(cx,yb+1.5),(cx-w*.5,yb-1)]); p = topath(q)
    P.grad(p, (cx,yb-h), (cx,yb), [lt(c,.55), c, dk(c,.5)]); P.clip(p); n = max(6, int(w/4.2))
    for i in range(n+1): u = -1+2*i/n; P.ink([(cx+u*hw,yb-h),(cx+u*w*.82,yb-h*.38),(cx+u*(w+4),yb+2)], 1.7, dk(c,.62)[:3], .8, (0,0)); P.ink([(cx+u*hw+1.4,yb-h),(cx+u*w*.82+1.6,yb-h*.38),(cx+u*(w+4)+1.8,yb+2)], .9, lt(c,.7)[:3], .55, (0,0))
    P.unclip(); P.outline(q, w0, OL, .96); P.ink([(cx-w-6,yb-cong),(cx-w*.5,yb-1),(cx,yb+1.5),(cx+w*.5,yb-1),(cx+w+6,yb-cong)], 2.6, hexc(goc)[:3], .95, (.03,.03)); 
    if song: poly(P, [(cx-hw-3,yb-h-4),(cx+hw+3,yb-h-4),(cx+hw+1,yb-h+2),(cx-hw-1,yb-h+2)], [lt(goc,.5), goc, dk(goc,.4)], w=1.8); [sph(P, cx+sg*(hw+3), yb-h-4, 3.0, goc, 1.4) for sg in (-1,1)]
    for sg in (-1,1): sph(P, cx+sg*(w+6), yb-cong-1, 2.4, goc, 1.2)
def cot(P, x, y0, y1, w, c='#c8382e', de=True):
    poly(P, [(x-w,y0),(x+w,y0),(x+w,y1),(x-w,y1)], [lt(c,.45), c, dk(c,.5)], (x-w,0), (x+w,0), 2.0)
    for y in (y0+4, y1-7): poly(P, [(x-w-1,y-2.4),(x+w+1,y-2.4),(x+w+1,y+2.4),(x-w-1,y+2.4)], ['#fff0b0','#e0a840','#8a5a20'], w=1.4)
    if de: poly(P, [(x-w-4,y1-3),(x+w+4,y1-3),(x+w+6,y1+4),(x-w-6,y1+4)], ['#e8eef4','#a8b4c0','#5c6874'], w=1.8)
def cua(P, x, yb, w, h, c='#ffcf6a'):
    q = pth([(x-w,yb,1),(x-w,yb-h*.6),(x,yb-h),(x+w,yb-h*.6),(x+w,yb,1)]); P.rgrad(topath(q), (x,yb-h*.3), h*1.1, ['#fff8d8',c,'#a8501e']); P.outline(q, 1.8, OL, .95)
def phuong(P, x, y, w, h, c0='#fff0d0', c1='#d8a870'): return poly(P, [(x-w,y-h),(x+w,y-h),(x+w,y),(x-w,y)], [c0, c1, dk(c1,.45)], w=2.0)
# ---------- đồ trang trí trong bể ----------
@t('d_sao', 52, 48)
def _(P):
    a = [(math.sin(i*math.pi/5)*(23 if i%2 == 0 else 9.5), -21-math.cos(i*math.pi/5)*(21 if i%2 == 0 else 8.6)) for i in range(10)]; q = pth(a, n=10); P.rgrad(topath(q), (-5,-28), 30, ['#ffe0a0','#ff9a4a','#d8502a']); P.vol(topath(q), 9, .55, .45); P.outline(q, 2.4, OL, .96)
    for i in range(5):
        k = i*2*math.pi/5
        for d,r in ((6,1.9),(10.5,1.6),(14.5,1.25)): P.fill(topath(ov(math.sin(k)*d, -21-math.cos(k)*d*.92, r, r)), '#fff2c8', a=.95)
    P.fill(topath(ov(0,-21,2.6,2.4)), '#fff2c8')
@t('d_so', 70, 58)
def _(P):
    def vo(cy, sg, c):
        q = pth([(-28,cy,1),(-24,cy-sg*15),(-12,cy-sg*25),(0,cy-sg*28),(12,cy-sg*25),(24,cy-sg*15),(28,cy,1),(0,cy+sg*4)]); P.grad(topath(q), (0,cy-sg*28), (0,cy+sg*4), [lt(c,.6), c, dk(c,.4)]); P.clip(topath(q)); [P.ink([(0,cy+sg*6),(u*15,cy-sg*12),(u*27,cy-sg*30)], 1.6, dk(c,.5)[:3], .7, (0,0)) for u in np.linspace(-1.25,1.25,9)]; P.unclip(); P.vol(topath(q), 9, .45, .4); P.outline(q, 2.4, OL, .96)
    vo(-20, 1, '#ff9ab8'); q = ov(0,-18,25,8); P.grad(topath(q), (0,-26), (0,-10), ['#8a3a5a','#c86a8a']); P.outline(q, 1.8, OL, .9); glow(P, 0, -22, 22, '#ffffff', .8); sph(P, 0, -21, 9, '#f0eaff', 2.0); q = pth([(-28,-16,1),(-22,-4),(0,-1),(22,-4),(28,-16,1),(0,-9)]); P.grad(topath(q), (0,-16), (0,0), ['#ffc8d8','#e8789a','#9a3a5e']); P.vol(topath(q), 6, .45, .4); P.outline(q, 2.4, OL, .96)
@t('d_san', 100, 96)
def _(P):
    def nh(pts, w, c):
        P.ink(pts, w+3.4, OL, .96, (0,.12)); P.ink(pts, w, hexc(c)[:3], 1, (0,.12)); P.ink(np.array(spl(pts))+[-w*.2,-w*.08], w*.30, lt(c,.65)[:3], .85, (.1,.2), raw=True); e = pts[-1]; P.fill(topath(ov(e[0],e[1],w*.42,w*.42)), lt(c,.45))
    c1, c2, c3 = '#ff6a8c', '#ffae4a', '#b07aff'
    nh([(8,-6),(12,-30),(4,-52),(10,-72)], 7, c3); nh([(11,-34),(24,-48),(24,-64)], 6, c3)
    nh([(-14,-6),(-20,-34),(-34,-52),(-36,-70)], 8, c1); nh([(-19,-30),(-10,-52),(-16,-78)], 8, c1); nh([(-27,-44),(-44,-48),(-46,-58)], 6, c1); nh([(-13,-46),(-2,-58),(-2,-68)], 6, c1)
    nh([(24,-6),(28,-26),(40,-40),(40,-56)], 7.5, c2); nh([(29,-28),(22,-40),(28,-54)], 6, c2); nh([(36,-36),(46,-38),(47,-48)], 5, c2)
    for x,y,r,c in ((-30,-7,7,'#5ad8c8'),(2,-6,6,'#ff8ab8'),(38,-7,6,'#5ad8c8')): sph(P, x, y, r, c, 1.8)
    da(P, [(-46,0,1),(-40,-10),(-16,-13),(12,-11),(38,-12),(48,0,1)], '#9a8a78', 4, '#5aa060', 2.2)
@t('d_neo', 74, 96)
def _(P):
    c = ['#c8d4e0','#7a8898','#343e4c']; P.outline(ov(0,-82,8,8), 6.5, OL, .96, lo=1); P.outline(ov(0,-82,8,8), 3.6, hexc('#a8b6c4')[:3], 1, lo=1); poly(P, [(-4,-74),(4,-74),(5.5,-10),(-5.5,-10)], c, (-5,0), (6,0), 2.2); poly(P, [(-20,-64),(20,-64),(20,-57),(-20,-57)], c, w=2.0); [sph(P, sg*20, -60.5, 4.6, '#96a4b4', 1.8) for sg in (-1,1)]
    P.ink([(-28,-34),(-24,-14),(0,-6),(24,-14),(28,-34)], 13, OL, .96, (0,0)); P.ink([(-28,-34),(-24,-14),(0,-6),(24,-14),(28,-34)], 8.8, hexc('#7f8d9d')[:3], 1, (0,0)); P.ink([(-26,-32),(-22,-16),(0,-9),(22,-16)], 2, (1,1,1), .5, (.2,.4))
    for sg in (-1,1): poly(P, [(sg*28,-50),(sg*38,-30),(sg*18,-32)], c, w=2.2)
    pts = [(-9,-86),(-18,-70),(6,-58),(-12,-44),(12,-32),(-10,-20)]; P.ink(pts, 5.4, OL, .95, (0,0)); P.ink(pts, 3, hexc('#d8b478')[:3], 1, (0,0)); [P.fill(topath(ov(x,y,r,r*.6)), '#5fae5a', a=.8) for x,y,r in ((-2,-14,5),(20,-15,5),(-22,-18,6),(3,-62,4))]
@t('d_sui', 60, 60)
def _(P):
    da(P, [(-28,0,1),(-24,-16),(-13,-34),(-8,-37,1),(8,-37,1),(14,-33),(24,-15),(28,0,1)], '#7a8494', 9, '#4f9a66', 2.4); q = ov(0,-37,9,3.6); glow(P, 0, -40, 15, '#6af0ff', .9); P.rgrad(topath(q), (0,-37), 9, ['#ffffff','#7af0ff','#1a7aa8']); P.outline(q, 1.8, OL, .95); [P.ink([(x,-34),(x*1.5,-22),(x*1.7,-10)], 2.2, hexc('#7af0ff')[:3], .8, (0,.8)) for x in (-5,3,8)]
@t('d_ruong', 100, 78)
def _(P):
    T = lambda l: [(p[0], p[1]) for p in l]; c = '#a86a34'; glow(P, 0, -42, 35, '#ffe27a', .85); poly(P, T([(-38,-38),(38,-38),(34,-64),(-34,-64)]), [dk(c,.55), dk(c,.2)], w=2.6); cong_(P, [(-40,-38,1),(-42,-60),(-30,-72),(30,-72),(42,-60),(40,-38,1),(33,-42,1),(34,-58),(26,-65),(-26,-65),(-34,-58),(-33,-42,1)], [lt(c,.5), c, dk(c,.4)], w=2.6, r=5)
    rng = np.random.RandomState(3)
    for i in range(34): x = rng.uniform(-31,31); y = -37-(1-(x/33)**2)*rng.uniform(2,15); q = ov(x,y,5,3.6,rng.uniform(-.5,.5)); P.grad(topath(q), (x,y-4), (x,y+4), ['#fff6c0','#ffcf3a','#c07a18']); P.outline(q, 1.1, (.35,.18,.05), .9)
    sph(P, -14, -50, 5, '#ff5a6a', 1.6); sph(P, 12, -52, 4.4, '#5ad0ff', 1.6); sph(P, 24, -43, 4, '#6af08a', 1.4); poly(P, T([(-41,-36),(41,-36),(37,0),(-37,0)]), [lt(c,.4), c, dk(c,.5)], w=2.8, r=6); [P.ink([(-38,y),(38,y)], 1.5, dk(c,.7)[:3], .7, (0,0)) for y in (-24,-12)]
    for x in (-26,26): gold(P, np.array(T([(x-5,-36),(x+5,-36),(x+4.6,0),(x-4.6,0)]), float), 2.0, 3)
    gold(P, np.array(T([(-43,-39),(43,-39),(43,-32),(-43,-32)]), float), 2.2, 3); gold(P, pth([(-8,-40),(8,-40),(8,-24),(0,-18),(-8,-24)]), 2.0, 3); P.fill(topath(ov(0,-30,2,3)), (.12,.05,.03)); spark(P, 16, -62, 9); spark(P, -22, -56, 7)
@t('d_cau', 152, 74)
def _(P):
    c = ['#d4dce4','#98a4b2','#4c5866']; q = pth([(-72,0,1),(-66,-22),(-34,-40),(0,-46),(34,-40),(66,-22),(72,0,1),(50,0,1),(42,-14),(24,-24),(0,-28),(-24,-24),(-42,-14),(-50,0,1)]); P.grad(topath(q), (0,-46), (0,0), c); P.clip(topath(q))
    for i in range(13): a = -1.35+i*.225; P.ink([(math.sin(a)*46,4-math.cos(a)*32),(math.sin(a)*86,8-math.cos(a)*62)], 1.5, (.10,.12,.18), .6, (0,0))
    P.unclip(); P.vol(topath(q), 7, .45, .45); P.outline(q, 2.6, OL, .96)
    pts = [(-70,-14),(-64,-36),(-34,-54),(0,-60),(34,-54),(64,-36),(70,-14)]
    for x,y in ((-62,-24),(-46,-34),(-24,-43),(0,-46),(24,-43),(46,-34),(62,-24)): poly(P, [(x-3,y-15),(x+3,y-15),(x+3,y+1),(x-3,y+1)], c, w=1.6); sph(P, x, y-17, 3.4, '#b4c0cc', 1.4)
    P.ink([(-64,-34),(-34,-50),(0,-57),(34,-50),(64,-34)], 6, OL, .95, (0,0)); P.ink([(-64,-34),(-34,-50),(0,-57),(34,-50),(64,-34)], 3.4, hexc('#c4ced8')[:3], 1, (0,0)); [P.fill(topath(ov(x,y,r,r*.5)), '#5fae5a', a=.8) for x,y,r in ((-58,-20,7),(-40,-30,6),(30,-37,7),(60,-16,8),(6,-44,5))]
@t('d_den', 60, 108, 30, 4)
def _(P):
    P.ink([(0,-2),(0,22)], 3.4, OL, .95, (0,0)); P.ink([(0,-2),(0,22)], 1.6, hexc('#ffd86a')[:3], 1, (0,0)); glow(P, 0, 46, 30, '#ff8a5a', .7); q = pth([(-9,28),(9,28),(23,38),(26,49),(22,60),(9,69),(-9,69),(-22,60),(-26,49),(-23,38)]); P.rgrad(topath(q), (0,46), 32, ['#fff2b0','#ff8a4a','#d8301f','#8a1420'], [0,.35,.75,1]); P.clip(topath(q)); [P.ink([(x*.42,26),(x,48),(x*.42,71)], 1.6, hexc('#ffcf6a')[:3], .7, (0,0)) for x in (-20,-11,0,11,20)]; P.unclip(); P.vol(topath(q), 9, .4, .4); P.outline(q, 2.4, OL, .96)
    for y in (26,71): gold(P, np.array([(-11,y-3.4),(11,y-3.4),(11,y+3.4),(-11,y+3.4)], float), 1.8, 3)
    [(P.ink([(x,74),(x*1.2,88),(x*1.1,101)], 2.6, hexc('#ff5a3a')[:3], .95, (0,.4))) for x in (-5,0,5)]; sph(P, 0, 77, 3.4, '#ffd35a', 1.4)
@t('d_sua', 84, 112, 42, 44)
def _(P):
    for i,x in enumerate((-20,-12,-4,4,12,20)): pts = [(x,0),(x*1.15+(-1)**i*5,18),(x*1.05-(-1)**i*6,38),(x*1.2+(-1)**i*4,62)]; P.ink(pts, 4.4, hexc('#8a6aff')[:3], .55, (0,.7)); P.ink(pts, 2, hexc('#e8dcff')[:3], .85, (0,.7))
    for x in (-8,0,8): pts = [(x,2),(x*1.4-5,16),(x*1.1+5,30),(x*1.3-3,46)]; P.ink(pts, 8, hexc('#ffa8f0')[:3], .38, (0,.6)); P.ink(pts, 3, (1,1,1), .5, (0,.6))
    q = pth([(-32,2,1),(-34,-16),(-22,-34),(0,-40),(22,-34),(34,-16),(32,2,1),(22,-3),(11,3),(0,-3),(-11,3),(-22,-3)]); P.rgrad(topath(q), (-8,-24), 46, [(1,1,1,.98),(.86,.80,1,.92),(.62,.48,1,.88),(.42,.26,.86,.92)], [0,.3,.7,1]); P.clip(topath(q)); [P.ink([(0,-40),(u*18,-22),(u*30,4)], 1.6, (1,1,1), .45, (.1,.1)) for u in (-1,-.5,0,.5,1)]; [P.fill(topath(ov(x,y,r,r)), '#ffc8f8', a=.8) for x,y,r in ((-14,-14,3.4),(0,-20,4),(14,-13,3.4),(-24,-8,2.4),(24,-8,2.4))]; P.unclip(); P.vol(topath(q), 11, .5, .25); P.outline(q, 2.0, (.30,.18,.62), .9); P.light(topath(ov(-13,-28,9,5,-.5)), .85, 1.6)
@t('d_thap', 104, 150)
def _(P):
    for i in range(4):
        w = 36-i*7; yb = -10-i*30; phuong(P, 0, yb, w*.62, 20); [poly(P, [(x-2,yb-20),(x+2,yb-20),(x+2,yb),(x-2,yb)], ['#e85a42','#a82a22'], w=1.4) for x in (-w*.56, w*.56)]; cua(P, 0, yb, 5, 14); [cua(P, x, yb-3, 3, 9) for x in (-w*.33, w*.33)]; mai(P, 0, yb-17, w, 14, '#2f8a94', 7)
    poly(P, [(-32,-10),(32,-10),(38,0),(-38,0)], ['#e0e8f0','#a0acb8','#5a6672'], w=2.4); P.ink([(0,-120),(0,-140)], 5, OL, .95, (0,.3)); P.ink([(0,-120),(0,-139)], 2.6, hexc('#ffd35a')[:3], 1, (0,.3)); [sph(P, 0, y, r, '#ffcf4a', 1.6) for y,r in ((-122,4.6),(-129,3.6),(-135,2.8))]; [P.fill(topath(ov(x,y,r,r*.5)), '#5fae5a', a=.75) for x,y,r in ((-30,-5,7),(26,-3,8),(-22,-27,5))]
@t('d_tau', 172, 124)
def _(P):
    for x0,x1,y1,w in ((-20,-34,-112,7),(34,44,-78,6)): P.ink([(x0,-30),(x1,y1)], w+3, OL, .96, (0,.05)); P.ink([(x0,-30),(x1,y1)], w, hexc('#8a5a34')[:3], 1, (0,.05)); P.ink([(x0-1,-32),(x1-1,y1+3)], w*.3, hexc('#d8a878')[:3], .8, (0,.05))
    P.ink([(-58,-88),(-6,-96)], 6, OL, .95, (.05,.05)); P.ink([(-58,-88),(-6,-96)], 3.4, hexc('#9a6a40')[:3], 1, (.05,.05)); cong_(P, [(-56,-87,1),(-8,-94,1),(-4,-70),(-12,-56,1),(-22,-62),(-26,-48,1),(-38,-58),(-50,-46,1),(-52,-66)], ['#f4ecd4','#c4b48c','#7a6a4a'], w=2.2, r=8); P.fill(topath(ov(-26,-74,5,7,.3)), (.06,.10,.16)); P.fill(topath(ov(-44,-64,3,4,.3)), (.06,.10,.16)); P.ink([(30,-66),(56,-72)], 4.4, OL, .95, (.05,.05)); P.ink([(30,-66),(56,-72)], 2.4, hexc('#9a6a40')[:3], 1, (.05,.05))
    q = pth([(-82,-52,1),(-60,-34),(-20,-28),(30,-32),(62,-46,1),(70,-62,1),(80,-60,1),(72,-24),(52,-2,1),(-54,-2,1),(-72,-20)]); P.grad(topath(q), (-20,-50), (10,0), ['#c88a52','#855232','#3e2414']); P.clip(topath(q)); [P.ink([(-90,y-14),(-30,y),(30,y-2),(90,y-22)], 1.9, (.14,.07,.04), .75, (0,0)) for y in (-24,-16,-8,0)]
    for x,y,a,b in ((-34,-14,13,9),(34,-20,9,7)): h = np.array([(x+math.cos(k)*a*(1+.25*math.sin(k*5)), y+math.sin(k)*b*(1+.25*math.cos(k*4))) for k in np.linspace(0,2*math.pi,22,endpoint=False)]); P.fill(topath(h), (.04,.05,.09)); P.outline(h, 1.6, OL, .9); [P.ink([(x+d,y-b),(x+d*1.1,y+b)], 2.2, hexc('#6a4022')[:3], .9, (0,0)) for d in (-5,4)]
    P.unclip(); P.vol(topath(q), 11, .45, .5); P.outline(q, 2.8, OL, .96); P.ink([(-82,-52),(-60,-35),(-20,-29),(30,-33),(62,-47)], 4.4, OL, .95, (0,0)); P.ink([(-81,-52),(-60,-36),(-20,-30),(30,-34),(62,-48)], 2.4, hexc('#d8a05e')[:3], 1, (0,0)); [P.fill(topath(ov(x,y,r,r*.55)), '#4fa060', a=.78) for x,y,r in ((-62,-20,9),(8,-6,11),(56,-12,8),(-20,-28,7),(66,-44,5))]; da(P, [(-84,0,1),(-70,-9),(-50,-6),(-44,0,1)], '#8a8478', 2, None, 2); da(P, [(36,0,1),(52,-10),(74,-8),(84,0,1)], '#8a8478', 6, None, 2)
@t('d_chau', 74, 84)
def _(P):
    for sg in (-1,0,1): P.ink([(sg*8,-14),(sg*22,-8),(sg*26,0)], 8, OL, .96, (0,.1)); P.ink([(sg*8,-14),(sg*22,-8),(sg*26,-1)], 5, hexc('#e8b44a')[:3], 1, (0,.1))
    gold(P, pth([(-22,-26,1),(-14,-14),(0,-11),(14,-14),(22,-26,1),(0,-20)]), 2.2, 5); glow(P, 0, -48, 34, '#7ad8ff', .85); sph(P, 0, -48, 25, '#4aa8f0', 2.6); P.clip(topath(ov(0,-48,24,24))); [P.ink([(math.cos(a+t*2.6)*(4+t*17), -48+math.sin(a+t*2.6)*(4+t*17)) for t in np.linspace(0,1,14)], 4.4, (1,1,1), .55, (.2,.6)) for a in (0,2.1,4.2)]; P.unclip(); P.light(topath(ov(-8,-58,7,4.4,-.6)), .95, 1.2); [P.ink([(sg*20,-26),(sg*25,-38),(sg*21,-50)], 6.4, OL, .96, (0,.4)) or P.ink([(sg*20,-26),(sg*24.6,-38),(sg*21,-49)], 3.8, hexc('#ffd35a')[:3], 1, (0,.4)) for sg in (-1,1)]
@t('d_sen', 120, 80)
def _(P):
    for x,y,a,b,c in ((-34,-6,24,6.5,'#3f9a5a'),(36,-5,22,6,'#4aa864'),(4,-3,28,5,'#357f4c')): q = ov(x,y,a,b); P.grad(topath(q), (x,y-b), (x,y+b), [lt(c,.45), c, dk(c,.4)]); P.outline(q, 2.0, OL, .95); [P.ink([(x,y),(x+math.cos(k)*a*.86,y+math.sin(k)*b*.86)], 1.1, dk(c,.5)[:3], .6, (0,0)) for k in np.linspace(0,6.28,9)[:-1]]
    glow(P, 0, -38, 36, '#ffb0e0', .7)
    for a,L,w in ((-1.30,34,17),(1.30,34,17),(-.92,46,21),(.92,46,21),(-.48,55,23),(.48,55,23),(0,60,25)):
        T = lambda l: shift(l, 0, -8, 1, a); q = pth(T([(0,0,1),(-w*.60,-L*.38),(-w*.44,-L*.74),(0,-L,1),(w*.44,-L*.74),(w*.60,-L*.38)])); g = T([(0,0),(0,-L)]); P.grad(topath(q), tuple(g[0]), tuple(g[1]), ['#fff6fb','#ffc0e0','#ff6ab8']); P.vol(topath(q), 6, .4, .35); [P.ink(T([(k*w*.22,-4),(k*w*.34,-L*.5),(k*w*.08,-L*.9)]), 1.0, hexc('#d84a94')[:3], .5, (.1,.5)) for k in (-1,0,1)]; P.outline(q, 1.9, (.45,.10,.32), .95)
    glow(P, 0, -20, 20, '#ffe88a', .9); sph(P, 0, -20, 8, '#ffd84a', 1.8); [P.fill(topath(ov(math.cos(k)*4.4,-20+math.sin(k)*4,1.3,1.3)), '#a86a10') for k in np.linspace(0,6.28,7)[:-1]]; spark(P, 14, -52, 9); spark(P, -20, -44, 7)
@t('d_mon', 196, 150)
def _(P):
    for sg in (-1,1): da(P, [(sg*40,0,1),(sg*46,-13),(sg*62,-18),(sg*80,-12),(sg*86,0,1)], '#8a94a4', 5+sg, '#5aa060', 2.2)
    glow(P, 0, -52, 47, '#ffe08a', .55); [cot(P, sg*30, -98, -6, 6.5) for sg in (-1,1)]; [cot(P, sg*62, -70, -6, 5.2) for sg in (-1,1)]
    for y0,y1,x in ((-92,-82,40),(-78,-70,38)): poly(P, [(-x,y0),(x,y0),(x,y1),(-x,y1)], ['#ff7a5a','#c8302a','#7a1418'], w=2.0)
    [poly(P, [(sg*30,-64),(sg*70,-64),(sg*70,-56),(sg*30,-56)], ['#ff7a5a','#c8302a','#7a1418'], w=2.0) for sg in (-1,1)]; poly(P, [(-19,-108),(19,-108),(17,-80),(-17,-80)], ['#3a5ac8','#1f2f80'], w=2.2); gold(P, np.array([(-21,-111),(21,-111),(21,-107),(-21,-107)], float), 1.6, 2); ca(P, 0, -95, .30, '#ffb84a', '#fff4d8')
    [mai(P, sg*62, -68, 26, 15, '#2f7a9a', 8) for sg in (-1,1)]; mai(P, 0, -106, 50, 21, '#2f7a9a', 11); 
    for sg in (-1,1): P.ink([(sg*30,-70),(sg*22,-62),(sg*34,-50),(sg*24,-36),(sg*36,-22),(sg*28,-10)], 7.5, OL, .95, (.2,.5)); P.ink([(sg*30,-70),(sg*22,-62),(sg*34,-50),(sg*24,-36),(sg*36,-22),(sg*28,-10)], 4.8, hexc('#ffcf4a')[:3], 1, (.2,.5)); P.ink([(sg*29,-70),(sg*21,-62),(sg*33,-50),(sg*23,-36),(sg*35,-22)], 1.5, (1,1,.85), .9, (.2,.5)); sph(P, sg*29, -73, 5.2, '#ffd35a', 1.8)
    sph(P, 0, -134, 5.6, '#ff5a4a', 1.8); may(P, -64, -8, .36); may(P, 60, -7, .34)
@t('d_cay', 168, 166)
def _(P):
    c = '#8a5c3a'; [ (P.ink(l, w+3.2, OL, .96, (0,.3)), P.ink(l, w, hexc(c)[:3], 1, (0,.3)), P.ink(np.array(spl(l))+[-w*.22,-w*.05], w*.26, lt(c,.5)[:3], .8, (.05,.3), raw=True)) for l,w in (([(-8,-20),(-24,-8),(-42,-1)],10),([(8,-20),(26,-9),(44,-1)],10),([(0,-16),(4,-6),(12,0)],9))]
    q = pth([(-17,-4,1),(-11,-30),(-13,-56),(-26,-84,1),(-14,-76),(-4,-92,1),(4,-76),(24,-88,1),(12,-58),(11,-30),(18,-4,1),(0,-10)]); P.grad(topath(q), (-16,0), (18,0), [lt(c,.45), c, dk(c,.5)]); P.clip(topath(q)); [P.ink([(x,-2),(x+3,-30),(x-3,-60),(x*1.4,-90)], 1.7, dk(c,.65)[:3], .7, (0,0)) for x in (-9,-3,4,10)]; P.unclip(); P.vol(topath(q), 9, .4, .45); P.outline(q, 2.6, OL, .96); glow(P, 0, -36, 15, '#8affc8', .95); P.fill(topath(ov(0,-36,4.6,7)), '#eafff0')
    rng = np.random.RandomState(8)
    for x,y,a,b,k in ((-46,-84,34,22,0),(46,-86,34,22,0),(-22,-110,36,25,1),(26,-112,36,25,1),(0,-134,34,22,2),(0,-92,38,20,2)):
        c = ('#2f9a6a','#3ab87a','#5ad890')[k]; e = pth([(x+math.cos(t)*a*(1+.10*math.sin(t*7+k)), y+math.sin(t)*b*(1+.12*math.cos(t*6))) for t in np.linspace(0,2*math.pi,18,endpoint=False)], n=5); P.grad(topath(e), (x-a*.4,y-b), (x+a*.3,y+b), [lt(c,.5), c, dk(c,.55)]); P.clip(topath(e)); [leaf(P, x+rng.uniform(-a,a), y+rng.uniform(-b*.9,b), rng.uniform(9,13), rng.uniform(6,8), rng.uniform(-2.6,2.6), mix(c, '#d8ff9a', rng.uniform(0,.45)), .9, False) for _ in range(26)]; P.unclip(); P.vol(topath(e), 10, .35, .45); P.outline(e, 2.3, OL, .94)
    for x,y in ((-50,-76),(-30,-104),(8,-120),(34,-98),(54,-78),(-8,-84),(18,-88)): glow(P, x, y, 10, '#fff08a', .95); sph(P, x, y, 4, '#ffdc5a', 1.3)
@t('d_nui', 164, 118)
def _(P):
    glow(P, 0, -56, 54, '#ffd35a', .5); F = [([(-78,0),(-56,-34),(-30,0)],.05),([(-56,-34),(-40,-58),(-14,-30),(-30,0)],.35),([(-40,-58),(-26,-74),(-14,-30)],-.10),([(-26,-74),(0,-108),(-2,-52),(-14,-30)],.62),([(0,-108),(22,-78),(16,-40),(-2,-52)],.10),([(22,-78),(34,-60),(16,-40)],.42),([(-14,-30),(-2,-52),(16,-40),(10,0),(-30,0)],.12),([(34,-60),(52,-66),(48,-26),(16,-40)],.25),([(52,-66),(66,-36),(48,-26)],-.25),([(66,-36),(80,0),(44,0),(48,-26)],-.38),([(16,-40),(48,-26),(44,0),(10,0)],-.15)]; c = '#f0b030'
    facet(P, [(p, lt(c,k) if k > 0 else dk(c,-k*1.4)) for p,k in F], 2.8, [(-78,0),(-56,-34),(-40,-58),(-26,-74),(0,-108),(22,-78),(34,-60),(52,-66),(66,-36),(80,0)], 1.2); rng = np.random.RandomState(5)
    for i in range(26): x = rng.uniform(-70,70); y = -rng.uniform(1,7); q = ov(x,y,5.4,3.4,rng.uniform(-.4,.4)); P.grad(topath(q), (x,y-4), (x,y+4), ['#fff6c0','#ffcf3a','#c07a18']); P.outline(q, 1.1, (.35,.18,.05), .9)
    for x,y,c,s in ((-52,-10,'#ff5a7a',.34),(44,-14,'#5ad0ff',.36),(-6,-10,'#7af08a',.30)): crystal(P, x, y, s, .1, c)
    for x,y,r in ((0,-96,13),(-40,-52,9),(54,-58,10),(16,-44,8)): spark(P, x, y, r)
@t('d_cung', 216, 172)
def _(P):
    da(P, [(-104,0,1),(-96,-16),(-70,-24),(-30,-22),(20,-24),(66,-22),(96,-16),(104,0,1)], '#8a94a8', 12, '#4f9a78', 2.6, 40)
    for sg in (-1,1):
        x = sg*72; phuong(P, x, -20, 17, 34); cua(P, x, -20, 6, 20); [cot(P, x+d, -54, -22, 2.8, de=False) for d in (-15,15)]; mai(P, x, -50, 27, 17, '#1f8f9a', 9); phuong(P, x, -66, 11, 16); cua(P, x, -67, 4, 11); mai(P, x, -78, 19, 14, '#1f8f9a', 8); sph(P, x, -97, 3.6, '#ffd35a', 1.4)
    poly(P, [(-40,-10),(40,-10),(50,-1),(-50,-1)], ['#f0f6fa','#b4c0cc','#66727e'], w=2.2); poly(P, [(-46,-22),(46,-22),(42,-10),(-42,-10)], ['#f0f6fa','#b4c0cc','#66727e'], w=2.2); phuong(P, 0, -22, 40, 40, '#ffe8c0', '#d89a60'); cua(P, 0, -22, 11, 31); [cua(P, x, -24, 6, 22) for x in (-24,24)]; [cot(P, x, -62, -22, 3.6) for x in (-38,-14,14,38)]; mai(P, 0, -58, 56, 24, '#1a7f94', 12); phuong(P, 0, -80, 26, 24, '#ffe8c0', '#d89a60'); [cua(P, x, -81, 5, 15) for x in (-13,0,13)]; [cot(P, x, -104, -80, 2.8, de=False) for x in (-24,24)]; mai(P, 0, -101, 40, 22, '#1a7f94', 11); phuong(P, 0, -121, 12, 13, '#ffe8c0', '#d89a60'); cua(P, 0, -122, 4.4, 9); mai(P, 0, -131, 22, 16, '#1a7f94', 9); glow(P, 0, -155, 13, '#ffe88a', .95); sph(P, 0, -155, 6, '#ffe27a', 1.8)
    for sg in (-1,1): P.ink([(sg*30,-80),(sg*39,-90),(sg*36,-100)], 5.4, OL, .95, (0,.5)); P.ink([(sg*30,-80),(sg*38.6,-90),(sg*36,-99)], 3, hexc('#ffd35a')[:3], 1, (0,.5))
    may(P, -84, -8, .42, '#e8fbff', '#7ac8d8'); may(P, 82, -7, .44, '#e8fbff', '#7ac8d8'); may(P, -30, -3, .26, '#e8fbff', '#7ac8d8')
# ---------- đạo cụ các cảnh ----------
@t('lo_dan', 196, 206)
def _(P):
    c = ('#f8dc98','#c4862f','#5e3212')
    for sg in (-1,0,1): gold(P, pth([(sg*46-9,-46),(sg*46+9,-46),(sg*52+8,-14),(sg*55+11,-1,1),(sg*55-11,-1,1),(sg*52-9,-14)]), 2.6, 7, c)
    for sg in (-1,1): pts = [(sg*58,-120),(sg*84,-132),(sg*88,-160),(sg*66,-166)]; P.ink(pts, 17, OL, .96, (0,.1)); P.ink(pts, 12, hexc('#d89a3a')[:3], 1, (0,.1)); P.ink(np.array(spl(pts))+[-2,-2], 3, hexc('#fff0b8')[:3], .9, (.1,.2), raw=True); sph(P, sg*64, -167, 7.5, '#e8b04a', 2.2)
    q = pth([(-70,-124,1),(70,-124,1),(80,-92),(64,-58),(34,-40),(-34,-40),(-64,-58),(-80,-92)]); gold(P, q, 3.2, 20, c); P.clip(topath(q)); [P.ink([(-90,y),(-40,y+7),(40,y+7),(90,y)], 2.2, hexc('#fff0b8')[:3], .6, (0,0)) for y in (-114,-54)]
    for k in range(7): x = -72+k*24; P.ink([(x,-66),(x+5,-74),(x+13,-74),(x+16,-66),(x+10,-62),(x+7,-67)], 2.2, hexc('#ffe9a8')[:3], .7, (.1,.2))
    P.unclip(); q = ov(0,-88,25,25,0,50); P.rgrad(topath(q), (0,-90), 27, ['#fff6c8','#ffa83a','#b8361a']); P.outline(q, 4.4, (.36,.17,.05), 1); P.outline(ov(0,-88,25,25,0,50), 2, hexc('#ffe9a8')[:3], 1, lo=1); lua(P, 0, -72, .44)
    gold(P, np.array([(-78,-136),(78,-136),(78,-122),(-78,-122)], float), 2.8, 6, ('#fff4c0','#e6ae4a','#8a5420')); gold(P, pth([(-62,-137,1),(-54,-154),(-28,-166),(28,-166),(54,-154),(62,-137,1)]), 2.8, 12, c); [P.fill(topath(ov(x,-150,5,6.5)), (.10,.04,.02)) or P.outline(ov(x,-150,5,6.5), 1.6, hexc('#ffe9a8')[:3], .9, lo=1) for x in (-30,0,30)]; gold(P, pth([(-15,-166),(-11,-178),(11,-178),(15,-166)]), 2.2, 5, c); sph(P, 0, -186, 11, '#ff5a3a', 2.6); spark(P, -30, -112, 10)
@t('den_than', 190, 132)
def _(P):
    P.ink([(56,-52),(86,-62),(82,-24),(44,-22)], 15, OL, .96, (0,.1)); P.ink([(56,-52),(85,-61),(80,-25),(44,-23)], 9.4, hexc('#e8b04a')[:3], 1, (0,.1)); P.ink([(57,-55),(80,-62),(82,-46)], 2.4, hexc('#fff4c0')[:3], .9, (.1,.4))
    gold(P, pth([(-26,-14,1),(26,-14,1),(38,-1,1),(-38,-1,1)]), 2.6, 6); q = pth([(-90,-78,1),(-68,-60),(-40,-58),(-14,-70),(24,-70),(56,-54),(62,-34),(36,-14),(-20,-14),(-48,-30),(-74,-52)]); gold(P, q, 3.2, 17); P.clip(topath(q)); P.ink([(-70,-56),(-30,-44),(20,-46),(62,-40)], 2.4, hexc('#fff0b8')[:3], .75, (0,0)); [P.ink([(x,-38),(x+6,-32),(x+12,-38),(x+6,-44),(x,-38)], 2, hexc('#fff0b8')[:3], .75, (0,0)) for x in range(-34,44,16)]; [sph(P, x, -28, 4, c, 1.4) for x,c in ((-14,'#ff5a6a'),(6,'#5ad0ff'),(26,'#7af08a'))]; P.unclip()
    gold(P, pth([(-24,-70,1),(-10,-84),(8,-92),(26,-84),(36,-70,1),(6,-66)]), 2.6, 9); sph(P, 7, -98, 7.5, '#ff5a6a', 2.4); P.light(topath(ov(-30,-50,14,4,-.2)), .7, 2); spark(P, 30, -78, 13); spark(P, -60, -62, 9)
@t('nhim', 76, 76, 38, 38)
def _(P):
    rng = np.random.RandomState(2)
    for lp,c in ((0,'#3a1f52'),(1,'#6a3a8c')):
        for i in range(17): a = i*2*math.pi/17+lp*.18; L = 34-lp*3+rng.uniform(-3,3); P.ink([(math.cos(a)*10,math.sin(a)*10),(math.cos(a)*L,math.sin(a)*L)], 6-lp*1.4, OL if lp == 0 else hexc(c)[:3], 1, (0,.9)); P.ink([(math.cos(a)*10,math.sin(a)*10),(math.cos(a)*(L-2),math.sin(a)*(L-2))], 3.6-lp, hexc(c)[:3] if lp == 0 else lt(c,.35)[:3], 1, (0,.9))
    sph(P, 0, 0, 18, '#5a2f7a', 2.4); [(P.fill(topath(ov(x,-2,5,5.6)), '#fff4f0'), P.outline(ov(x,-2,5,5.6), 1.4, OL, .95), P.fill(topath(ov(x*.86,-1,2.4,3)), '#d8202a')) for x in (-6.5,6.5)]; P.ink([(-13,-9),(-3,-5)], 2.6, OL, 1, (0,.1)); P.ink([(13,-9),(3,-5)], 2.6, OL, 1, (0,.1)); P.ink([(-6,8),(-2,6),(2,8),(6,6)], 2, OL, .95, (.1,.1))
@t('bong', 76, 76, 38, 38)
def _(P):
    q = ov(0,0,34,34,0,60); P.rgrad(topath(q), (0,0), 34, [(1,1,1,.04),(.80,.95,1,.08),(.70,.92,1,.32),(1,1,1,.80)], [0,.62,.88,1]); P.outline(q, 1.8, (.92,1,1), .95, lo=.8); P.ink([(math.cos(a)*27,math.sin(a)*27) for a in np.linspace(3.4,4.5,12)], 6, (1,1,1), .85, (.4,.4), blur=.6, raw=True); P.light(topath(ov(13,-22,3.4,2.4,.6)), .9, .6); P.ink([(math.cos(a)*28,math.sin(a)*28) for a in np.linspace(.3,1.4,12)], 3.4, hexc('#ffb0f0')[:3], .55, (.4,.4), blur=.8, raw=True)
@t('vo', 92, 92, 46, 46)
def _(P):
    glow(P, 0, 0, 44, '#ffe27a', .4); P.clip(topath(ov(0,0,36,36))); [P.ink([(k*9-50,-50),(k*9+50,50)], 1.8, hexc('#fff0b0')[:3], .75, (0,0)) or P.ink([(k*9+50,-50),(k*9-50,50)], 1.8, hexc('#fff0b0')[:3], .75, (0,0)) for k in range(-6,7)]; P.unclip(); P.outline(ov(0,0,38,38,0,60), 7.5, OL, .96, lo=1); P.outline(ov(0,0,38,38,0,60), 4.6, hexc('#ffcf4a')[:3], 1, lo=1); P.outline(ov(-.6,-.8,38,38,0,60), 1.4, (1,1,.9), .9, lo=1); [sph(P, math.cos(a)*38, math.sin(a)*38, 4.2, c, 1.5) for a,c in zip(np.linspace(0,2*math.pi,7)[:-1], ('#ff6a5a','#5ad0ff','#7af08a')*2)]
def co(P, c, k):
    P.ink([(-18,0),(-18,-96)], 6, OL, .96, (0,0)); P.ink([(-18,-1),(-18,-95)], 3.4, hexc('#c88a4a')[:3], 1, (0,0)); q = pth([(-17,-92,1),(0,-86),(16,-92),(32,-86,1),(24,-68),(32,-48,1),(14,-54),(0,-48),(-17,-54,1)]); P.grad(topath(q), (-17,-90), (30,-50), [lt(c,.45), c, dk(c,.5)]); P.vol(topath(q), 7, .4, .45); P.outline(q, 2.4, OL, .96); P.outline(ov(5,-70,11,11), 2.2, hexc('#ffe9a8')[:3], .95, lo=1); sph(P, -18, -98, 4.4, '#ffd35a', 1.6)
    if k: P.ink([(5,-78),(10,-70),(5,-62),(0,-70),(5,-78)], 3, hexc('#ffe9a8')[:3], 1, (0,0))
    else: P.ink([(-1,-76),(11,-64)], 3, hexc('#ffe9a8')[:3], 1, (0,0)); P.ink([(11,-76),(-1,-64)], 3, hexc('#ffe9a8')[:3], 1, (0,0))
@t('co_ta', 76, 108)
def _(P): co(P, '#2f9ad8', 1)
@t('co_dich', 76, 108)
def _(P): co(P, '#d8402f', 0)
@t('ngai', 150, 110)
def _(P):
    """ngai tông chủ, dùng ở bảng xếp hạng"""
    poly(P, [(-52,-10),(52,-10),(60,-1),(-60,-1)], ['#e8eef4','#a8b4c0','#5c6874'], w=2.4); poly(P, [(-44,-20),(44,-20),(48,-10),(-48,-10)], ['#e8eef4','#a8b4c0','#5c6874'], w=2.2); q = pth([(-30,-22,1),(-34,-70),(-26,-92),(0,-104),(26,-92),(34,-70),(30,-22,1)]); gold(P, q, 3, 10); poly(P, [(-22,-34),(22,-34),(22,-78),(-22,-78)], ['#e8483a','#8a1a1c'], w=2); cong_(P, [(-26,-40),(26,-40),(28,-28),(-28,-28)], ['#ff7a5a','#b8302a'], w=2.2, r=5)
    for sg in (-1,1): gold(P, pth([(sg*30,-52),(sg*46,-56),(sg*50,-48),(sg*44,-20),(sg*34,-20),(sg*36,-44)]), 2.4, 5); sph(P, sg*48, -56, 5.4, '#ffd35a', 1.8)
    sph(P, 0, -92, 7, '#ff5a4a', 2)
def ve(ten, k=TL):
    f, w, h, ox, oy = N[ten]; kit.K = math.ceil(3*k); P = kit.Part(ten, int(w), int(h), ox, oy); f(P); W, H = round(w*k), round(h*k); a = P.b.makeImageSnapshot().toarray(colorType=kit.skia.ColorType.kRGBA_8888_ColorType).astype(np.float32)/255; al = a[...,3:4]; A = np.dstack([a[...,:3]*al, al]); return cv2.resize(A, (W, H), interpolation=cv2.INTER_AREA)
def nuong():
    """xếp tranh theo hàng (cao trước), ghi assets/canh.png và src/canh_bang.rs"""
    S = 2048; ds = sorted(N, key=lambda n: -N[n][2]); x = y = 2; cao = 0; o = {}; A = np.zeros((S, S, 4), np.float32)
    for n in ds:
        a = ve(n); h, w = a.shape[:2]
        if x+w+2 > S: x = 2; y += cao+2; cao = 0
        assert y+h+2 <= S, 'tràn ảnh'; A[y:y+h, x:x+w] = a; o[n] = (x, y, w, h); x += w+2; cao = max(cao, h)
    import nen; y0 = nen.ghep(A); H = 2048; b = np.clip(A[:H]*255+.5, 0, 255).astype(np.uint8); goc = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..'); p = os.path.join(goc, 'assets/canh.png'); cv2.imwrite(p, cv2.cvtColor(b, cv2.COLOR_RGBA2BGRA), [cv2.IMWRITE_PNG_COMPRESSION, 9])
    with open(os.path.join(goc, 'src/canh_bang.rs'), 'w') as f:
        f.write('// Sinh ra bởi tools/nhan_dang/canh.py (python3 canh.py nuong), đừng sửa tay.\n/// tên, ô trong ảnh (x, y, rộng, cao điểm ảnh), cỡ trong game (rộng, cao), gốc (x, y) tính từ góc trên trái\npub const CAO: f32 = %d.0;\n/// hàng đầu của năm ô nền bể (nen.py)\npub const NEN_Y: f32 = %d.0;\npub const T: [(&str, [f32; 8]); %d] = [\n' % (H, y0, len(o)))
        for n in sorted(o): f.write('    ("%s", [%s]),\n' % (n, ', '.join('%.1f' % v for v in (*o[n], N[n][1], N[n][2], N[n][3], N[n][4]))))
        f.write('];\n')
    print(len(o), 'tranh', b.shape, os.path.getsize(p)//1024, 'KB')
if __name__ == '__main__':
    if sys.argv[1:] == ['nuong']: nuong(); sys.exit()
    ks = [k for k in N if any(k.startswith(p) for p in sys.argv[1].split(','))] if len(sys.argv) > 1 else list(N); W = 1500; x = y = 8; cao = 0; o = []
    for k in ks:
        a = ve(k, 2.0); h, w = a.shape[:2]
        if x+w+8 > W: x = 8; y += cao+10; cao = 0
        o.append((a, x, y)); x += w+10; cao = max(cao, h)
    B = bg(y+cao+8, W, (.10,.26,.30), (.06,.14,.18)); [over(B, a, x, y) for a,x,y in o]; save(B, '/tmp/canh.png'); print(len(ks))
