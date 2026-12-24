# Bộ cọ cho biểu tượng: ô 128 điểm, gốc toạ độ ở giữa, vật nằm gọn trong khoảng -54..54.
from kit import *
from toc import ov, gold, gem
OL = (.09,.07,.13)
TC = ['#c4d0d8','#45cf86','#6aa6ff','#ffb638','#ff7358','#b47dff','#fff0be']   # màu bảy giai đoạn
IC = {}
def ic(*names):
    def w(f):
        for n in names: IC[n] = f
        return f
    return w
def lt(c, k=.45): return mix(c, (1,1,1), k)
def dk(c, k=.45): return mix(c, (.05,.03,.12), k)
def pth(pts, cl=True, n=14): return spl(pts, cl, n)
def shp(P, pts, c0, c1, g=((-20,-40),(20,40)), r=10, w=3.0, up=.45, dn=.45, a=1.0, sp=True, mid=None):
    """hình kín tô chuyển màu, phồng khối, viền"""
    q = pth(pts) if sp else np.array([p[:2] for p in pts], float); p = topath(q)
    P.grad(p, g[0], g[1], [c0, mid or mix(c0,c1,.5), c1], [0,.5,1], 'fix', a); P.vol(p, r, up, dn)
    if w: P.outline(q, w, OL, .96)
    return q
def glow(P, x, y, r, c, a=.55):
    c = hexc(c) if isinstance(c, str) else c; P.rgrad(topath(ov(x,y,r,r)), (x,y), r, [(*c[:3],a),(*c[:3],a*.45),(*c[:3],0)], [0,.45,1])
def spark(P, x, y, r, c=(1,1,1), a=1.0):
    q = []
    for i in range(8): k = i*math.pi/4; l = r if i%2 == 0 else r*.16; q.append((x+math.sin(k)*l, y-math.cos(k)*l))
    P.light(topath(np.array(q)), a, .5, c); P.light(topath(ov(x,y,r*.22,r*.22)), a, .8, c)
def sph(P, x, y, r, c, w=3.0, rim=True, hl=.9):
    q = ov(x,y,r,r,0,60); p = topath(q); P.rgrad(p, (x-r*.34,y-r*.42), r*1.55, [lt(c,.72), lt(c,.18), c, dk(c,.62)], [0,.28,.58,1])
    P.clip(p)
    if rim: P.ink(ov(x,y,r*.86,r*.86,0,60)[6:26], r*.12, lt(c,.7)[:3], .55, (.4,.4), blur=r*.05, raw=True, n=40)
    P.light(topath(ov(x-r*.34,y-r*.44,r*.26,r*.16,-.6)), hl, r*.03); P.light(topath(ov(x-r*.02,y-r*.62,r*.07,r*.05,-.3)), hl*.8, r*.02); P.unclip()
    if w: P.outline(q, w, OL, .96)
def leaf(P, x, y, L, w, a, c, ol=2.4, rib=True):
    T = lambda l: shift(l, x, y, 1, a); q = pth(T([(0,0,1),(-w*.62,-L*.28),(-w*.5,-L*.66),(0,-L,1),(w*.5,-L*.66),(w*.62,-L*.28)])); p = topath(q); g = T([(-w*.6,-L*.4),(w*.6,-L*.4)])
    P.grad(p, tuple(g[0]), tuple(g[1]), [lt(c,.35), c, dk(c,.42)], [0,.48,1]); P.vol(p, w*.5, .3, .35)
    if rib:
        P.ink(T([(0,-L*.02),(0,-L*.5),(0,-L*.94)]), 1.8, dk(c,.6)[:3], .75, (0,.6))
        for k in (.3,.5,.7): P.ink(T([(0,-L*k),(-w*.36,-L*(k+.13))]), 1.2, dk(c,.6)[:3], .5, (0,.6)); P.ink(T([(0,-L*k),(w*.36,-L*(k+.13))]), 1.2, dk(c,.6)[:3], .5, (0,.6))
    P.outline(q, ol, OL, .95)
def facet(P, polys, w=3.0, hull=None, inner=1.4):
    for pts, c in polys: P.fill(topath(np.array(pts, float)), c)
    for pts, c in polys: P.ink(np.array(pts+[pts[0]], float), inner, (1,1,1), .30, (0,0), raw=True, n=60)
    if hull is not None: P.outline(np.array(hull, float), w, OL, .97)
def crystal(P, x, y, s, r, c):
    T = lambda l: [tuple(p[:2]) for p in shift(l, x, y, s, r)]
    a,b,d,e,f,g = (0,-50),(-20,-28),(-17,32),(2,50),(22,30),(20,-26); m0,m1 = (-3,-20),(1,36)
    facet(P, [(T([a,b,m0]), lt(c,.62)), (T([a,m0,g]), lt(c,.28)), (T([b,d,m1,m0]), lt(c,.34)), (T([m0,m1,f,g]), dk(c,.16)), (T([d,e,m1]), dk(c,.10)), (T([m1,e,f]), dk(c,.42))], 3.0*max(.75,s), T([a,b,d,e,f,g]), 1.3)
    P.light(topath(np.array(T([(-15,-22),(-9,-24),(-7,20),(-12,22)]))), .55, .8)
# ------- tiền tệ -------
def xu(c):
    def f(P):
        glow(P, 0, 2, 58, c, .40); crystal(P, -25, 18, .58, -.42, c); crystal(P, 27, 20, .54, .40, dk(c,.08)); crystal(P, 1, -1, 1.02, .06, c); spark(P, 18, -34, 13)
    return f
for i,c in enumerate(('#4fd8a4','#5aa4ff','#b678ff','#ffd766')): IC[f'xu{i}'] = xu(c)
@ic('ngoc')
def _(P):
    c = '#39b8ff'; glow(P, 0, 0, 58, c, .42); T = lambda l: l
    A,B,C_,D,E = (-26,-36),(26,-36),(50,-8),(0,46),(-50,-8); a,b,c1,d = (-22,-8),(22,-8),(-12,-36),(12,-36)
    facet(P, [([A,E,a],lt(c,.35)),([A,a,c1],lt(c,.72)),([c1,a,(0,-8)],lt(c,.5)),([c1,(0,-8),d],lt(c,.85)),([d,(0,-8),b],lt(c,.42)),([d,b,B],lt(c,.58)),([B,b,C_],c),([E,D,a],dk(c,.12)),([a,D,(0,-8)],lt(c,.30)),([(0,-8),D,b],c),([b,D,C_],dk(c,.38))], 3.2, [A,B,C_,D,E], 1.5); spark(P, -22, -26, 15); spark(P, 30, 8, 8)
@ic('bn')
def _(P):
    glow(P, 0, 0, 60, '#b070ff', .6); sph(P, 0, 0, 42, '#3a1a78', 3.2); P.clip(topath(ov(0,0,40,40)))
    for k in range(3):
        a0 = k*2.094; pts = [(math.cos(a0+t*2.6)*(6+t*34), math.sin(a0+t*2.6)*(6+t*34)*.8) for t in np.linspace(0,1,14)]; P.ink(pts, 12, ('#ffd27a','#d88aff','#7ad8ff')[k] and hexc(('#ffd27a','#d88aff','#7ad8ff')[k])[:3], .62, (.1,.7), blur=2.5); P.ink(pts, 4, (1,1,1), .75, (.1,.8), blur=.6)
    glow(P, 0, 0, 20, '#fff3d0', 1.0); P.unclip(); P.light(topath(ov(-15,-20,10,6,-.6)), .8, 1.2)
    for x,y,r in ((-46,-30,9),(48,18,8),(30,-44,7)): spark(P, x, y, r, hexc('#ffe9b0')[:3])
@ic('td')
def _(P):
    glow(P, 0, 4, 60, '#ffc850', .55)
    for i,(a,L,w) in enumerate(((-1.15,46,20),(1.15,46,20),(-.62,54,24),(.62,54,24),(0,60,28))): 
        T = lambda l: shift(l, 0, 34, 1, a); q = pth(T([(0,0,1),(-w*.62,-L*.35),(-w*.42,-L*.72),(0,-L,1),(w*.42,-L*.72),(w*.62,-L*.35)])); g = T([(0,0),(0,-L)]); P.grad(topath(q), tuple(g[0]), tuple(g[1]), ['#fff6da','#ffd46a','#ff9a3c']); P.vol(topath(q), 8, .5, .35); P.outline(q, 2.6, (.36,.16,.04), .95)
    P.ink([(-34,40),(0,46),(34,40)], 5, hexc('#ffb040')[:3], .9, (.3,.3)); glow(P, 0, 8, 22, '#fffbe6', .9); spark(P, 0, -8, 15)
@ic('evp')
def _(P):
    glow(P, 0, 0, 58, '#ff8ad0', .4); q = np.array([(math.sin(i*math.pi/5)*(48 if i%2==0 else 22), -math.cos(i*math.pi/5)*(48 if i%2==0 else 22)+3) for i in range(10)]); q = pth([(*p,) for p in q.tolist()], True, 8); P.grad(topath(q), (-20,-46), (20,44), ['#fff0b8','#ffcf4a','#f08a2a']); P.vol(topath(q), 11, .6, .5); P.outline(q, 3.2, (.40,.16,.06), .96); spark(P, -12, -16, 13)
# ------- mồi -------
@ic('fo_rau')
def _(P):
    for x,L,w,a,c in ((-6,62,24,-.75,'#58b43c'),(8,64,24,.72,'#4aa436'),(-4,76,28,-.28,'#76cc4c'),(8,78,28,.24,'#8ada58')): leaf(P, x, 40, L, w, a, c)
    shp(P, [(-15,30),(15,29),(17,42),(-15,43)], '#e8c27a','#a8743a', r=4, w=2.6)
def bowl(P, c, grain, big=5.5, n=60, seed=3):
    rng = np.random.RandomState(seed); shp(P, [(-46,6,1),(46,6,1),(38,32),(18,46),(-18,46),(-38,32)], lt(c,.35), dk(c,.4), r=12, w=3.0); P.clip(topath(np.array([(-52,-60),(52,-60),(52,9),(-52,9)], float)))
    for i in range(n):
        t = rng.rand(); y = 10-38*t; x = (rng.rand()-.5)*2*42*(1-t*.86); r_ = big*(.75+.5*rng.rand()); q = ov(x,y,r_*1.15,r_*.8,rng.rand()*3); k = rng.rand()*.5; P.grad(topath(q), (x,y-r_), (x,y+r_), [lt(grain,.35+k*.3),grain,dk(grain,.35)]); P.outline(q, 1.3, dk(grain,.75)[:3], .8)
    P.unclip(); P.ink([(-46,7),(0,12),(46,7)], 4.5, lt(c,.4)[:3], 1, (0,0)); P.ink([(-47,5),(47,5)], 2.6, OL, .95, (.03,.03)); P.ink([(-30,24),(0,31),(30,24)], 2.4, lt(c,.55)[:3], .6, (.3,.3))
@ic('fo_cam')
def _(P): bowl(P, '#8a5a34', '#b0703a')
@ic('fo_coc')
def _(P): glow(P,0,-14,44,'#ffe27a',.4); bowl(P, '#5a7aa8', '#f2cf56', 6, 54, 8); spark(P, 16, -30, 11)
def worms(P, c, seed, gl=None):
    if gl: glow(P, 0, 0, 54, gl, .4)
    rng = np.random.RandomState(seed)
    for i in range(6):
        y0 = -30+i*12; a = (rng.rand()-.5)*.5; pts = [(-44+k*17.6, y0+math.sin(k*1.35+i*1.7)*11+a*k*6) for k in range(6)]; P.ink(pts, 12.5, OL, .97, (.12,.12), n=60); P.ink(pts, 8.2, c, 1, (.12,.12), n=60) if not isinstance(c,str) else P.ink(pts, 8.2, hexc(c)[:3], 1, (.12,.12), n=60)
        s = np.array(spl(pts))+np.array([0,-1.8]); P.ink(s, 2.4, lt(c,.6)[:3], .85, (.2,.2), raw=True, n=60)
        for k in np.linspace(.12,.88,9): j = int(k*(len(s)-1)); P.ink([(s[j][0]-1,s[j][1]-1.5),(s[j][0]+1,s[j][1]+5.5)], 1.3, dk(c,.5)[:3], .55, (.2,.2))
@ic('fo_trun')
def _(P): worms(P, '#e2566c', 2)
@ic('fo_huyet')
def _(P): worms(P, '#c0203f', 5, '#ff2a4a'); spark(P, 28, -30, 10, (1,.7,.7))
def shrimp(P, c, gl=None):
    if gl: glow(P, 0, 0, 56, gl, .42)
    for a in (0,1,2): P.ink([(-26,-16),(-44+a*4,-38-a*3),(-52+a*14,-52+a*2)], 2.2, dk(c,.4)[:3], .9, (0,.7))
    seg = resamp(spl([(-30,-8),(-8,-30),(22,-28),(42,-4),(36,26),(12,38)]), 9); N = normals(seg); wd = [17,20,20,18,16,13.5,11,8.5,7]
    for x,y in ((-14,4),(-2,8),(8,10),(18,12)): P.ink([(x,y-14),(x-4,y+6),(x-10,y+14)], 3.0, dk(c,.3)[:3], .95, (0,.6))
    q = pth([(12,34,1),(-4,30),(-14,40,1),(-2,43),(-8,54,1),(8,49),(18,44,1)]); P.grad(topath(q), (12,34), (-10,50), [c, lt(c,.4)]); P.outline(q, 2.4, OL, .95)
    for i in reversed(range(9)):
        x,y = seg[i]; a = math.atan2(*(normals(seg)[i][::-1])); q = ov(x,y,wd[i]*.86,wd[i]*.62,a+math.pi/2*0,30); p = topath(q); P.grad(p, (x-8,y-14), (x+8,y+14), [lt(c,.62), c, dk(c,.35)]); P.outline(q, 2.3, OL, .95)
    q = pth([(-46,-6,1),(-34,-22),(-14,-24),(-8,-8),(-18,6),(-34,4)]); P.grad(topath(q), (-30,-24), (-24,8), [lt(c,.6), c, dk(c,.3)]); P.vol(topath(q), 7, .4, .4); P.outline(q, 2.6, OL, .96); P.fill(topath(ov(-30,-10,3.8,4)), OL); P.light(topath(ov(-31.4,-11.6,1.3,1.3)), 1, .2)
@ic('fo_tom')
def _(P): shrimp(P, '#ff8c56')
@ic('fo_ltom')
def _(P): shrimp(P, '#ff6aa8', '#ff8ac8'); spark(P, 34, -38, 11)
@ic('fo_lthao')
def _(P):
    glow(P, 0, -4, 58, '#4affa8', .4)
    for x,L,w,a,c in ((-4,56,20,-1.0,'#1f9e68'),(6,56,20,1.0,'#1c9462'),(-3,70,22,-.5,'#34c484'),(5,70,22,.5,'#2cb87a'),(1,82,25,0,'#5ceaa4')): leaf(P, x, 42, L, w, a, c)
    for x,y in ((-26,-22),(28,-18),(2,-40)): sph(P, x, y, 5.5, '#d8fff0', 1.6)
    spark(P, 2, -40, 12)
def tuy(P, c):
    glow(P, 0, 0, 56, c, .5); q = shp(P, [(0,-50,1),(20,-20),(32,12),(20,38),(0,46),(-20,38),(-32,12),(-20,-20)], lt(c,.75), dk(c,.35), r=16, w=3.2); P.clip(topath(q)); P.ink([(-14,-10),(-20,12),(-10,32)], 7, (1,1,1), .75, (.3,.5), blur=1); P.ink([(8,4),(16,18),(8,32)], 5, lt(c,.6)[:3], .5, (.3,.3), blur=1.5); P.unclip(); spark(P, 14, -24, 11)
@ic('fo_dtuy')
def _(P): tuy(P, '#ff8428')
@ic('fo_ntuy')
def _(P): tuy(P, '#5cd4ff')
def meat(P, c, bone='#f4ead6', gl=None, scale=False):
    if gl: glow(P, 0, 0, 58, gl, .42)
    P.ink([(18,16),(44,40)], 17, OL, .97, (0,0)); P.ink([(18,16),(43,39)], 11, hexc(bone)[:3], 1, (0,0))
    for x,y in ((48,34),(39,45)): sph(P, x, y, 8, bone, 2.4, hl=.4)
    q = shp(P, [(-42,-22),(-22,-44),(6,-42),(28,-22),(32,4),(20,24),(-4,30),(-30,20),(-46,0)], lt(c,.35), dk(c,.42), r=16, w=3.2); P.clip(topath(q)); P.fill(topath(pth([(-30,-14),(-14,-30),(6,-28),(16,-12),(8,6),(-12,12),(-28,4)])), lt(c,.55), a=.55)
    if scale:
        for j in range(4):
            for i in range(5): P.ink([(-40+i*16+(j&1)*8-7,-34+j*15),(-40+i*16+(j&1)*8,-26+j*15),(-40+i*16+(j&1)*8+7,-34+j*15)], 2.0, dk(c,.55)[:3], .65, (.2,.2))
    P.ink([(-26,-10),(-12,-22),(6,-20)], 4.5, (1,1,1), .55, (.3,.4), blur=.8); P.unclip()
@ic('fo_ynhuc')
def _(P): meat(P, '#a452dc', gl='#b060ff')
@ic('fo_giao')
def _(P): meat(P, '#1fae9c', gl='#30ffe0', scale=True)
@ic('fo_lanh')
def _(P): meat(P, '#6e54e0', '#e4dcff', '#8a70ff', True); spark(P, -30, -36, 12)
@ic('fo_cnhuc')
def _(P): meat(P, '#ff9a5c', '#fff6dc', '#ffd070', True); spark(P, -30, -36, 14); spark(P, 26, -30, 9)
def lotus(P, c, cy=30, k=1.0, heart='#ffe08a'):
    for a,L,w in ((-1.35,40,18),(1.35,40,18),(-.95,50,22),(.95,50,22),(-.48,58,25),(.48,58,25),(0,62,27)):
        T = lambda l: shift(l, 0, cy, k, a); q = pth(T([(0,0,1),(-w*.60,-L*.38),(-w*.44,-L*.74),(0,-L,1),(w*.44,-L*.74),(w*.60,-L*.38)])); g = T([(0,0),(0,-L)]); P.grad(topath(q), tuple(g[0]), tuple(g[1]), [lt(c,.86), lt(c,.35), c]); P.vol(topath(q), 7, .4, .35); P.outline(q, 2.5, dk(c,.72)[:3], .95)
@ic('fo_hlien')
def _(P): glow(P, 0, 0, 60, '#5a7aff', .5); lotus(P, '#4f6cf0', 36, 1.0); spark(P, 0, -18, 13)
@ic('fo_tlo')
def _(P):
    glow(P, 6, -10, 50, '#ffffff', .45); leaf(P, -46, 40, 92, 44, 1.02, '#3aa86a', 3.0); tuyq = pth([(8,-46,1),(22,-22),(26,-4),(16,12),(2,13),(-9,0),(-7,-20)]); p = topath(tuyq); P.grad(p, (0,-40), (14,14), [(1,1,1,.95),(.78,.94,1,.85),(.45,.75,.95,.92)]); P.clip(p); P.ink([(0,-20),(-2,-4),(6,6)], 5, (1,1,1), .95, (.3,.4), blur=.6); P.unclip(); P.outline(tuyq, 3.0, (.10,.22,.34), .95); spark(P, 16, -26, 14)
@ic('fo_bdao')
def _(P):
    glow(P, 0, 4, 58, '#ff9fc0', .4); leaf(P, 4, -26, 40, 20, 1.15, '#4cba58'); leaf(P, -4, -26, 36, 18, -1.15, '#3da64a'); q = shp(P, [(0,-34,1),(20,-34),(42,-14),(42,14),(24,36),(2,50,1),(-22,36),(-42,14),(-42,-14),(-20,-34)], '#ffe2c4','#f2507a', ((-20,-30),(24,44)), 18, 3.2, mid='#ff94ac'); P.clip(topath(q)); P.ink([(1,-32),(-9,-4),(2,46)], 4.0, hexc('#c8305a')[:3], .75, (.05,.5)); P.ink([(-28,-12),(-32,6),(-24,22)], 7, (1,1,1), .6, (.35,.5), blur=1.6); P.unclip()
@ic('fo_lqua')
def _(P):
    glow(P, 0, 4, 58, '#ffc83a', .45)
    for a,L in ((-.9,34),(.9,34),(-.4,42),(.4,42),(0,46)): leaf(P, 0, -22, L*.72, 13, a, '#6cc84a', 2.2, False)
    q = shp(P, [(0,-34),(28,-24),(40,6),(28,36),(0,48),(-28,36),(-40,6),(-28,-24)], '#ffe88a','#f08a1a', ((-20,-30),(20,46)), 18, 3.2)
    for j,(y,xs) in enumerate(((-16,(-14,14)),(4,(-28,0,28)),(24,(-14,14)))):
        for x in xs: k = pth([(x-9,y+7,1),(x,y-9,1),(x+9,y+7,1),(x,y+11)]); P.grad(topath(k), (x,y-9), (x,y+10), ['#ffb02a','#ffe07a','#fff2b0']); P.outline(k, 1.8, (.50,.20,.02), .85)
    P.light(topath(ov(-20,-14,7,12,.5)), .5, 2)
@ic('fo_dtin')
def _(P):
    glow(P, 0, 0, 62, '#c8a0ff', .6)
    for i in range(4): crystal(P, math.sin(i*math.pi/2)*20, -math.cos(i*math.pi/2)*20, .56, i*math.pi/2, '#b888ff')
    sph(P, 0, 0, 12, '#fff4ff', 2.4); spark(P, 0, 0, 26); spark(P, 32, -32, 9); spark(P, -34, 28, 8)
@ic('fo_tohq')
def _(P):
    glow(P, 0, 4, 58, '#a030e0', .5); P.ink([(0,-26),(4,-42),(14,-50)], 6, OL, .95, (0,.2)); P.ink([(0,-26),(4,-42),(13,-49)], 3, hexc('#7a5230')[:3], 1, (0,.2)); leaf(P, 6, -40, 32, 16, 1.5, '#5aa040', 2.2); sph(P, 0, 10, 38, '#7a1fc0', 3.2); P.clip(topath(ov(0,10,36,36)))
    for a in range(6): P.ink([(math.cos(a*1.05)*8,10+math.sin(a*1.05)*8),(math.cos(a*1.05+.35)*22,10+math.sin(a*1.05+.35)*22),(math.cos(a*1.05+.2)*36,10+math.sin(a*1.05+.2)*36)], 3.0, hexc('#ff4a78')[:3], .8, (.1,.6))
    P.unclip(); spark(P, -14, -8, 12, (1,.85,1))
@ic('fo_hdon')
def _(P):
    glow(P, 0, 0, 62, '#cfe4ff', .5)
    for k in range(5):
        a0 = k*1.257; pts = [(math.cos(a0+t*2.9)*(5+t*46), math.sin(a0+t*2.9)*(5+t*46)*.86) for t in np.linspace(0,1,14)]; P.ink(pts, 15, hexc(('#7ac8ff','#ffc0ec','#fff0b0','#b0a0ff','#9cf0d8')[k])[:3], .75, (.1,.8), blur=2.2); P.ink(pts, 4.5, (1,1,1), .85, (.1,.8), blur=.7)
    glow(P, 0, 0, 24, '#ffffff', 1.0); spark(P, 0, 0, 20)
@ic('fo_btu')
def _(P):
    glow(P, 0, 4, 62, '#ffe9a0', .6); leaf(P, 0, -28, 34, 17, .9, '#7cd070', 2.2); leaf(P, 0, -28, 34, 17, -.9, '#68c060', 2.2); q = shp(P, [(0,-34),(13,-22),(20,-2),(34,16),(28,40),(0,49),(-28,40),(-34,16),(-20,-2),(-13,-22)], '#fffdf0','#ffc65a', ((-14,-30),(18,48)), 16, 3.2, mid='#ffeeb4'); P.ink([(-10,14),(-4,18)], 2.6, (.48,.28,.10), .85); P.ink([(5,18),(11,14)], 2.6, (.48,.28,.10), .85); P.ink([(-6,28),(0,31),(7,28)], 2.2, (.48,.28,.10), .8); P.light(topath(ov(-18,8,6,12,.5)), .7, 1.6); spark(P, 26, -20, 13)

# ------- đan dược, thuốc -------
def nap(P, c, y=-34, w=15, h=12): shp(P, [(-w,y-h*.4),(-w*.7,y-h),(w*.7,y-h),(w,y-h*.4),(w*.9,y+h*.5),(-w*.9,y+h*.5)], lt(c,.5), dk(c,.4), r=5, w=2.6)
def binh(P, c, nhan='#fff2cf', gl=None):
    """bình ngọc đựng thuốc"""
    glow(P, 0, 4, 58, gl or c, .42); nap(P, '#c0813f'); shp(P, [(-13,-26,1),(13,-26,1),(12,-16),(28,-4),(36,20),(26,42),(8,50),(-8,50),(-26,42),(-36,20),(-28,-4),(-12,-16)], lt(c,.55), dk(c,.38), ((-24,-20),(24,46)), 16, 3.2)
    P.ink([(-14,-20),(0,-17),(14,-20)], 4.5, hexc('#ffe39a')[:3], .95, (0,0)); q = pth([(-17,6),(17,6),(18,34),(-18,34)]); P.grad(topath(q), (0,4), (0,36), [nhan, dk(nhan,.12)]); P.outline(q, 1.8, dk(c,.7)[:3], .8); P.ink([(-27,2),(-30,18),(-24,34)], 5, (1,1,1), .6, (.35,.5), blur=1.0)
def chu_thap(P, x, y, r, c='#e0484a'):
    for a in (0, math.pi/2): T = lambda l: shift(l, x, y, 1, a); P.fill(topath(np.array([p[:2] for p in T([(-r,-r*.34),(r,-r*.34),(r,r*.34),(-r,r*.34)])], float)), c)
def med(i):
    def f(P):
        binh(P, TC[i]); chu_thap(P, 0, 20, 9, '#d8434a')
        if i > 3: spark(P, 26, -26, 12)
        if i > 5: spark(P, -30, -34, 9)
    return f
for i in range(7): IC[f'med{i}'] = med(i)
def vien(P, x, y, r, c, van=None, w=3.2):
    """viên đan bóng, có vân mây"""
    sph(P, x, y, r, c, w); P.clip(topath(ov(x,y,r*.94,r*.94)))
    if van:
        for k in range(3): a0 = k*2.094+.4; pts = [(x+math.cos(a0+t*2.4)*r*(.15+t*.8), y+math.sin(a0+t*2.4)*r*(.15+t*.8)) for t in np.linspace(0,1,10)]; P.ink(pts, r*.15, van if not isinstance(van,str) else hexc(van)[:3], .55, (.1,.8), blur=.5)
    P.light(topath(ov(x-r*.36,y-r*.46,r*.24,r*.14,-.6)), .85, 1); P.unclip()
def dia(P, y=34, c='#4a9a8a', w=46):
    shp(P, [(-w,y-8,1),(w,y-8,1),(w*.7,y+10),(w*.3,y+14),(-w*.3,y+14),(-w*.7,y+10)], lt(c,.5), dk(c,.4), r=8, w=2.8); P.ink([(-w,y-8),(0,y-3),(w,y-8)], 3.4, lt(c,.65)[:3], .95, (0,0))
def tu(i):
    def f(P): c = TC[i]; glow(P, 0, -4, 56, c, .42); dia(P); vien(P, -20, 12, 19, dk(c,.10), lt(c,.7)[:3]); vien(P, 20, 12, 19, dk(c,.16), lt(c,.7)[:3]); vien(P, 0, -14, 23, c, lt(c,.8)[:3]); spark(P, 12, -34, 12)
    return f
def pha(i):
    def f(P):
        c = TC[i]; glow(P, 0, 0, 60, c, .5); vien(P, 0, 2, 40, dk(c,.05), None)
        for pts in ([(-6,-38),(4,-18),(-8,-6),(6,12),(-4,24),(4,42)], [(4,-18),(20,-12),(30,2)], [(-8,-6),(-24,2),(-34,14)], [(6,12),(20,22)]): P.ink(pts, 9, (1,.95,.7), .5, (.2,.6), blur=3, raw=True); P.ink(pts, 3.6, (1,1,1), .98, (.1,.6), raw=True)
        spark(P, 0, 0, 24, (1,.97,.8))
    return f
def lua(P, x, y, s, c=('#fff0a0','#ffa62a','#e8451f'), ol=True):
    """ngọn lửa, gốc ở (x, y)"""
    T = lambda l: shift(l, x, y, s, 0); q = pth(T([(0,0),(-26,-6),(-34,-32),(-24,-56),(-20,-40),(-10,-62),(2,-90,1),(10,-62),(22,-74,1),(24,-50),(35,-34),(28,-8)])); P.grad(topath(q), tuple(T([(0,-88)])[0][:2]), tuple(T([(0,0)])[0][:2]), [c[2], c[1], c[0]], [0,.45,1])
    if ol: P.outline(q, 2.8*max(.7,s), (.38,.09,.03), .92)
    q = pth(T([(0,-2),(-15,-8),(-18,-26),(-8,-38),(0,-58,1),(8,-40),(18,-24),(14,-7)])); P.grad(topath(q), tuple(T([(0,-56)])[0][:2]), tuple(T([(0,0)])[0][:2]), [c[1], c[0], (1,1,.92)])
def the(i):
    def f(P): c = TC[i]; glow(P, 0, 0, 60, '#ff7a3a', .45); lua(P, 0, 50, 1.12); vien(P, 0, 18, 29, c, lt(c,.75)[:3])
    return f
for i in range(7): IC[f'tu{i}'] = tu(i); IC[f'pha{i}'] = pha(i); IC[f'the{i}'] = the(i)
@ic('dan1')
def _(P): glow(P,0,0,60,'#ffd35a',.5); vien(P, 0, 0, 42, '#f0ae2c', '#fff2b8'); spark(P, 24, -32, 14)
@ic('dan2')
def _(P): glow(P,0,0,60,'#ff5a3a',.45); vien(P, 0, 0, 42, '#d8432e', '#ffc09a'); tay(P, 0, 4, .62, '#ffe0c0')
def tay(P, x, y, s, c):
    """nắm đấm"""
    T = lambda l: shift(l, x, y, s, 0); shp(P, T([(-26,8),(-28,-14),(-18,-28),(18,-28),(30,-14),(28,10),(18,26),(-14,26)]), lt(c,.35), dk(c,.32), (tuple(T([(-20,-28)])[0][:2]), tuple(T([(20,28)])[0][:2])), 9*s, 3.0*max(.7,s))
    for k in (-12,2,16): P.ink(T([(k,-27),(k+1,-14),(k-1,-4)]), 2.6*s, dk(c,.62)[:3], .8, (0,.5))
    q = pth(T([(-30,-6),(-10,-8),(8,-4),(10,6),(-6,10),(-28,10)])); P.grad(topath(q), tuple(q[0]), tuple(q[len(q)//2]), [lt(c,.4), dk(c,.15)]); P.outline(q, 2.4*s, OL, .9)
@ic('dan3')
def _(P): glow(P,0,0,60,'#ff8ad8',.45); vien(P, 0, 0, 42, '#c850b8', '#ffd0f4'); P.ink([(-16,-8),(-9,-13),(-2,-8)], 4, (1,1,1), .95); P.ink([(6,-8),(13,-13),(20,-8)], 4, (1,1,1), .95); P.ink([(-14,10),(2,21),(18,10)], 4.4, (1,1,1), .95)
@ic('dan4')
def _(P):
    glow(P,0,0,60,'#ffffff',.4); sph(P, 0, 0, 42, '#4a5a70', 3.2); P.clip(topath(ov(0,0,40,40)))
    for k,c in enumerate(('#ffe08a','#7be08a','#6fc8ff','#ff8a5a','#d8ae78')): a = k*1.2566-1.57; q = pth([(0,0,1),(math.cos(a-.62)*44,math.sin(a-.62)*44),(math.cos(a)*48,math.sin(a)*48),(math.cos(a+.62)*44,math.sin(a+.62)*44)]); P.grad(topath(q), (0,0), (math.cos(a)*42,math.sin(a)*42), [lt(c,.6), c, dk(c,.25)])
    P.light(topath(ov(-14,-20,12,7,-.6)), .7, 1.4); P.unclip(); P.outline(ov(0,0,42,42), 3.2, OL, .96); sph(P, 0, 0, 11, '#fff6e0', 2.2)
def khien(P, x, y, s, c, vien_='#ffe39a'):
    T = lambda l: shift(l, x, y, s, 0); q = pth(T([(0,-50,1),(22,-40),(42,-38,1),(42,-4),(28,28),(0,50,1),(-28,28),(-42,-4),(-42,-38,1),(-22,-40)])); gold(P, q, 3.0*max(.7,s), 8*s); q2 = pth(T([(0,-38,1),(18,-30),(33,-28,1),(33,-3),(22,21),(0,38,1),(-22,21),(-33,-3),(-33,-28,1),(-18,-30)])); P.grad(topath(q2), tuple(T([(-26,-30)])[0][:2]), tuple(T([(24,34)])[0][:2]), [lt(c,.5), c, dk(c,.42)]); P.vol(topath(q2), 10*s, .4, .4); P.outline(q2, 1.8*max(.7,s), OL, .8)
def set_(P, pts, c, w=9):
    q = np.array(pts, float); P.fill(topath(q), c); P.outline(q, 2.6, (.35,.18,.02), .95)
def tia(P, x, y, s, c='#ffe84a'):
    """tia sét"""
    q = np.array([p[:2] for p in shift([(8,-40),(-20,6),(-2,6),(-10,40),(22,-10),(4,-10),(16,-40)], x, y, s, 0)], float); P.grad(topath(q), tuple(q[0]), tuple(q[3]), ['#fffce0', c, dk(c,.25)]); P.outline(q, 2.8*max(.7,s), (.35,.18,.02), .95)
@ic('dan5')
def _(P): glow(P,0,0,60,'#5ab4ff',.45); khien(P, 0, 0, .98, '#3a7ad8'); tia(P, 0, 0, .66)
@ic('dan6')
def _(P):
    glow(P,0,0,60,'#e8f0ff',.4); vien(P, 0, 0, 42, '#6a7a98', '#d8e4ff'); P.ink([(-18,16),(18,-16)], 15, OL, .95, (0,0)); P.ink([(-17,15),(17,-15)], 9, hexc('#fff6e0')[:3], 1, (0,0))
    for x,y in ((-24,12),(-14,23),(24,-12),(14,-23)): sph(P, x, y, 8, '#fff6e0', 2.3, hl=.4)
# ------- thảo dược, khoáng, yêu đan, yêu hồn -------
@ic('thao0')
def _(P):
    glow(P, 0, 0, 54, '#5aff8a', .35)
    for a,L,c in ((-.95,58,'#3f9a3a'),(.95,58,'#3a9038'),(-.5,74,'#57b84a'),(.5,74,'#4fae44'),(0,86,'#74d45e')): leaf(P, 0, 44, L, 17, a, c, 2.4)
    P.ink([(-14,38),(0,42),(14,38)], 7, hexc('#c89a5a')[:3], 1, (.2,.2)); P.ink([(-14,38),(0,42),(14,38)], 2, OL, .7, (.2,.2))
@ic('thao1')
def _(P):
    glow(P, 0, 4, 56, '#ff5a5a', .38)
    for a in (-.7,0,.7): leaf(P, 0, -22, 32, 15, a, '#5ab04a', 2.2, False)
    for pts in ([(-6,20),(-22,36),(-34,52)], [(6,20),(20,38),(36,48)], [(-14,2),(-32,6),(-44,18)], [(14,2),(32,4),(46,12)], [(0,30),(2,44),(-4,54)]): P.ink(pts, 9, OL, .95, (0,.7)); P.ink(pts, 5.4, hexc('#d8604a')[:3], 1, (0,.7))
    shp(P, [(0,-28),(15,-18),(20,2),(13,24),(0,38),(-13,24),(-20,2),(-15,-18)], '#ffb090', '#b8382e', r=11, w=3)
    for y in (-10,2,14): P.ink([(-14,y),(0,y+3),(14,y)], 1.8, hexc('#8a2018')[:3], .6, (.3,.3))
@ic('thao2')
def _(P): glow(P, 0, 0, 60, '#bfe0ff', .5); lotus(P, '#bcd4f4', 38, 1.02, ); sph(P, 0, 12, 9, '#ffe27a', 2.2); spark(P, 2, -18, 12)
@ic('thao3')
def _(P):
    glow(P, 0, 6, 58, '#ffcf3a', .5); P.ink([(0,-16),(4,-34),(16,-46)], 7, OL, .95, (0,.1)); P.ink([(0,-16),(4,-34),(15,-45)], 3.6, hexc('#8a6030')[:3], 1, (0,.1)); leaf(P, 4, -34, 36, 18, -1.3, '#5ab04a'); leaf(P, 8, -38, 34, 17, 1.35, '#4aa040'); vien(P, 0, 14, 35, '#f2b42a', '#fff4b0'); spark(P, 20, -6, 13)
@ic('thao4')
def _(P):
    glow(P, 0, -4, 58, '#ff2a4a', .45); P.ink([(0,10),(-2,32),(4,52)], 6.5, OL, .95, (0,.2)); P.ink([(0,10),(-2,32),(4,51)], 3.4, hexc('#3f8a3a')[:3], 1, (0,.2)); leaf(P, -1, 34, 32, 16, -1.1, '#4aa044'); leaf(P, 1, 38, 30, 15, 1.15, '#3f9440')
    for r,k,c in ((38,8,'#a81830'),(27,7,'#d82a44'),(15,5,'#ff5a68')):
        for i in range(k): a = i*2*math.pi/k+r*.1; T = lambda l: shift(l, 0, -10, 1, a); q = pth(T([(0,0,1),(-r*.42,-r*.5),(-r*.26,-r*.95),(0,-r*1.05),(r*.26,-r*.95),(r*.42,-r*.5)])); P.grad(topath(q), tuple(T([(0,-r)])[0][:2]), (0,-10), [lt(c,.45), c, dk(c,.4)]); P.outline(q, 2.0, dk(c,.75)[:3], .9)
    sph(P, 0, -10, 7, '#ffd35a', 1.8)
@ic('thao5')
def _(P):
    glow(P, 0, 0, 58, '#a060ff', .45); shp(P, [(-10,48),(-8,14),(8,14),(12,48)], '#f0dcc0', '#9a7a5a', r=7, w=2.8)
    for x,y,w,h,c in ((-26,16,24,15,'#8a4ad0'),(28,10,22,14,'#9a58e0'),(0,-10,42,26,'#a868f0')):
        q = shp(P, [(x-w,y+h*.35,1),(x-w*.8,y-h*.5),(x-w*.2,y-h),(x+w*.3,y-h),(x+w*.85,y-h*.4),(x+w,y+h*.35,1),(x+w*.4,y+h*.62),(x-w*.4,y+h*.62)], lt(c,.55), dk(c,.42), ((x-w,y-h),(x+w,y+h)), 11, 3); P.clip(topath(q)); P.ink([(x-w*.9,y+h*.1),(x,y-h*.35),(x+w*.9,y+h*.1)], 3, hexc('#ffe39a')[:3], .75, (.2,.2)); P.ink([(x-w*.6,y-h*.3),(x,y-h*.7),(x+w*.6,y-h*.3)], 2.4, hexc('#ffe39a')[:3], .6, (.2,.2)); P.unclip()
    spark(P, -14, -26, 11)
@ic('thao6')
def _(P):
    glow(P, 0, 0, 62, '#fff0b0', .6); pts = [(-34,48),(-10,34),(12,40),(28,22),(8,6),(-20,4),(-28,-14),(-6,-28),(18,-26),(30,-46)]; P.ink(pts, 11, OL, .95, (.05,.4), n=80); P.ink(pts, 6.4, hexc('#8fd05a')[:3], 1, (.05,.4), n=80); P.ink(pts, 2.4, (1,1,.85), .9, (.1,.4), n=80)
    for x,y,a,L in ((-14,34,-.6,24),(14,40,2.4,22),(26,18,1.2,26),(-6,6,.2,24),(-26,-6,-1.4,26),(-2,-28,-.4,26),(24,-34,1.5,24)): leaf(P, x, y, L, 14, a, '#e8d45a', 2.0, False)
    for x,y in ((6,24),(-14,-14),(14,-14)): sph(P, x, y, 7, '#fff2b0', 1.8)
    spark(P, 28, -46, 14)
KC = ['#4a4e5a','#c8743a','#d8e4f0','#ffc62a','#38c896','#a45cff','#fff4cc']
def khoang(i):
    def f(P):
        c = KC[i]; glow(P, 0, 2, 56, c if i else '#8a94a8', .32); da = '#6a6470' if i != 0 else '#565a66'
        facet(P, [([(-46,20),(-34,-14),(-12,2),(-18,40)], dk(da,.05)), ([(-34,-14),(-6,-36),(10,-10),(-12,2)], lt(da,.35)), ([(-6,-36),(28,-26),(36,2),(10,-10)], lt(da,.18)), ([(10,-10),(36,2),(46,28),(16,18)], dk(da,.12)), ([(-12,2),(10,-10),(16,18),(-18,40)], lt(da,.08)), ([(-18,40),(16,18),(46,28),(20,46)], dk(da,.42))], 3.2, [(-46,20),(-34,-14),(-6,-36),(28,-26),(36,2),(46,28),(20,46),(-18,40)], 1.2)
        for x,y,s,r in ((-18,-8,.40,-.5),(14,-20,.44,.35),(4,14,.50,.05),(-30,20,.30,-.8),(30,12,.34,.8)): crystal(P, x, y, s, r, c if i else '#8f9ab0')
        spark(P, 14, -34, 11); spark(P, -22, 0, 8)
    return f
for i in range(7): IC[f'khoang{i}'] = khoang(i)
def yd(i):
    def f(P):
        c = TC[i]; glow(P, 0, 0, 62, c, .55); sph(P, 0, 0, 38, dk(c,.12), 3.2); P.clip(topath(ov(0,0,36,36))); P.rgrad(topath(ov(0,0,30,30)), (0,0), 30, [(1,1,.9,.95), (*lt(c,.5)[:3],.75), (*c[:3],0) if not isinstance(c,str) else (*hexc(c)[:3],0)], [0,.45,1]); q = pth([(0,-26,1),(8,0),(0,26,1),(-8,0)]); P.fill(topath(q), (.10,.04,.12)); P.light(topath(ov(-14,-18,9,5,-.6)), .9, 1); P.unclip()
        for k in range(5): a = k*1.2566+.3; pts = [(math.cos(a+t*.9)*(40+t*14), math.sin(a+t*.9)*(40+t*14)) for t in np.linspace(0,1,8)]; P.ink(pts, 5, lt(c,.35)[:3], .8, (.1,.8), blur=.8)
    return f
def hon(i):
    def f(P):
        c = TC[i]; glow(P, 0, 4, 60, c, .5); q = pth([(0,48),(-26,40),(-36,14),(-24,-10),(-20,-30),(-6,-22),(4,-52,1),(18,-28),(24,-12),(36,14),(26,40)]); p = topath(q); P.grad(p, (0,-50), (0,48), [lt(c,.85), lt(c,.25), dk(c,.30)]); P.vol(p, 14, .45, .35); P.outline(q, 3.0, OL, .92); q2 = pth([(0,42),(-16,34),(-20,14),(-8,-2),(2,-26,1),(12,-2),(20,16),(16,34)]); P.grad(topath(q2), (0,-26), (0,42), [(1,1,1,.85), (*lt(c,.7)[:3],.55)])
        for x in (-12,12): e = pth([(x-7,12),(x,5),(x+7,12),(x,21)]); P.fill(topath(e), (.10,.05,.14)); P.light(topath(ov(x-2,10,2.2,2.6)), 1, .3)
        P.ink([(-7,29),(0,33),(7,29)], 2.6, (.10,.05,.14), .85); spark(P, 26, -30, 10)
    return f
for i in range(7): IC[f'yd{i}'] = yd(i); IC[f'hon{i}'] = hon(i)

# ------- phù lục, trận đồ, kinh thư -------
def phu(P, c, a=.10):
    """tờ bùa vàng chữ son, viền theo màu c"""
    glow(P, 0, 0, 60, c, .5); T = lambda l: shift(l, 0, 0, 1, a); q = np.array([p[:2] for p in T([(-25,-50),(25,-50),(25,50),(-25,50)])], float); P.grad(topath(q), tuple(q[0]), tuple(q[2]), ['#fff0a8','#f6cf52','#d99a2a']); P.vol(topath(q), 7, .4, .35); P.outline(q, 3.0, (.36,.16,.04), .96)
    q = np.array([p[:2] for p in T([(-19,-44),(19,-44),(19,44),(-19,44)])], float); P.outline(q, 2.2, dk(c,.15)[:3], .95, lo=1); R = '#c8201c'
    for pts in ([(-10,-34),(0,-38),(10,-34)], [(0,-38),(0,-26)]): P.ink(T(pts), 3.4, hexc(R)[:3], .95, (.1,.2))
    for pts in ([(-11,24),(0,20),(11,24)], [(-8,32),(8,32)], [(0,20),(0,40)]): P.ink(T(pts), 3.0, hexc(R)[:3], .9, (.1,.3))
    return T
def vong(P, x, y, r, c, w=4): P.outline(ov(x,y,r,r), w+2.4, OL, .85, lo=1); P.outline(ov(x,y,r,r), w, c, 1, lo=1)
@ic('bf_sach')
def _(P): phu(P, '#1fa8c8'); q = pth(shift([(0,-20,1),(13,2),(8,15),(0,18),(-8,15),(-13,2)], 0, 0, 1, .10)); P.grad(topath(q), (-6,-16), (8,16), ['#d8fbff','#4cc8f0','#1a78b8']); P.outline(q, 2.6, OL, .95); P.light(topath(ov(-4,5,2.6,5,.4)), .85, .6)
@ic('bf_exp')
def _(P):
    phu(P, '#8f5bff'); glow(P, 0, 0, 22, '#c8a0ff', .9)
    for k in range(3): a0 = k*2.094; P.ink([(math.cos(a0+t*2.6)*(2+t*17), math.sin(a0+t*2.6)*(2+t*17)) for t in np.linspace(0,1,12)], 7, hexc('#6a34d8')[:3], .95, (.1,.7))
    sph(P, 0, 0, 5, '#ffffff', 1.4)
@ic('bf_xu')
def _(P): phu(P, '#e8a010'); dongxu(P, 0, 1, 16)
def dongxu(P, x, y, r, c='#f4bc3a'):
    q = ov(x,y,r,r,0,50); gold(P, q, 2.6*max(.6,r/30), r*.3); P.outline(ov(x,y,r*.80,r*.80), 1.6*max(.7,r/30), (.45,.25,.05), .7, lo=1); k = r*.27; h = np.array([(x-k,y-k),(x+k,y-k),(x+k,y+k),(x-k,y+k)], float); P.fill(topath(h), (.22,.12,.05)); P.outline(h, 1.8*max(.7,r/30), lt('#e6bb58',.4)[:3], .9, lo=1); P.light(topath(ov(x-r*.42,y-r*.5,r*.26,r*.12,-.7)), .75, .6)
@ic('bf_an')
def _(P): phu(P, '#1f9d55'); khien(P, 0, 0, .42, '#2fae66')
@ic('bf_dao')
def _(P):
    phu(P, '#e8509a')
    for i in range(5): a = i*1.2566; T = lambda l: shift(l, 0, 1, 1, a); q = pth(T([(0,0,1),(-9,-8),(-8,-17),(0,-15,1),(8,-17),(9,-8)])); P.grad(topath(q), tuple(T([(0,-17)])[0][:2]), (0,1), ['#ffe0ee','#ff8ec0','#e0468a']); P.outline(q, 1.8, dk('#e0468a',.6)[:3], .9)
    sph(P, 0, 1, 4.5, '#ffe27a', 1.4)
@ic('bf_bien')
def _(P):
    phu(P, '#b04ae0'); t = np.linspace(-1,1,16)
    for y in np.linspace(-15,15,6): w = math.sin(y*.19)*12; P.ink([(-w,y),(w,y)], 2.6, hexc('#ffd35a')[:3], .95, (0,0)); 
    for sg,c in ((1,'#7a2ae0'),(-1,'#e03a9a')): P.ink([(sg*math.sin(k*3.4)*12, k*19) for k in t], 6, OL, .9, (0,0)); P.ink([(sg*math.sin(k*3.4)*12, k*19) for k in t], 3.6, hexc(c)[:3], 1, (0,0))
def tran(P, c):
    """trận đồ: đĩa đá khắc vòng sáng, tám quẻ"""
    glow(P, 0, 0, 62, c, .55); q = ov(0,0,50,50,0,8); q = np.array([(math.cos(k*math.pi/4+math.pi/8)*52, math.sin(k*math.pi/4+math.pi/8)*52) for k in range(8)]); P.grad(topath(q), (-34,-40), (34,42), ['#5a6a80','#2c3650','#141a2c']); P.vol(topath(q), 9, .5, .45); P.outline(q, 3.4, (.75,.58,.26), .98, lo=1)
    for k in range(8):
        a = k*math.pi/4; T = lambda l: shift(l, 0, 0, 1, a)
        for j in range(3):
            y = -45+j*4.2
            if (k*5+3 >> j) & 1: P.ink(T([(-8,y),(8,y)]), 2.6, lt(c,.55)[:3], .95, (0,0))
            else: P.ink(T([(-8,y),(-1.6,y)]), 2.6, lt(c,.55)[:3], .95, (0,0)); P.ink(T([(1.6,y),(8,y)]), 2.6, lt(c,.55)[:3], .95, (0,0))
    P.rgrad(topath(ov(0,0,30,30)), (0,0), 30, [(*lt(c,.5)[:3],.85),(*mix(c,c,0)[:3],.55),(*dk(c,.5)[:3],.75)], [0,.5,1]); vong(P, 0, 0, 30, lt(c,.6)[:3], 2.6)
@ic('tr_linh')
def _(P):
    tran(P, '#8fb4ff')
    for k in range(3): a0 = k*2.094; P.ink([(math.cos(a0+t*2.8)*(2+t*24), math.sin(a0+t*2.8)*(2+t*24)) for t in np.linspace(0,1,12)], 7, (1,1,1), .9, (.1,.7))
@ic('tr_tai')
def _(P): tran(P, '#ffd84a'); dongxu(P, 0, 0, 20)
@ic('tr_duong')
def _(P): tran(P, '#ff9fc8'); trung(P, 0, 1, .46, '#ffd0e4', '#ff7ab4')
def trung(P, x, y, s, c0, c1, dom=True):
    T = lambda l: shift(l, x, y, s, 0); q = pth(T([(0,-48),(24,-26),(34,8),(24,36),(0,46),(-24,36),(-34,8),(-24,-26)])); p = topath(q); P.rgrad(p, tuple(T([(-12,-18)])[0][:2]), 70*s, [lt(c0,.75), c0, c1, dk(c1,.45)], [0,.3,.72,1]); P.vol(p, 14*s, .35, .4)
    if dom:
        P.clip(p)
        for a,b,r in ((-16,4,7),(10,-14,6),(14,18,8),(-6,30,6),(-22,-14,4)): z = T([(a,b)])[0]; P.fill(topath(ov(z[0],z[1],r*s,r*s*.85)), dk(c1,.1), a=.75)
        P.unclip()
    P.light(topath(ov(*T([(-13,-22)])[0][:2],8*s,12*s,.5)), .75, 1.4*s); P.outline(q, 3.2*max(.62,s), OL, .96)
@ic('tr_chien')
def _(P): tran(P, '#ff7a5a'); kiem(P, 0, 0, .50, .78, '#e8f0ff'); kiem(P, 0, 0, .50, -.78, '#e8f0ff')
def kiem(P, x, y, s, a, c='#e4eefc', chuoi='#a83a2a', ngoc=None):
    """kiếm, mũi hướng lên khi a = 0, tâm ở giữa thân"""
    T = lambda l: shift(l, x, y, s, a); m = max(.62, s); q = np.array([p[:2] for p in T([(-7,22),(-7.5,-34),(0,-54),(7.5,-34),(7,22)])], float); L = np.array([p[:2] for p in T([(-7,22),(-7.5,-34),(0,-54),(0,22)])], float); P.fill(topath(q), dk(c,.18)); P.fill(topath(L), lt(c,.6)); P.outline(q, 3.0*m, OL, .97); P.ink(T([(0,-46),(0,20)]), 1.6*m, dk(c,.5)[:3], .6, (.2,0))
    q = pth(T([(-20,22),(-12,18),(0,20),(12,18),(20,22),(13,29),(0,27),(-13,29)])); gold(P, q, 2.4*m, 4*s); P.ink(T([(0,28),(0,46)]), 9*s+2.4*m, OL, .96, (0,0)); P.ink(T([(0,28),(0,46)]), 8*s, hexc(chuoi)[:3], 1, (0,0)); q = ov(*T([(0,49)])[0][:2],6*s,6*s); gold(P, q, 2.2*m, 3*s)
    if ngoc: z = T([(0,24)])[0]; sph(P, z[0], z[1], 5.5*s, ngoc, 1.4*m)
@ic('tr_mach')
def _(P): tran(P, '#d8ae78'); nui(P, 0, 3, .48)
def nui(P, x, y, s, c='#9a7a52'):
    T = lambda l: [tuple(p[:2]) for p in shift(l, x, y, s, 0)]; facet(P, [(T([(-46,34),(-14,-18),(-4,0),(-10,34)]), lt(c,.35)), (T([(-14,-18),(6,12),(2,34),(-10,34),(-4,0)]), dk(c,.15)), (T([(-8,34),(18,-42),(26,-8),(16,34)]), lt(c,.5)), (T([(18,-42),(48,34),(16,34),(26,-8)]), dk(c,.28))], 3.0*max(.62,s), T([(-46,34),(-14,-18),(0,4),(18,-42),(48,34)]), 1.0); P.fill(topath(np.array(T([(18,-42),(8,-18),(15,-22),(21,-14),(25,-22),(29,-16)]), float)), (1,1,1), a=.95)
@ic('tr_duoc')
def _(P): tran(P, '#8fe08a'); [leaf(P, 0, 20, L, 13, a, c, 2.0) for a,L,c in ((-.85,28,'#4fa84a'),(.85,28,'#46a044'),(0,40,'#7ada62'))]
def sachk(P, c, c2='#ffe39a'):
    """quyển kinh, bìa màu c; trả về vị trí tâm bìa"""
    glow(P, 0, 0, 60, c, .42); T = lambda l: shift(l, 0, 0, 1, .12); q = np.array([p[:2] for p in T([(-30,-44),(34,-44),(34,48),(-30,48)])], float); P.fill(topath(q), '#f2e4c0'); P.outline(q, 3.0, OL, .97)
    for k in range(4): P.ink(T([(35-k*.4,-38+k*3),(31,46)]), 1, (.55,.42,.25), .5, (0,0)); P.ink(T([(-26,44.5-k*1.6),(33,44.5-k*1.6)]), .9, (.55,.42,.25), .5, (0,0))
    q = np.array([p[:2] for p in T([(-36,-48),(28,-48),(28,42),(-36,42)])], float); P.grad(topath(q), tuple(q[0]), tuple(q[2]), [lt(c,.42), c, dk(c,.42)]); P.vol(topath(q), 8, .45, .4); P.outline(q, 3.2, OL, .97); q = np.array([p[:2] for p in T([(-22,-42),(22,-42),(22,36),(-22,36)])], float); P.outline(q, 2.2, hexc(c2)[:3], .95, lo=1)
    for y in (-36,-14,8,30): P.ink(T([(-36,y),(-27,y)]), 3.0, hexc(c2)[:3], .95, (0,0))
    P.ink(T([(-27,-48),(-27,42)]), 1.6, dk(c,.6)[:3], .7, (0,0)); z = T([(0,-3)])[0]; return z[0], z[1]
def kf(c, ve):
    def f(P): x,y = sachk(P, c); ve(P, x, y)
    return f
def giot(P, x, y, s, c='#7ae0ff'): q = pth(shift([(0,-40,1),(24,2),(16,30),(0,38),(-16,30),(-24,2)], x, y, s, 0)); P.grad(topath(q), (x-14*s,y-34*s), (x+16*s,y+36*s), [lt(c,.8), c, dk(c,.4)]); P.outline(q, 3.0*max(.62,s), OL, .96); P.light(topath(ov(x-9*s,y+8*s,5*s,10*s,.4)), .85, 1*s)
def tim(P, x, y, s, c='#ff5a7a'): q = pth(shift([(0,34,1),(-34,2),(-34,-20),(-18,-32),(0,-18,1),(18,-32),(34,-20),(34,2)], x, y, s, 0)); P.grad(topath(q), (x-20*s,y-30*s), (x+20*s,y+32*s), [lt(c,.55), c, dk(c,.42)]); P.vol(topath(q), 11*s, .45, .4); P.outline(q, 3.2*max(.62,s), OL, .96); P.light(topath(ov(x-17*s,y-16*s,7*s,5*s,-.6)), .85, 1*s)
def saom(P, x, y, r, c=('#fff0b8','#ffcf4a','#f08a2a')): q = np.array([(x+math.sin(i*math.pi/5)*(r if i%2==0 else r*.46), y-math.cos(i*math.pi/5)*(r if i%2==0 else r*.46)) for i in range(10)]); q = pth([(*p,) for p in q.tolist()], True, 8); P.grad(topath(q), (x-r*.4,y-r), (x+r*.4,y+r), list(c)); P.vol(topath(q), r*.22, .6, .5); P.outline(q, 3.2*max(.62,r/48), (.40,.16,.06), .96)
IC['kf_ngu'] = kf('#2a78c8', lambda P,x,y: giot(P,x,y,.62)); IC['kf_tam'] = kf('#3a9a72', lambda P,x,y: [leaf(P,x,y+22,L,15,a,c,2.2) for a,L,c in ((-.8,34,'#8ad86a'),(.8,34,'#78cc5c'),(0,46,'#aaf08a'))]); IC['kf_bao'] = kf('#b8862a', lambda P,x,y: dongxu(P,x,y,21)); IC['kf_thon'] = kf('#5a3a9a', lambda P,x,y: xoay(P,x,y,.52,'#c89aff')); IC['kf_hoan'] = kf('#c8407a', lambda P,x,y: tim(P,x,y,.60)); IC['kf_kiem'] = kf('#8a2f2a', lambda P,x,y: kiem(P,x,y,.56,.5)); IC['kf_bat'] = kf('#3a5a8a', lambda P,x,y: khien(P,x,y,.50,'#5a9ae0')); IC['kf_hon'] = kf('#3a2a58', lambda P,x,y: xoay(P,x,y,.56,'#ffc0ec')); IC['kf_to'] = kf('#6a4a1a', lambda P,x,y: (sph(P,x,y,19,'#ffb638',2.6), saom(P,x,y,12))); IC['kf_tien'] = kf('#d8c48a', lambda P,x,y: (glow(P,x,y,28,'#ffffff',.9), saom(P,x,y,24)))
def xoay(P, x, y, s, c):
    P.rgrad(topath(ov(x,y,44*s,44*s)), (x,y), 44*s, [(.05,.02,.12,1), (*dk(c,.6)[:3],1), (*dk(c,.75)[:3],1)], [0,.6,1])
    for k in range(4): a0 = k*1.571; pts = [(x+math.cos(a0+t*2.9)*(4+t*40)*s, y+math.sin(a0+t*2.9)*(4+t*40)*s) for t in np.linspace(0,1,14)]; P.ink(pts, 11*s, lt(c,.1)[:3], .9, (.1,.8), blur=1.2*s); P.ink(pts, 4*s, (1,1,1), .85, (.1,.8))
    glow(P, x, y, 14*s, '#ffffff', 1.0); P.outline(ov(x,y,44*s,44*s), 3.0*max(.62,s), OL, .95)
# ------- y phục -------
@ic('of_no')
def _(P):
    glow(P, 0, 0, 56, '#ff7ab4', .4); c = '#ff6aa6'
    for sg in (-1,1):
        q = pth([(sg*2,6),(sg*10,28),(sg*22,48),(sg*34,40,1),(sg*24,24),(sg*12,4)]); P.grad(topath(q), (0,6), (sg*30,46), [c, dk(c,.35)]); P.outline(q, 2.8, OL, .95); q = pth([(sg*4,-4),(sg*22,-32),(sg*46,-34),(sg*52,-8),(sg*44,18),(sg*22,14)]); P.grad(topath(q), (sg*10,-32), (sg*40,18), [lt(c,.5), c, dk(c,.35)]); P.vol(topath(q), 11, .4, .4); P.outline(q, 3.2, OL, .96); P.ink([(sg*8,-4),(sg*24,-14),(sg*38,-12)], 2.4, dk(c,.55)[:3], .7, (0,.7)); P.ink([(sg*8,4),(sg*22,4),(sg*34,8)], 2.0, dk(c,.55)[:3], .6, (0,.7))
    q = pth([(-10,-12),(10,-12),(12,2),(9,14),(-9,14),(-12,2)]); P.grad(topath(q), (-8,-12), (8,14), [lt(c,.55), c, dk(c,.3)]); P.vol(topath(q), 6, .4, .4); P.outline(q, 3.0, OL, .96)
@ic('of_non')
def _(P):
    glow(P, 0, 4, 56, '#ffe08a', .35); q = pth([(0,-36,1),(26,-6),(54,28),(38,38),(0,42),(-38,38),(-54,28),(-26,-6)]); P.grad(topath(q), (-20,-30), (24,42), ['#fff6d0','#ecd084','#b08a40']); P.clip(topath(q))
    for k in range(-6,7): P.ink([(0,-36),(k*9,42)], 1.4, hexc('#8a6a2c')[:3], .5, (0,0))
    for y,w in ((-14,14),(4,30),(22,48)): P.ink([(-w,y+4),(0,y+9),(w,y+4)], 1.8, hexc('#8a6a2c')[:3], .6, (0,0))
    P.unclip(); P.vol(topath(q), 12, .4, .35); P.outline(q, 3.2, OL, .96); P.ink([(-34,38),(-24,52),(-6,54)], 2.6, hexc('#d8484a')[:3], .95, (0,.4)); P.ink([(34,38),(24,52),(6,54)], 2.6, hexc('#d8484a')[:3], .95, (0,.4))
@ic('of_kinh')
def _(P):
    glow(P, 0, 0, 54, '#9adfff', .3); P.ink([(-52,-10),(-44,-4)], 7, OL, .95, (0,0)); P.ink([(52,-10),(44,-4)], 7, OL, .95, (0,0)); P.ink([(-10,-4),(0,-10),(10,-4)], 8, OL, .95, (0,0)); P.ink([(-10,-4),(0,-10),(10,-4)], 4, hexc('#ffd86a')[:3], 1, (0,0))
    for x in (-26,26): q = ov(x,2,20,20); P.grad(topath(q), (x-14,-16), (x+14,22), [(.85,.97,1,.75),(.35,.65,.85,.65),(.15,.3,.5,.75)]); P.ink([(x-10,-4),(x-2,-12)], 4, (1,1,1), .9); vong(P, x, 2, 21, '#ffd86a', 4.6)
@ic('of_hoa')
def _(P):
    glow(P, 0, 0, 58, '#ffb0d0', .35); P.outline(ov(0,4,40,34), 9, OL, .9, lo=1); P.outline(ov(0,4,40,34), 5.5, hexc('#5aa84a')[:3], 1, lo=1)
    for k in range(10): a = k*.628+.3; leaf(P, math.cos(a)*40, 4+math.sin(a)*34, 16, 9, a+1.2, '#6cc05a', 1.6, False)
    for k,c in enumerate(('#ff8ab4','#ffe07a','#ffffff','#b48cff','#ff7a6a','#8ad0ff')): a = k*1.047-1.57; hoa5(P, math.cos(a)*40, 4+math.sin(a)*34, 13, c)
def hoa5(P, x, y, r, c, n=5, nh='#ffcf4a'):
    for i in range(n): a = i*2*math.pi/n; T = lambda l: shift(l, x, y, 1, a); q = pth(T([(0,0,1),(-r*.46,-r*.5),(-r*.30,-r*1.02),(r*.30,-r*1.02),(r*.46,-r*.5)])); P.grad(topath(q), tuple(T([(0,-r)])[0][:2]), (x,y), [lt(c,.55), c, dk(c,.25)]); P.outline(q, max(1.3,r*.13), dk(c,.7)[:3], .9)
    sph(P, x, y, r*.30, nh, max(1.0,r*.09), hl=.5)
@ic('of_mien')
def _(P):
    glow(P, 0, 0, 60, '#ffd35a', .45); q = pth([(-44,30,1),(-52,-14,1),(-28,6),(-24,-26,1),(-8,0),(0,-44,1),(8,0),(24,-26,1),(28,6),(52,-14,1),(44,30,1),(0,36)]); gold(P, q, 3.4, 9)
    for x,y,r in ((-52,-16,5),(-24,-29,5.5),(0,-47,6.5),(24,-29,5.5),(52,-16,5)): sph(P, x, y, r, '#ff5a6a', 1.8)
    P.ink([(-43,24),(0,30),(43,24)], 9, dk('#b8862a',.2)[:3], .9, (0,0))
    for x,c in ((-28,'#5ad0ff'),(0,'#ff4a5a'),(28,'#5ad0ff')): sph(P, x, 27+(3 if x == 0 else 0), 5.5, c, 1.6)
@ic('of_kiem')
def _(P): glow(P, 0, 0, 60, '#8ad0ff', .45); P.ink([(-46,30),(-18,44),(20,38),(46,8)], 7, hexc('#9ae0ff')[:3], .55, (.6,.2), blur=2); kiem(P, 0, -2, .98, .62, '#d8ecff', '#2a6ab0', '#5ad0ff'); spark(P, 30, -38, 14)
@ic('of_lua')
def _(P):
    glow(P, 0, 0, 62, '#ff7a2a', .55)
    for k in range(9): a = k*.698; z = (math.cos(a)*34, math.sin(a)*34); T = lambda l: shift(l, z[0], z[1], 1, a+math.pi/2+.35); q = pth(T([(0,6),(-10,0),(-8,-12),(0,-26,1),(8,-10),(10,0)])); P.grad(topath(q), tuple(T([(0,-24)])[0][:2]), tuple(T([(0,6)])[0][:2]), ['#e8451f','#ffa62a','#fff0a0']); P.outline(q, 2.2, (.38,.09,.03), .85)
    P.outline(ov(0,0,31,31), 11, hexc('#ff8a2a')[:3], 1, lo=1); P.outline(ov(0,0,31,31), 5, hexc('#fff2a8')[:3], 1, lo=1)
@ic('of_canh')
def _(P):
    glow(P, 0, 0, 60, '#dcecff', .5)
    for sg in (-1,1):
        for i,(L,a,w) in enumerate(((60,-1.75,15),(62,-1.35,16),(58,-.95,16),(48,-.55,15),(36,-.15,13))): T = lambda l: [(sg*p[0],p[1],*p[2:]) for p in shift(l, 5, 16, .84, -a*.9-.05)]; q = pth(T([(0,0,1),(-w*.5,-L*.4),(-w*.42,-L*.85),(0,-L),(w*.42,-L*.85),(w*.5,-L*.4)])); P.grad(topath(q), tuple(T([(0,-L)])[0][:2]), tuple(T([(0,0)])[0][:2]), ['#ffffff','#dcebff','#8fb4e0']); P.outline(q, 2.4, dk('#8fb4e0',.65)[:3], .92)
    sph(P, 0, 18, 9, '#ffd35a', 2.4)
def may(P, x, y, s, c='#f4f8ff', b='#9ab8e0'):
    T = lambda l: shift(l, x, y, s, 0); q = pth(T([(-48,18),(-52,2),(-38,-10),(-30,-24),(-10,-30),(4,-22),(20,-30),(38,-18),(40,-6),(54,2),(50,18),(20,24),(-20,24)])); P.grad(topath(q), tuple(T([(0,-30)])[0][:2]), tuple(T([(0,24)])[0][:2]), [(1,1,1), c, b]); P.vol(topath(q), 13*s, .4, .4); P.outline(q, 3.0*max(.62,s), dk(b,.62)[:3], .95)
    for pts in ([(-34,8),(-24,-6),(-10,-4),(-10,8),(-20,8)], [(6,10),(14,-10),(32,-8),(32,6),(22,8)]): P.ink(T(pts), 3.2*s, dk(b,.3)[:3], .75, (.2,.6))
@ic('of_may')
def _(P): glow(P, 0, 2, 60, '#ffe6b0', .4); may(P, 0, 4, 1.0, '#ffeec8', '#f0b45a'); spark(P, 28, -28, 11)
# ------- pháp bảo -------
def eq0(i):
    def f(P): c = TC[i]; glow(P, 0, 0, 60, c, .5); kiem(P, 1, 0, 1.0, .72, mix(c,'#e8f2ff',.55), dk(c,.35) and '#5a3a2a', c); spark(P, 32, -36, 10+i)
    return f
def eq1(i):
    def f(P):
        c = TC[i]; glow(P, 0, 0, 60, c, .5)
        for sg in (-1,1): q = pth([(sg*22,-40),(sg*44,-38),(sg*54,-20),(sg*48,-4),(sg*30,-12)]); P.grad(topath(q), (sg*24,-40), (sg*50,-4), [lt(c,.5), c, dk(c,.42)]); P.vol(topath(q), 8, .45, .4); P.outline(q, 3.0, OL, .96)
        q = pth([(-26,-44,1),(-12,-36),(0,-33),(12,-36),(26,-44,1),(34,-14),(30,18),(20,42),(0,50),(-20,42),(-30,18),(-34,-14)]); p = topath(q); P.grad(p, (-24,-40), (24,46), [lt(c,.45), c, dk(c,.45)]); P.clip(p)
        for j in range(6):
            for k in range(-3,4): x = k*15+(j&1)*7.5; y = -26+j*13; q2 = pth([(x-8,y-6),(x+8,y-6),(x+7,y+4),(x,y+10,1),(x-7,y+4)]); P.grad(topath(q2), (x,y-6), (x,y+10), [lt(c,.55), dk(c,.28)]); P.outline(q2, 1.5, dk(c,.72)[:3], .85)
        P.unclip(); P.vol(p, 14, .35, .45); P.outline(q, 3.4, OL, .97); P.ink([(-25,-42),(-12,-34),(0,-31),(12,-34),(25,-42)], 5.5, hexc('#ffd86a')[:3], 1, (0,0)); P.ink([(-20,41),(0,48),(20,41)], 5, hexc('#ffd86a')[:3], 1, (0,0)); sph(P, 0, -6, 8.5, lt(c,.3), 2.2)
    return f
def eq2(i):
    def f(P):
        c = TC[i]; glow(P, 0, -4, 62, c, .6); q = pth([(-32,30,1),(-20,14),(0,20),(20,14),(32,30,1),(22,46),(0,50),(-22,46)]); gold(P, q, 3.0, 7)
        for sg in (-1,1): P.ink([(sg*28,30),(sg*46,10),(sg*40,-14),(sg*26,-24)], 9, OL, .95, (0,.5)); P.ink([(sg*28,30),(sg*46,10),(sg*40,-14),(sg*26,-24)], 5, hexc('#ffd86a')[:3], 1, (0,.5))
        vien(P, 0, -8, 30, c, lt(c,.8)[:3]); spark(P, 12, -30, 13)
    return f
for i in range(7): IC[f'eq0{i}'] = eq0(i); IC[f'eq1{i}'] = eq1(i); IC[f'eq2{i}'] = eq2(i)

# ------- ngũ hành, chỉ số, nhu cầu, chăm sóc -------
def huy(P, c):
    """khuy tròn viền vàng, nền màu c"""
    glow(P, 0, 0, 60, c, .4); q = ov(0,0,48,48,0,60); gold(P, q, 3.2, 8); q = ov(0,0,39,39,0,60); P.rgrad(topath(q), (-12,-14), 62, [lt(c,.45), c, dk(c,.55)], [0,.45,1]); P.outline(q, 2.2, OL, .85)
@ic('le_kim')
def _(P): huy(P, '#c89a3a'); kiem(P, 0, 0, .66, .6, '#fff4d0')
@ic('le_moc')
def _(P): huy(P, '#2f8a4a'); [leaf(P, 0, 26, L, 16, a, c, 2.2) for a,L,c in ((-.85,40,'#5aba50'),(.85,40,'#4fae48'),(0,54,'#8ae86e'))]
@ic('le_thuy')
def _(P): huy(P, '#2470b8'); giot(P, 0, 0, .74)
@ic('le_hoa')
def _(P): huy(P, '#a8341f'); lua(P, 0, 30, .72)
@ic('le_tho')
def _(P): huy(P, '#7a5a34'); nui(P, 0, 2, .68, '#c09a68')
@ic('sn0')
def _(P): glow(P,0,0,58,'#ff7a5a',.4); tay(P, 0, 2, 1.35, '#e8a070')
@ic('sn1')
def _(P): glow(P,0,0,58,'#ff5a7a',.45); tim(P, 0, 0, 1.25); P.ink([(-34,2),(-14,2),(-7,-14),(3,18),(10,2),(34,2)], 4.4, (1,1,1), .95, (.05,.05), raw=True)
@ic('sn2')
def _(P):
    glow(P,0,0,58,'#8ae0ff',.4)
    for y,L in ((-14,30),(6,38),(24,26)): P.ink([(-52,y),(-52+L,y)], 5, hexc('#bff0ff')[:3], .85, (.7,.1))
    q = pth([(-12,-38,1),(14,-38,1),(14,-6),(30,8),(50,18),(50,36,1),(-14,36,1),(-16,10)]); P.grad(topath(q), (-10,-38), (24,38), ['#8ae6ff','#3a9ae0','#2058a0']); P.vol(topath(q), 10, .45, .4); P.outline(q, 3.4, OL, .97); P.ink([(-14,34),(50,34)], 6, hexc('#ffe08a')[:3], 1, (0,0)); P.ink([(-12,-32),(14,-32)], 6, hexc('#ffe08a')[:3], 1, (0,0))
    for i in range(3): T = lambda l: shift(l, -6, -4+i*9, 1, -1.9-i*.12); w = pth(T([(0,0,1),(-6,-12),(-3,-30+i*5),(5,-26+i*5),(7,-8)])); P.grad(topath(w), tuple(w[0]), tuple(w[len(w)//2]), ['#ffffff','#cfe6ff']); P.outline(w, 2.0, dk('#8fb4e0',.65)[:3], .9)
@ic('sn3')
def _(P): glow(P,0,0,60,'#6a9aff',.5); lua(P, 0, 48, 1.10, ('#ffffff','#7ad0ff','#4a5ae8')); spark(P, 26, -30, 12)
@ic('sn4')
def _(P): glow(P,0,4,58,'#ffb0d0',.4); P.ink([(-44,34),(0,50),(44,34)], 13, OL, .95, (.05,.05)); P.ink([(-44,34),(0,50),(44,34)], 8.5, hexc('#b07a3a')[:3], 1, (.05,.05)); trung(P, -18, 6, .72, '#ffe0ec', '#ff8ab8'); trung(P, 19, 8, .68, '#dff4ff', '#6ab8f0'); P.ink([(-46,36),(-10,50),(30,46),(46,34)], 5, hexc('#d8a45a')[:3], .9, (.1,.1)); tim(P, 0, -34, .32)
@ic('sn5')
def _(P):
    glow(P,0,-4,58,'#ffe07a',.5)
    for sg in (-1,1): q = pth([(0,20,1),(sg*14,10),(sg*48,8,1),(sg*50,38,1),(sg*16,38),(0,46,1)]); P.grad(topath(q), (sg*10,8), (sg*46,40), ['#fffbe8','#e8d8a8'] if sg < 0 else ['#e8d8a8','#fffbe8']); P.outline(q, 3.0, OL, .96); [P.ink([(sg*10,19+k*8),(sg*42,16+k*8)], 1.8, (.5,.4,.3), .5, (.1,.1)) for k in range(3)]
    q = pth([(0,-50),(20,-40),(24,-18),(10,-2),(9,8),(-9,8),(-10,-2),(-24,-18),(-20,-40)]); P.grad(topath(q), (-10,-48), (10,8), ['#fffbe0','#ffe05a','#f0a020']); P.vol(topath(q), 9, .4, .3); P.outline(q, 3.0, (.40,.20,.04), .95); P.ink([(-6,-14),(-2,-22),(2,-14),(6,-22)], 2.4, (.7,.35,.05), .8)
@ic('nd_no')
def _(P): bowl(P, '#c8502f', '#fff6e2', 5, 70, 4); [P.ink([(x,-30),(x+5,-40),(x-2,-50)], 3.6, (1,1,1), .55, (.3,.5), blur=1) for x in (-14,2,18)]
@ic('nd_vui')
def _(P): glow(P,0,0,58,'#ffd84a',.45); sph(P, 0, 0, 44, '#ffc93a', 3.4); [P.ink([(x-9,-6),(x,-17),(x+9,-6)], 5, (.35,.16,.04), .95, (.2,.2)) for x in (-16,16)]; q = pth([(-24,8,1),(0,14),(24,8,1),(14,28),(0,33),(-14,28)]); P.fill(topath(q), (.42,.10,.08)); P.clip(topath(q)); P.fill(topath(ov(0,33,15,10)), '#ff6a6a'); P.fill(topath(np.array([(-20,8),(20,8),(18,15),(-18,15)], float)), (1,1,1)); P.unclip(); P.outline(q, 2.6, (.35,.14,.04), .95); [P.light(topath(ov(x,6,7,4.5)), .4, 1.5, (1,.35,.25)) for x in (-31,31)]
@ic('nd_than')
def _(P): glow(P,0,0,58,'#ff7aa8',.45); tim(P, 14, 12, .82, '#ff6a92'); tim(P, -12, -6, 1.0, '#ff4a78')
def ban(P, x, y, s, c='#ffd9b8', ao='#2a7a8a'):
    """bàn tay xòe, ngón hướng lên trái"""
    T = lambda l: shift(l, x, y, s, 0)
    q = pth(T([(14,18),(40,34),(54,52),(30,58),(4,34)])); P.grad(topath(q), tuple(q[0]), tuple(q[len(q)//2]), [lt(ao,.3), dk(ao,.3)]); P.outline(q, 3.0, OL, .96)
    q = pth(T([(-40,-14),(-34,-22),(-10,-10),(-28,-34),(-20,-41),(4,-16),(-4,-42),(6,-46),(18,-16),(20,-34),(29,-34),(32,-6),(34,18),(18,34),(-2,26),(-18,10)])); P.grad(topath(q), tuple(T([(-26,-34)])[0][:2]), tuple(T([(28,30)])[0][:2]), [lt(c,.45), c, dk(c,.28)]); P.vol(topath(q), 8*s, .35, .35); P.outline(q, 3.2, (.36,.16,.12), .96); P.ink(T([(4,24),(12,10),(24,6)]), 2.4, dk(c,.5)[:3], .55, (.1,.5))
@ic('ac_pet')
def _(P): glow(P,0,0,56,'#ffb0c8',.4); ban(P, 0, 2, 1.0); tim(P, 34, -34, .36); tim(P, -40, 22, .26)
@ic('ac_talk')
def _(P):
    glow(P,0,0,56,'#8ad0ff',.4); q = pth([(-46,-10),(-40,-34),(0,-42),(40,-34),(46,-10),(38,16),(10,22),(-14,46,1),(-14,22),(-38,14)]); P.grad(topath(q), (-24,-40), (20,30), ['#ffffff','#dcefff','#9ac4ea']); P.vol(topath(q), 11, .35, .35); P.outline(q, 3.4, OL, .96); [sph(P, x, -10, 6, '#3a8ad0', 1.6) for x in (-20,0,20)]
@ic('ac_hand')
def _(P): glow(P,0,0,56,'#ffd88a',.4); ban(P, 8, 8, .92); [sph(P, x, y, r, c, 2.2) for x,y,r,c in ((-30,-34,10,'#e88a3a'),(-10,-46,7,'#d86a2a'),(-46,-14,6.5,'#f0a85a'))]
@ic('ac_ball')
def _(P): glow(P,0,0,56,'#ff8a8a',.35); sph(P, 0, 0, 42, '#fff6ea', 3.4); P.clip(topath(ov(0,0,41,41))); [P.fill(topath(pth([(0,0,1),(math.cos(a-.5)*46,math.sin(a-.5)*46),(math.cos(a)*50,math.sin(a)*50),(math.cos(a+.5)*46,math.sin(a+.5)*46)])), c, a=.92) for a,c in ((-.5,'#ff5a5a'),(1.6,'#4aa8ff'),(3.7,'#ffc93a'))]; P.vol(topath(ov(0,0,42,42)), 18, .4, .5); P.light(topath(ov(-15,-20,12,7,-.6)), .8, 1.4); P.unclip(); P.outline(ov(0,0,42,42), 3.4, OL, .97); sph(P, 0, 0, 7, '#ffffff', 1.8)
@ic('ac_light')
def _(P): glow(P,0,-6,62,'#fff0a0',.75); sph(P, 0, -6, 26, '#ffe88a', 2.6); [P.ink([(math.cos(a)*34,-6+math.sin(a)*34),(math.cos(a)*50,-6+math.sin(a)*50)], 5.5, hexc('#fff2b8')[:3], .95, (.1,.6)) for a in np.linspace(0,2*math.pi,9)[:-1]]; P.ink([(-40,40),(-16,50),(14,46),(40,36)], 5, hexc('#8ad8ff')[:3], .7, (.3,.3)); spark(P, 0, -6, 20)
@ic('ac_show')
def _(P):
    glow(P,0,0,58,'#c08aff',.45)
    for x,y,a,c,vui in ((15,8,.22,'#8a5ae0',False),(-13,-4,-.16,'#ffd35a',True)):
        T = lambda l: shift(l, x, y, 1, a); q = pth(T([(-32,-30,1),(0,-24),(32,-30,1),(32,4),(18,30),(0,40),(-18,30),(-32,4)])); P.grad(topath(q), tuple(q[0]), tuple(q[len(q)//2]), [lt(c,.6), c, dk(c,.35)]); P.vol(topath(q), 11, .45, .4); P.outline(q, 3.2, OL, .97); sg = 1 if vui else -1
        for ex in (-13,13): P.ink(T([(ex-8,-6+3*sg),(ex,-6-5*sg),(ex+8,-6+3*sg)]), 5, OL, .95, (.2,.2))
        P.ink(T([(-15,14-4*(1-sg)/2+(-2 if vui else 8)),(0,22 if vui else 12),(15,14-4*(1-sg)/2+(-2 if vui else 8))]), 5, OL, .95, (.2,.2))
# ------- tính năng -------
def cuon(P, c='#c8402f'):
    """cuộn giấy trải dọc"""
    q = np.array([(-30,-40),(30,-40),(30,40),(-30,40)], float); P.grad(topath(q), (-28,-36), (28,40), ['#fff8e0','#f0dca8','#d8b878']); P.outline(q, 3.0, OL, .96)
    for y in (-42,42): q = pth([(-42,y-7),(42,y-7),(46,y),(42,y+7),(-42,y+7),(-46,y)]); P.grad(topath(q), (0,y-7), (0,y+7), [lt(c,.5), c, dk(c,.45)]); P.outline(q, 3.0, OL, .97); [sph(P, x, y, 6.5, '#ffcf5a', 2.0) for x in (-46,46)]
def tich(P, x, y, s, c='#3ab86a', w=8): P.ink(shift([(-14,0),(-4,11),(16,-14)], x, y, s, 0), w*s+3.4, OL, .95, (0,0), raw=True); P.ink(shift([(-14,0),(-4,11),(16,-14)], x, y, s, 0), w*s, hexc(c)[:3], 1, (0,0), raw=True)
@ic('f_nhiemvu')
def _(P): glow(P,0,0,58,'#ffe0a0',.35); cuon(P); [(P.ink([(-2,y),(22,y)], 4, (.5,.38,.25), .75, (0,.1)), tich(P, -15, y, .42)) for y in (-20,0,20)]
@ic('f_thanhtuu')
def _(P):
    glow(P,0,0,60,'#ffd35a',.5); [(P.ink([(sg*22,-30),(sg*46,-30),(sg*42,-4),(sg*18,4)], 10, OL, .96, (0,.1)), P.ink([(sg*22,-30),(sg*45,-29),(sg*41,-5),(sg*18,3)], 5.5, hexc('#ffd35a')[:3], 1, (0,.1))) for sg in (-1,1)]
    q = pth([(-28,-44,1),(28,-44,1),(26,-10),(8,12),(8,26),(22,34),(24,46,1),(-24,46,1),(-22,34),(-8,26),(-8,12),(-26,-10)]); gold(P, q, 3.4, 10); saom(P, 0, -20, 15, ('#ffffff','#fff0c0','#ffd86a')); q = np.array([(-26,40),(26,40),(28,52),(-28,52)], float); P.grad(topath(q), (0,40), (0,52), ['#a8483a','#5a1f1a']); P.outline(q, 3.0, OL, .97)
@ic('f_thinhcau')
def _(P):
    glow(P,0,0,56,'#ffd0b0',.35); q = np.array([(-48,-30),(48,-30),(48,34),(-48,34)], float); P.grad(topath(q), (-30,-30), (30,34), ['#fffaf0','#f4dfc0','#d8b48a']); P.outline(q, 3.4, OL, .97); P.ink([(-46,32),(-8,2)], 2.4, (.55,.38,.22), .7, (0,0)); P.ink([(46,32),(8,2)], 2.4, (.55,.38,.22), .7, (0,0)); q = pth([(-48,-30,1),(48,-30,1),(6,10),(-6,10)]); P.grad(topath(q), (0,-30), (0,10), ['#fff6e4','#ecd0a4']); P.outline(q, 3.0, OL, .95); sph(P, 0, 6, 14, '#d83a3a', 2.8); saom(P, 0, 6, 8, ('#ffd8c0','#ff9a7a','#e05a4a'))
@ic('f_linhtuyen')
def _(P):
    glow(P,0,6,58,'#6ae0ff',.45); q = pth([(-50,14),(-30,0),(30,0),(50,14),(44,38),(18,50),(-18,50),(-44,38)]); P.grad(topath(q), (-30,0), (30,50), ['#aab4c0','#6a7686','#3a4452']); P.vol(topath(q), 9, .45, .4); P.outline(q, 3.4, OL, .97); q = ov(0,14,38,12); P.grad(topath(q), (0,2), (0,26), ['#d8fbff','#4cc8f0','#1a78b8']); P.outline(q, 2.6, OL, .95)
    for x,y,s in ((-18,-14,.34),(0,-32,.46),(18,-12,.34)): giot(P, x, y, s)
    P.ink([(-22,14),(0,18),(22,14)], 2.6, (1,1,1), .8, (.3,.3))
@ic('f_thamhiem')
def _(P): glow(P,0,0,58,'#ffd88a',.35); q = ov(0,0,46,46,0,60); gold(P, q, 3.4, 9); q = ov(0,0,36,36,0,60); P.rgrad(topath(q), (-10,-12), 56, ['#fffdf2','#f4e6c4','#c8a878'], [0,.5,1]); P.outline(q, 2.4, OL, .85); [P.ink([(math.sin(a)*28,-math.cos(a)*28),(math.sin(a)*34,-math.cos(a)*34)], 3, OL, .8, (0,0)) for a in np.linspace(0,2*math.pi,9)[:-1]]; T = lambda l: [p[:2] for p in shift(l, 0, 0, 1, .6)]; facet(P, [(T([(0,-31),(8,0),(0,0)]), '#ff6a5a'), (T([(0,-31),(-8,0),(0,0)]), '#c8302a'), (T([(0,31),(8,0),(0,0)]), '#e8f0fa'), (T([(0,31),(-8,0),(0,0)]), '#9ab0c8')], 2.6, T([(0,-31),(8,0),(0,31),(-8,0)]), .6); sph(P, 0, 0, 5, '#ffd86a', 1.8)
@ic('f_sukien')
def _(P):
    glow(P,0,2,60,'#ff7a5a',.5); P.ink([(0,-54),(0,-40)], 4, hexc('#ffd86a')[:3], 1, (0,0)); q = pth([(-14,-36),(14,-36),(36,-18),(40,4),(34,24),(14,38),(-14,38),(-34,24),(-40,4),(-36,-18)]); P.grad(topath(q), (-24,-34), (26,38), ['#ff9a7a','#e8382e','#8a1420']); P.clip(topath(q)); [P.ink([(x*.5,-38),(x,0),(x*.5,40)], 2.6, hexc('#ffb84a')[:3], .7, (0,0)) for x in (-28,-12,12,28)]; P.rgrad(topath(ov(0,2,26,30)), (0,2), 28, [(1,.95,.6,.85),(1,.7,.3,.35),(1,.4,.2,0)]); P.unclip(); P.vol(topath(q), 14, .35, .4); P.outline(q, 3.4, OL, .97)
    for y in (-38,38): q = np.array([(-17,y-5),(17,y-5),(17,y+5),(-17,y+5)], float); gold(P, q, 2.6, 4)
    [P.ink([(x,44),(x+1,56)], 3.4, hexc('#ff5a4a')[:3], .95, (0,.3)) for x in (-7,0,7)]
@ic('f_denthan')
def _(P):
    glow(P,0,6,58,'#ffd35a',.4); P.ink([(34,8),(52,2),(48,26),(26,28)], 9, OL, .96, (0,.1)); P.ink([(34,8),(51,3),(47,25),(26,27)], 5, hexc('#ffd35a')[:3], 1, (0,.1)); q = pth([(-54,-8,1),(-40,2),(-22,2),(-8,-6),(12,-6),(34,4),(36,18),(20,34),(-10,34),(-28,22),(-46,8)]); gold(P, q, 3.4, 10); q = pth([(-10,34),(16,34),(24,46,1),(-18,46,1)]); gold(P, q, 3.0, 5); q = pth([(-12,-6),(2,-18),(16,-6)]); gold(P, q, 2.8, 5); sph(P, 2, -20, 5, '#ff5a6a', 1.8)
    P.ink([(-52,-12),(-58,-26),(-44,-34),(-50,-48)], 9, hexc('#c8a0ff')[:3], .75, (.2,.8), blur=1.6); P.ink([(-52,-12),(-57,-26),(-45,-34),(-49,-46)], 3.6, (1,1,1), .9, (.2,.8)); spark(P, -34, -44, 11)
@ic('f_duaca')
def _(P):
    glow(P,0,0,56,'#ffffff',.25); P.ink([(-34,52),(-30,-48)], 9, OL, .97, (0,0)); P.ink([(-34,51),(-30,-47)], 5, hexc('#c88a4a')[:3], 1, (0,0)); q = pth([(-30,-46,1),(-6,-38),(16,-48),(46,-40,1),(44,6,1),(18,-2),(-6,8),(-30,2,1)]); P.fill(topath(q), (1,1,1)); P.clip(topath(q)); [P.fill(topath(np.array([(-32+i*13,-52+j*13),(-19+i*13,-52+j*13),(-19+i*13,-39+j*13),(-32+i*13,-39+j*13)], float)), (.10,.10,.14)) for i in range(7) for j in range(5) if (i+j)&1]; P.unclip(); P.vol(topath(q), 9, .4, .4); P.outline(q, 3.4, OL, .97); sph(P, -30, -50, 6, '#ffcf5a', 2.2); ca(P, 14, 32, .58, '#ff8a3a', '#ffffff')
def ca(P, x, y, s, c, c2='#fff2e0', lat=1):
    """cá nhìn ngang, đầu bên phải (lat = -1: bên trái)"""
    T = lambda l: [(x+lat*p[0]*s, y+p[1]*s, *p[2:]) for p in l]; m = 3.2*max(.62,s)
    for q in (T([(-26,0,1),(-46,-22),(-58,-30,1),(-50,-6),(-52,4),(-58,28,1),(-44,20)]), T([(-6,-18,1),(-14,-38),(8,-36),(20,-18,1)]), T([(-4,18,1),(-12,34),(4,32),(10,18,1)])): q = pth(q); P.grad(topath(q), tuple(q[0]), tuple(q[len(q)//2]), [c, lt(c,.45), lt(c,.75)]); P.outline(q, m*.85, OL, .95)
    q = pth(T([(48,2),(40,-12),(20,-22),(-8,-20),(-30,-4),(-30,5),(-8,20),(18,22),(38,14)])); p = topath(q); P.grad(p, tuple(T([(0,-22)])[0][:2]), tuple(T([(0,22)])[0][:2]), [lt(c,.25), c, c2]); P.clip(p); [P.ink(T([(8-k*11,-12),(4-k*11,0),(8-k*11,12)]), 1.8*s, dk(c,.4)[:3], .5, (.2,.2)) for k in range(4)]; P.ink(T([(22,-20),(16,0),(22,18)]), 2.4*s, dk(c,.5)[:3], .6, (.2,.2)); P.unclip(); P.vol(p, 11*s, .45, .4); P.outline(q, m, OL, .97); e = T([(32,-6)])[0]; sph(P, e[0], e[1], 6.5*s, '#ffffff', 1.6*max(.62,s), rim=False, hl=0); P.fill(topath(ov(e[0]+lat*1.4*s,e[1],3.6*s,4*s)), (.05,.04,.08)); P.light(topath(ov(e[0]-1*s,e[1]-2*s,1.6*s,1.6*s)), 1, .2)
@ic('f_mo')
def _(P): glow(P,0,0,56,'#ffcf7a',.3); IC['khoang3'].__call__(PShift(P, -12, 20, .62)); cuoc(P, 8, -4, 1.0)
class PShift:
    """vẽ lại một biểu tượng có sẵn ở chỗ khác, cỡ khác"""
    def __init__(s, P, x, y, k): s.P, s.x, s.y, s.k = P, x, y, k
    def __getattr__(s, n):
        f = getattr(s.P, n)
        if not callable(f): return f
        def g(*a, **kw):
            for c in (s.P.c, s.P.cm): c.save(); c.translate(s.x, s.y); c.scale(s.k, s.k)
            try: return f(*a, **kw)
            finally:
                for c in (s.P.c, s.P.cm): c.restore()
        if n in ('clip','unclip'):
            def g(*a, **kw):
                if n == 'clip':
                    for c in (s.P.c, s.P.cm): c.save(); c.translate(s.x, s.y); c.scale(s.k, s.k)
                    f(*a, **kw)
                else:
                    f(*a, **kw)
                    for c in (s.P.c, s.P.cm): c.restore()
        return g
def cuoc(P, x, y, s):
    T = lambda l: shift(l, x, y, s, .55); P.ink(T([(0,-26),(0,50)]), 12*s, OL, .97, (0,0)); P.ink(T([(0,-26),(0,49)]), 7.5*s, hexc('#b87a42')[:3], 1, (0,0)); q = pth(T([(-50,-10,1),(-30,-32),(0,-42),(30,-32),(50,-10,1),(28,-20),(0,-26),(-28,-20)])); P.grad(topath(q), tuple(T([(0,-42)])[0][:2]), tuple(T([(0,-16)])[0][:2]), ['#f4f8ff','#a8b8cc','#5a6a80']); P.vol(topath(q), 6*s, .5, .4); P.outline(q, 3.2, OL, .97); q = pth(T([(-9,-40),(9,-40),(10,-22),(-10,-22)])); gold(P, q, 2.6, 4)
@ic('f_vuon')
def _(P):
    glow(P,0,0,56,'#8ae86e',.35); q = pth([(-34,14,1),(34,14,1),(24,50,1),(-24,50,1)]); P.grad(topath(q), (-24,14), (24,50), ['#f0a070','#c8643a','#7a3018']); P.vol(topath(q), 9, .45, .4); P.outline(q, 3.4, OL, .97); q = np.array([(-40,6),(40,6),(38,20),(-38,20)], float); P.grad(topath(q), (0,6), (0,20), ['#ffb888','#c86a3e']); P.outline(q, 3.2, OL, .97); q = ov(0,8,34,6); P.fill(topath(q), '#5a3a20'); P.outline(q, 2.0, OL, .8); P.ink([(0,8),(-1,-10),(0,-24)], 7, OL, .95, (0,.1)); P.ink([(0,8),(-1,-10),(0,-24)], 3.8, hexc('#5aa84a')[:3], 1, (0,.1)); leaf(P, -1, -10, 40, 24, -1.05, '#6cc85a'); leaf(P, 1, -14, 40, 24, 1.05, '#5aba4c'); leaf(P, 0, -22, 32, 20, 0, '#9af07e')
@ic('f_dan')
def _(P): glow(P,0,0,60,'#ff8a3a',.4); lua(P, -18, 56, .30); lua(P, 18, 56, .30); lua(P, 0, 58, .38); dinh(P, 0, -2, .92)
def dinh(P, x, y, s):
    """đỉnh luyện đan ba chân"""
    T = lambda l: shift(l, x, y, s, 0); c = '#c8883a'
    for sg in (-1,0,1): q = pth(T([(sg*24-6,24),(sg*24+6,24),(sg*28+5,48,1),(sg*28-5,48,1)])); gold(P, q, 2.6*s, 4, ('#e8c078','#a86a2a','#5a3212'))
    for sg in (-1,1): P.ink(T([(sg*30,-14),(sg*48,-22),(sg*46,-42),(sg*34,-40)]), 9*s, OL, .96, (0,0)); P.ink(T([(sg*30,-14),(sg*47,-22),(sg*45,-41),(sg*34,-39)]), 5*s, hexc('#f0c070')[:3], 1, (0,0))
    q = pth(T([(-36,-18,1),(36,-18,1),(42,2),(30,26),(0,34),(-30,26),(-42,2)])); gold(P, q, 3.4*s, 11, ('#f8d890',c,'#6a3a14')); q = pth(T([(-40,-26),(40,-26),(40,-16),(-40,-16)])); gold(P, q, 3.0*s, 4, ('#fff0b8','#e0a848','#8a5420')); P.ink(T([(-34,4),(-20,-2),(-8,6),(6,-2),(20,6),(34,0)]), 3.2*s, hexc('#fff0b8')[:3], .8, (.1,.1)); q = pth(T([(-26,-28),(-16,-42),(16,-42),(26,-28)])); gold(P, q, 3.0*s, 6, ('#f8d890',c,'#7a4418')); z = T([(0,-46)])[0]; sph(P, z[0], z[1], 6*s, '#ff5a4a', 2.0*s)
@ic('f_thuonghoi')
def _(P):
    glow(P,0,0,56,'#ffe08a',.35); P.ink([(0,-44),(0,40)], 11, OL, .97, (0,0)); P.ink([(0,-43),(0,40)], 6.5, hexc('#e6bb58')[:3], 1, (0,0)); q = pth([(-24,40),(24,40),(30,52,1),(-30,52,1)]); gold(P, q, 3.0, 5); P.ink([(-42,-22),(0,-36),(42,-30)], 9.5, OL, .97, (0,0)); P.ink([(-42,-22),(0,-36),(42,-30)], 5.4, hexc('#ffd86a')[:3], 1, (0,0)); sph(P, 0, -44, 7, '#ff5a4a', 2.2)
    for x,y in ((-40,-22),(40,-30)):
        for d in (-15,15): P.ink([(x,y),(x+d,y+34)], 2.2, OL, .9, (0,0))
        q = pth([(x-20,y+34,1),(x+20,y+34,1),(x+12,y+46),(x-12,y+46)]); gold(P, q, 2.8, 5)
    sph(P, -40, 6, 9, '#4fd8a4', 2.0); sph(P, 40, -2, 8, '#5aa4ff', 2.0)
@ic('f_tientrang')
def _(P):
    glow(P,0,4,58,'#ffd35a',.45)
    def thoi(x, y, s): T = lambda l: shift(l, x, y, s, 0); q = pth(T([(-34,-6,1),(-22,6),(22,6),(34,-6,1),(26,22),(-26,22)])); gold(P, q, 3.2*max(.7,s), 7); q = ov(*T([(0,2)])[0][:2],17*s,11*s); gold(P, q, 2.8*max(.7,s), 5, ('#fff8d8','#ffd86a','#c88a2a'))
    thoi(-22, 26, .86); thoi(22, 28, .86); thoi(0, -2, 1.02); spark(P, 14, -22, 15); spark(P, -34, 6, 8)
@ic('f_cho')
def _(P):
    glow(P,0,0,54,'#ff9a7a',.3); q = np.array([(-40,-8),(40,-8),(38,46),(-38,46)], float); P.grad(topath(q), (0,-8), (0,46), ['#8a5a34','#5a3820']); P.outline(q, 3.2, OL, .97); q = np.array([(-46,20),(46,20),(44,48),(-44,48)], float); P.grad(topath(q), (0,20), (0,48), ['#d89a5a','#8a5428']); P.outline(q, 3.2, OL, .97); [P.ink([(x,22),(x,46)], 1.8, dk('#8a5428',.4)[:3], .6, (0,0)) for x in (-22,0,22)]; [sph(P, x, 14, 8, c, 2.2) for x,c in ((-26,'#ff6a5a'),(-9,'#ffcf4a'),(8,'#6ad88a'),(26,'#7ab8ff'))]
    for i in range(6): x0 = -50+i*16.7; q = pth([(x0*.86,-46,1),((x0+16.7)*.86,-46,1),(x0+16.7,-10,1),(x0+12,0),(x0+4.7,0),(x0,-10,1)]); P.grad(topath(q), (0,-46), (0,0), ['#ff8a6a','#d8382e'] if i&1 else ['#ffffff','#e8dcc8']); P.outline(q, 2.6, OL, .95)
@ic('f_tui')
def _(P):
    glow(P,0,4,58,'#c08aff',.42); c = '#7a4ac8'; q = pth([(-14,-22),(-30,-44,1),(-10,-38),(0,-46,1),(10,-38),(30,-44,1),(14,-22)]); P.grad(topath(q), (0,-46), (0,-20), [lt(c,.55), c]); P.outline(q, 3.0, OL, .96); q = pth([(-14,-20),(14,-20),(38,6),(42,30),(26,48),(-26,48),(-42,30),(-38,6)]); P.grad(topath(q), (-26,-20), (28,48), [lt(c,.45), c, dk(c,.45)]); P.vol(topath(q), 15, .45, .45); P.outline(q, 3.4, OL, .97); P.ink([(-18,-20),(0,-15),(18,-20)], 9, OL, .95, (0,0)); P.ink([(-18,-20),(0,-15),(18,-20)], 5.4, hexc('#ffd86a')[:3], 1, (0,0)); xoay(P, 0, 18, .44, '#ffd86a')
@ic('f_vongquay')
def _(P):
    glow(P,0,0,60,'#ffd35a',.4); q = ov(0,2,48,48,0,60); gold(P, q, 3.4, 9)
    for k,c in enumerate(('#e8504a','#ffd35a','#4ab87a','#4a9ae8','#a060e0','#ff9a4a','#48c8c8','#f07ab0')): a = k*.7854; q = np.array([(0,2)]+[(math.cos(a+t)*39, 2+math.sin(a+t)*39) for t in np.linspace(0,.7854,8)]); P.rgrad(topath(q), (0,2), 39, [lt(c,.5), c, dk(c,.2)]); P.outline(q, 1.5, OL, .7)
    P.outline(ov(0,2,39,39), 2.4, OL, .8); sph(P, 0, 2, 10, '#fff2c8', 2.6); q = pth([(0,-30,1),(-11,-54),(0,-57),(11,-54)]); P.grad(topath(q), (-6,-56), (8,-30), ['#ff8a7a','#d8302a','#8a1420']); P.outline(q, 3.0, OL, .97)
@ic('f_lichluyen')
def _(P): glow(P,0,0,58,'#ff8a6a',.4); kiem(P, 2, 0, 1.0, .78); kiem(P, -2, 0, 1.0, -.78, chuoi='#2a5a8a'); spark(P, 0, -8, 18, (1,.95,.7))
@ic('f_vuotai')
def _(P):
    glow(P,0,0,58,'#ff6a4a',.35); q = np.array([(-22,-6),(22,-6),(22,50),(-22,50)], float); P.rgrad(topath(q), (0,24), 40, ['#fff6c8','#ffb84a','#a84a1a']); [ (lambda q: (P.grad(topath(q), (x-7,0), (x+7,0), ['#ff7a5a','#c8302a','#7a1418']), P.outline(q, 3.2, OL, .97)))(np.array([(x-7,-24),(x+7,-24),(x+8,51),(x-8,51)], float)) for x in (-30,30)]
    q = np.array([(-40,-14),(40,-14),(40,-5),(-40,-5)], float); P.grad(topath(q), (0,-14), (0,-5), ['#ff7a5a','#a8262a']); P.outline(q, 3.0, OL, .97); q = pth([(-54,-44,1),(-26,-36),(26,-36),(54,-44,1),(48,-24),(-48,-24)]); P.grad(topath(q), (0,-44), (0,-24), ['#6a7a94','#2c364a']); P.outline(q, 3.4, OL, .97); P.ink([(-50,-41),(-24,-34),(24,-34),(50,-41)], 3, hexc('#ffd86a')[:3], .95, (.05,.05))
def bao(P, x, y, s, tang=3, c='#c8402f'):
    """bảo tháp nhiều tầng"""
    h = 78/tang
    for i in range(tang):
        w = 34-i*(16/tang); yb = 42-i*h; T = lambda l: [(x+p[0]*s, y+p[1]*s, *p[2:]) for p in l]; q = np.array([p[:2] for p in T([(-w*.62,yb-h*.62),(w*.62,yb-h*.62),(w*.66,yb),(-w*.66,yb)])], float); P.grad(topath(q), tuple(q[0]), tuple(q[2]), ['#fff0d0','#e8c088','#a87848']); P.outline(q, 2.8*max(.7,s), OL, .96); d = np.array([p[:2] for p in T([(-5,yb-h*.42),(5,yb-h*.42),(5,yb),(-5,yb)])], float); P.fill(topath(d), '#ffb84a'); P.outline(d, 1.8*max(.7,s), OL, .85)
        q = pth(T([(-w-8,yb-h*.52,1),(-w*.5,yb-h*.72),(-w*.34,yb-h*1.04,1),(w*.34,yb-h*1.04,1),(w*.5,yb-h*.72),(w+8,yb-h*.52,1),(0,yb-h*.60)])); P.grad(topath(q), tuple(T([(0,yb-h*1.04)])[0][:2]), tuple(T([(0,yb-h*.5)])[0][:2]), [lt(c,.5), c, dk(c,.45)]); P.outline(q, 3.0*max(.7,s), OL, .97)
    z = T([(0,42-tang*h-6)])[0]; P.ink([(z[0],z[1]+8*s),(z[0],z[1]-4*s)], 5*s, OL, .95, (0,0)); sph(P, z[0], z[1]-6*s, 5.5*s, '#ffd35a', 2.0*max(.7,s))
@ic('f_thap')
def _(P): glow(P,0,0,58,'#ffb060',.4); bao(P, 0, 6, 1.0, 3)
@ic('f_canhgioi')
def _(P):
    glow(P,0,-10,58,'#ffe8a0',.6); sph(P, 14, -30, 17, '#ffd86a', 2.6); 
    for i in range(4): x0,y0,w = -50+i*13, 40-i*19, 100-i*24; q = np.array([(x0,y0-9),(x0+w,y0-9),(x0+w,y0+10),(x0,y0+10)], float); P.grad(topath(q), (0,y0-9), (0,y0+10), [lt(TC[(1,2,3,5)[i]],.55), TC[(1,2,3,5)[i]], dk(TC[(1,2,3,5)[i]],.4)]); P.outline(q, 3.0, OL, .97)
    may(P, -30, 48, .42); may(P, 34, 50, .38)
@ic('f_dongphu')
def _(P):
    glow(P,0,0,56,'#8ad0a0',.3); facet(P, [([(-52,46),(-38,-4),(-14,-34),(-10,10),(-26,46)], '#8a94a0'), ([(-14,-34),(10,-46),(24,-20),(-10,10)], '#b4bec8'), ([(10,-46),(38,-14),(52,46),(26,46),(24,-20)], '#5e6874'), ([(-10,10),(24,-20),(26,46),(-26,46)], '#747e8a')], 3.4, [(-52,46),(-38,-4),(-14,-34),(10,-46),(38,-14),(52,46)], 1.2); q = pth([(-20,47,1),(-20,18),(0,2),(20,18),(20,47,1)]); P.rgrad(topath(q), (0,36), 38, ['#fff4c0','#ffb03a','#6a2a14']); P.outline(q, 3.2, OL, .97); [(P.ink([(x,8),(x,14)], 2.2, OL, .9, (0,0)), sph(P, x, 20, 5.5, '#ff5a3a', 1.8)) for x in (-32,32)]; leaf(P, -12, -36, 20, 12, -.9, '#6cc05a', 1.8, False); leaf(P, 12, -46, 20, 12, .5, '#5ab04c', 1.8, False)
@ic('f_nghiencuu')
def _(P):
    glow(P,0,4,58,'#6ae0c0',.42); q = pth([(-10,-44,1),(10,-44,1),(10,-14),(38,34),(30,48),(-30,48),(-38,34),(-10,-14)]); P.grad(topath(q), (-16,-40), (20,48), [(.95,1,1,.75),(.65,.88,.95,.55),(.4,.65,.8,.7)]); P.clip(topath(q)); r = np.array([(-60,12),(60,12),(60,60),(-60,60)], float); P.grad(topath(r), (0,10), (0,48), ['#b8ffe0','#3ad8a0','#148a68']); [P.fill(topath(ov(x,y,rr,rr)), (1,1,1), a=.65) for x,y,rr in ((-12,26,4),(6,34,5),(14,20,3),(-4,40,3),(-20,38,3))]; P.unclip(); P.ink([(-14,-4),(-28,28)], 5, (1,1,1), .75, (.3,.4), blur=.8); P.outline(q, 3.4, OL, .97); P.ink([(-15,-44),(15,-44)], 9, OL, .97, (0,0)); P.ink([(-14,-44),(14,-44)], 5, hexc('#ffe39a')[:3], 1, (0,0)); spark(P, 20, -20, 12)
@ic('f_banglc')
def _(P):
    glow(P,0,0,56,'#ffd35a',.35)
    for x,h,c,n in ((-30,34,'#c4d0d8',2),(30,24,'#e0975a',3),(0,52,'#ffcf4a',1)): q = np.array([(x-15,48-h),(x+15,48-h),(x+15,50),(x-15,50)], float); P.grad(topath(q), (x-15,48-h), (x+15,50), [lt(c,.55), c, dk(c,.4)]); P.outline(q, 3.2, OL, .97); [P.ink([(x-5+k*5-(n-1)*2.5+2.5 if n > 1 else x, 48-h+8),(x-5+k*5-(n-1)*2.5+2.5 if n > 1 else x, 48-h+20)], 3, OL, .8, (0,0)) for k in range(n)]
    q = pth([(-17,-14,1),(-22,-36,1),(-9,-26),(0,-42,1),(9,-26),(22,-36,1),(17,-14,1)]); gold(P, q, 3.0, 6); sph(P, 0, -44, 4.5, '#ff5a6a', 1.6)
@ic('f_deba')
def _(P):
    glow(P,0,0,60,'#ffcf4a',.45); q = np.array([(-38,10),(38,10),(42,44),(-42,44)], float); P.grad(topath(q), (-30,10), (30,44), ['#b8f8d8','#3ab88a','#146a50']); P.vol(topath(q), 9, .5, .45); P.outline(q, 3.4, OL, .97); P.ink([(-34,36),(34,36)], 3, hexc('#d8fff0')[:3], .6, (.05,.05)); q = pth([(-30,10,1),(-34,-8),(-22,-26),(-30,-42,1),(-12,-34),(6,-40),(26,-30),(34,-12),(22,-8),(26,10,1)]); P.grad(topath(q), (-20,-40), (20,12), ['#d8fff0','#4acc9c','#1a7a5c']); P.vol(topath(q), 10, .5, .4); P.outline(q, 3.4, OL, .97); P.fill(topath(ov(10,-20,4,3.4)), (.1,.04,.08)); P.light(topath(ov(9,-21,1.4,1.4)), 1, .2); P.ink([(-20,-22),(-12,-10),(-18,4)], 3, hexc('#ffe39a')[:3], .9, (.2,.2)); q = np.array([(-46,42),(46,42),(46,51),(-46,51)], float); gold(P, q, 3.0, 4)
@ic('f_thuyquan')
def _(P):
    glow(P,0,0,58,'#5ab4ff',.42); T = lambda l: shift(l, -6, 0, 1, .32); P.ink(T([(0,-20),(0,54)]), 10, OL, .97, (0,0)); P.ink(T([(0,-20),(0,53)]), 5.6, hexc('#d8a848')[:3], 1, (0,0)); q = pth(T([(-22,-44,1),(-15,-26),(-6,-20),(-5,-34),(0,-56,1),(5,-34),(6,-20),(15,-26),(22,-44,1),(22,-16),(8,-4),(-8,-4),(-22,-16)])); P.grad(topath(q), tuple(T([(0,-56)])[0][:2]), tuple(T([(0,-4)])[0][:2]), ['#ffffff','#a8dcff','#3a7ac0']); P.outline(q, 3.2, OL, .97); q = pth(T([(6,2,1),(28,-2),(50,8,1),(40,18),(52,32,1),(28,26),(6,32,1)])); P.grad(topath(q), tuple(q[0]), tuple(q[len(q)//2]), ['#ff8a6a','#d8302a','#8a1420']); P.outline(q, 3.0, OL, .96)
@ic('f_chinhphat')
def _(P): glow(P,0,0,60,'#6a8aff',.5); sph(P, 0, 2, 34, '#3a7ac8', 3.2); P.clip(topath(ov(0,2,33,33))); [P.fill(topath(pth(l)), '#5ac87a', a=.95) for l in ([(-30,-14),(-12,-26),(2,-14),(-8,4),(-26,2)], [(6,2),(24,-6),(34,10),(20,30),(8,20)], [(-20,18),(-8,14),(-4,30),(-16,34)])]; P.vol(topath(ov(0,2,34,34)), 16, .45, .55); P.light(topath(ov(-13,-14,9,6,-.6)), .7, 1.2); P.unclip(); P.outline(ov(0,2,34,34), 3.2, OL, .97); P.outline(ov(0,2,54,15,-.35), 7, OL, .85, lo=1); P.outline(ov(0,2,54,15,-.35), 3.8, hexc('#ffd86a')[:3], 1, lo=1); q = pth([(-34,2),(-20,-22),(0,-32),(20,-24),(32,-8),(20,-6),(-10,4)]); P.clip(topath(q)); sph(P, 0, 2, 34, '#3a7ac8', 0); P.fill(topath(pth([(-30,-14),(-12,-26),(2,-14),(-8,4),(-26,2)])), '#5ac87a', a=.95); P.light(topath(ov(-13,-14,9,6,-.6)), .7, 1.2); P.unclip(); spark(P, 40, -36, 12)
@ic('f_kyngo')
def _(P): glow(P,0,0,60,'#c08aff',.5); q = pth([(-22,30),(22,30),(30,50,1),(-30,50,1)]); gold(P, q, 3.2, 6); sph(P, 0, -6, 38, '#5a3ac0', 3.4); P.clip(topath(ov(0,-6,36,36))); P.ink([(-34,6),(-12,-8),(8,4),(34,-12)], 14, hexc('#c89aff')[:3], .5, (.3,.3), blur=4); spark(P, -4, -10, 20, (1,.95,.8)); spark(P, 16, 6, 9); spark(P, -20, 8, 7); P.light(topath(ov(-14,-26,10,6,-.6)), .85, 1); P.unclip()
@ic('f_phithang')
def _(P):
    glow(P,0,-8,62,'#fff0b0',.7); q = pth([(-15,-56),(15,-56),(23,36),(-23,36)]); P.grad(topath(q), (0,-56), (0,36), [(1,1,.9,.0),(1,.96,.7,.75),(1,.9,.5,.95)])
    may(P, 0, 40, .82, '#fff4d8', '#e8b86a'); q = pth([(0,-46,1),(24,-18),(11,-18),(11,14),(-11,14),(-11,-18),(-24,-18)]); q = np.array([(0,-46),(25,-17),(11,-17),(11,14),(-11,14),(-11,-17),(-25,-17)], float); gold(P, q, 3.4, 8); spark(P, 30, -34, 12); spark(P, -32, -22, 9)
@ic('f_dogiam')
def _(P):
    glow(P,0,4,56,'#8ad0ff',.32)
    for sg in (-1,1): q = pth([(0,-26,1),(sg*18,-36),(sg*52,-34,1),(sg*52,34,1),(sg*18,32),(0,42,1)]); P.grad(topath(q), (sg*4,-30), (sg*50,36), ['#e8d8b0','#fffaf0'] if sg < 0 else ['#d8c8a0','#fffaf0']); P.outline(q, 3.4, OL, .97)
    P.ink([(0,-26),(0,42)], 2.6, (.5,.38,.22), .7, (0,0)); ca(P, -27, -2, .38, '#ff7a4a', '#fff', 1); [P.ink([(12,y),(42,y-2)], 3.2, (.5,.4,.3), .55, (.05,.1)) for y in (-18,-6,6,18)]; P.ink([(-44,20),(-14,22)], 3.2, (.5,.4,.3), .5, (.05,.1))
@ic('f_nen')
def _(P):
    glow(P,0,0,54,'#8ad8c0',.3); q = np.array([(-50,-40),(50,-40),(50,40),(-50,40)], float); gold(P, q, 3.4, 7); q = np.array([(-40,-30),(40,-30),(40,30),(-40,30)], float); P.grad(topath(q), (0,-30), (0,30), ['#8ae8f0','#3aa0b8','#1a5a78']); P.clip(topath(q)); P.fill(topath(np.array([(-40,30),(-24,-4),(-6,16),(12,-12),(40,30)], float)), '#1f6a6a', a=.95); P.fill(topath(np.array([(-40,30),(-40,18),(0,12),(40,20),(40,30)], float)), '#d8b87a'); ca(P, 6, -10, .34, '#ff8a4a'); [P.ink([(x,28),(x-3,14),(x+2,2)], 4, hexc('#5ac86a')[:3], 1, (0,.6)) for x in (-30,-22,30)]; P.unclip(); P.outline(q, 2.6, OL, .95)
@ic('f_saoluu')
def _(P): glow(P,0,0,56,'#8ac8ff',.38); may(P, 0, -2, 1.0, '#eaf4ff', '#7aa8e0'); q = np.array([(0,-16),(19,6),(8,6),(8,34),(-8,34),(-8,6),(-19,6)], float); P.grad(topath(q), (0,-16), (0,34), ['#9af0b0','#2fae62']); P.outline(q, 3.2, OL, .97)
@ic('f_huongdan')
def _(P): glow(P,0,0,56,'#ffd88a',.38); huy(P, '#2a7a8a'); P.ink([(-13,-12),(-10,-25),(6,-27),(14,-15),(7,-4),(0,4),(0,10)], 13, OL, .95, (.05,.02), n=60); P.ink([(-13,-12),(-10,-25),(6,-27),(14,-15),(7,-4),(0,4),(0,10)], 8, (1,1,1), 1, (.05,.02), n=60); sph(P, 0, 22, 6, '#ffffff', 2.2)
@ic('f_nhatky')
def _(P):
    x,y = sachk(P, '#4a7a5a', '#d8f0c8'); q = pth(shift([(0,-16),(13,-6),(14,8),(0,22),(-14,8),(-13,-6)], x, y+2, 1, .12)); P.grad(topath(q), (x-10,y-14), (x+10,y+22), ['#ff9a7a','#d8402f','#8a1a14']); P.outline(q, 2.6, OL, .95); P.ink([(x+1,y-10),(x-2,y+20)], 2.2, OL, .9, (0,0)); sph(P, x+2, y-16, 7, '#3a3040', 2.0); [P.ink([(x+sg*11,y+k),(x+sg*21,y+k-3+(k>4)*6)], 2.6, OL, .9, (0,.4)) for sg in (-1,1) for k in (-4,4,11)]
def loa(P, x, y, s):
    T = lambda l: shift(l, x, y, s, 0); q = np.array([p[:2] for p in T([(-40,-14),(-20,-14),(6,-38),(6,38),(-20,14),(-40,14)])], float); P.grad(topath(q), tuple(T([(-30,-34)])[0][:2]), tuple(T([(6,38)])[0][:2]), ['#fff6d0','#f0c050','#a86a20']); P.vol(topath(q), 8*s, .45, .4); P.outline(q, 3.4, OL, .97)
@ic('f_amthanh')
def _(P): glow(P,0,0,54,'#ffd88a',.35); loa(P, -6, 0, 1.0); [(P.ink([(math.cos(a)*r+2,math.sin(a)*r) for a in np.linspace(-.75,.75,9)], 9, OL, .95, (.1,.1)), P.ink([(math.cos(a)*r+2,math.sin(a)*r) for a in np.linspace(-.75,.75,9)], 5, hexc('#8ae6ff')[:3], 1, (.1,.1))) for r in (20,34,47)]
@ic('f_nhac')
def _(P): glow(P,0,0,56,'#c08aff',.42); c = '#a86af0'; [P.ink(l, w, k, a, (0,0), raw=True) for w,k,a in ((13,OL,.97),(7.5,lt(c,.35)[:3],1)) for l in ([(-16,28),(-16,-32)], [(32,18),(32,-42)])]; q = np.array([(-22,-36),(38,-50),(38,-30),(-22,-16)], float); P.grad(topath(q), (-22,-46), (38,-20), [lt(c,.6), c, dk(c,.3)]); P.outline(q, 3.4, OL, .97); [sph(P, x, y, 14, c, 3.2) for x,y in ((-26,32),(22,22))]
@ic('f_chop')
def _(P): glow(P,0,0,60,'#ffe84a',.5); tia(P, -2, 0, 1.2)
@ic('f_ren')
def _(P):
    glow(P,0,0,56,'#ff9a4a',.38); q = pth([(-46,14,1),(-26,10),(-26,4,1),(44,4,1),(44,16),(20,22),(16,34),(28,48,1),(-22,48,1),(-10,34),(-14,24),(-36,22)]); P.grad(topath(q), (-20,4), (20,48), ['#c8d4e4','#6a7a90','#2f3a4c']); P.vol(topath(q), 8, .45, .4); P.outline(q, 3.4, OL, .97); T = lambda l: shift(l, 6, -16, 1, -.75); P.ink(T([(0,-10),(0,46)]), 11, OL, .97, (0,0)); P.ink(T([(0,-10),(0,45)]), 6.4, hexc('#b87a42')[:3], 1, (0,0)); q = np.array([p[:2] for p in T([(-24,-28),(24,-28),(24,-4),(-24,-4)])], float); P.grad(topath(q), tuple(q[0]), tuple(q[2]), ['#fff2c8','#e0a848','#8a5420']); P.vol(topath(q), 7, .45, .4); P.outline(q, 3.2, OL, .97); [spark(P, x, y, r, (1,.9,.5)) for x,y,r in ((-22,-4,13),(-38,-18,8),(-8,-14,7))]
def ruong(P, x, y, s, mo=False):
    T = lambda l: [p[:2] for p in shift(l, x, y, s, 0)]; c = '#a86a34'; m = max(.7,s)
    q = np.array(T([(-42,-4),(42,-4),(40,40),(-40,40)]), float); P.grad(topath(q), tuple(q[0]), tuple(q[2]), [lt(c,.35), c, dk(c,.45)]); P.outline(q, 3.4*m, OL, .97)
    if mo: glow(P, x, y-8*s, 44*s, '#fff0a0', .9)
    q = pth([(p[0],p[1],1) if i in (0,4) else p for i,p in enumerate(T([(-44,-4),(-42,-26),(0,-38),(42,-26),(44,-4)]))]); P.grad(topath(q), tuple(T([(-20,-36)])[0]), tuple(T([(20,-2)])[0]), [lt(c,.5), c, dk(c,.35)]); P.vol(topath(q), 8*s, .4, .35); P.outline(q, 3.4*m, OL, .97)
    for x0 in (-28,28): q = np.array(T([(x0-6,-32),(x0+6,-32),(x0+6,40),(x0-6,40)]), float); gold(P, q, 2.4*m, 4)
    q = np.array(T([(-44,-8),(44,-8),(44,2),(-44,2)]), float); gold(P, q, 2.6*m, 4); q = pth(T([(-9,-10),(9,-10),(9,8),(0,14),(-9,8)])); gold(P, q, 2.6*m, 4); z = T([(0,1)])[0]; P.fill(topath(ov(z[0],z[1],2.6*s,3.6*s)), (.12,.05,.03))
@ic('f_kho')
def _(P): glow(P,0,2,58,'#ffd35a',.4); ruong(P, 0, 0, 1.08); spark(P, 24, -28, 13)
@ic('f_quantri')
def _(P):
    glow(P,0,0,56,'#a8c8ff',.35); q = np.array([(math.cos(a)*r, math.sin(a)*r) for k in range(8) for a,r in ((k*.7854-.24,34),(k*.7854-.17,49),(k*.7854+.17,49),(k*.7854+.24,34))]); P.grad(topath(q), (-30,-36), (32,38), ['#f0f6ff','#9ab0cc','#4a5a78']); P.vol(topath(q), 9, .5, .45); P.outline(q, 3.4, OL, .97); q = ov(0,0,17,17); P.fill(topath(q), '#1a2a3a'); P.outline(q, 3.0, OL, .95); sph(P, 0, 0, 9, '#ffcf4a', 2.2)
@ic('f_capnhat')
def _(P): huy(P, '#2f9a5a'); q = np.array([(0,28),(22,4),(9,4),(9,-26),(-9,-26),(-9,4),(-22,4)], float); P.grad(topath(q), (0,-26), (0,28), ['#ffffff','#d8ffe4']); P.outline(q, 3.2, OL, .95)
@ic('f_tongbang')
def _(P):
    glow(P,0,0,62,'#ffd35a',.55)
    for sg in (-1,1):
        for k in range(6): a = .35+k*.42; leaf(P, sg*math.sin(a)*42, 8+math.cos(a)*38, 24, 13, sg*(math.pi-a-.95)*1.0, '#ffcf4a', 2.0, False)
    q = pth([(-30,20,1),(-36,-16,1),(-18,-2),(0,-34,1),(18,-2),(36,-16,1),(30,20,1),(0,25)]); gold(P, q, 3.4, 8); [sph(P, x, y, r, '#ff4a5a', 1.8) for x,y,r in ((-36,-18,4.5),(0,-38,6),(36,-18,4.5))]; sph(P, 0, 12, 6, '#5ad0ff', 1.8)
# ------- thanh dưới, dấu hiệu -------
@ic('t_detu')
def _(P): glow(P,0,0,58,'#ff9a5a',.35); ca(P, 4, 2, 1.0, '#ff7a3a', '#fff6ea'); [P.outline(ov(x,y,r,r), 2.6, (.85,1,1), .85, lo=1) for x,y,r in ((44,-30,6),(34,-44,4),(52,-44,3))]
@ic('t_ket')
def _(P): glow(P,0,0,60,'#ff8ab8',.45); ca(P, -18, 22, .66, '#ff7a4a', '#fff4e4', 1); ca(P, 20, 16, .66, '#5a9af0', '#eaf4ff', -1); tim(P, 0, -26, .72)
@ic('t_shop')
def _(P):
    glow(P,0,2,56,'#ffcf7a',.38); P.ink([(-20,-16),(-18,-44),(18,-44),(20,-16)], 10, OL, .97, (0,0)); P.ink([(-20,-16),(-18,-43),(18,-43),(20,-16)], 5.6, hexc('#ffd86a')[:3], 1, (0,0)); q = np.array([(-38,-18),(38,-18),(46,48),(-46,48)], float); P.grad(topath(q), (-30,-18), (30,48), ['#ff9a7a','#e0463a','#9a1f28']); P.vol(topath(q), 11, .4, .4); P.outline(q, 3.4, OL, .97); ca(P, 4, 18, .56, '#ffe07a', '#ffffff')
@ic('t_map')
def _(P):
    glow(P,0,0,56,'#8ae0b0',.35)
    for i,(x0,x1,dy0,dy1,c) in enumerate(((-50,-17,8,-6,'#e8f4d0'),(-17,17,-6,8,'#c8e0a8'),(17,50,8,-6,'#e8f4d0'))): q = np.array([(x0,-40+dy0),(x1,-40+dy1),(x1,36+dy1),(x0,36+dy0)], float); P.grad(topath(q), (x0,-40), (x1,40), [lt(c,.4), c, dk(c,.22)]); P.outline(q, 3.2, OL, .97)
    P.ink([(-38,26),(-26,10),(-8,14),(6,0),(24,8)], 4, hexc('#e0503a')[:3], .95, (.05,.05)); q = pth([(28,-34),(42,-22),(40,-6),(28,12,1),(16,-6),(14,-22)]); P.grad(topath(q), (18,-34), (38,10), ['#ff9a8a','#e0302a','#8a1420']); P.outline(q, 3.2, OL, .97); sph(P, 28, -18, 6, '#ffffff', 1.8)
@ic('u_dong')
def _(P): [P.ink(l, w, k, 1, (0,0), raw=True) for w,k in ((19,OL),(12,(1,.97,.9))) for l in ([(-26,-26),(26,26)], [(26,-26),(-26,26)])]
@ic('u_lui')
def _(P): [P.ink([(16,-30),(-16,0),(16,30)], w, k, 1, (0,0), raw=True) for w,k in ((20,OL),(13,(1,.97,.9)))]
@ic('u_toi')
def _(P): [P.ink([(-16,-30),(16,0),(-16,30)], w, k, 1, (0,0), raw=True) for w,k in ((20,OL),(13,(1,.97,.9)))]
@ic('u_khoa')
def _(P): P.ink([(-20,-4),(-20,-30),(0,-44),(20,-30),(20,-4)], 15, OL, .97, (0,0)); P.ink([(-20,-4),(-20,-30),(0,-43),(20,-30),(20,-4)], 8.5, hexc('#c8d4e4')[:3], 1, (0,0)); q = pth([(-34,-6),(34,-6),(36,18),(34,42),(-34,42),(-36,18)]); gold(P, q, 3.6, 10); P.fill(topath(ov(0,12,7,7)), (.2,.1,.05)); P.fill(topath(np.array([(-4,14),(4,14),(6,30),(-6,30)], float)), (.2,.1,.05))
@ic('u_ok')
def _(P): tich(P, 0, 0, 2.1, '#5ae88a', 7)
@ic('u_qua')
def _(P):
    glow(P,0,0,58,'#ff8a8a',.38); q = np.array([(-38,-6),(38,-6),(38,46),(-38,46)], float); P.grad(topath(q), (-30,-6), (30,46), ['#ff8a7a','#d8302f','#8a1424']); P.outline(q, 3.4, OL, .97); q = np.array([(-44,-20),(44,-20),(44,-2),(-44,-2)], float); P.grad(topath(q), (0,-20), (0,-2), ['#ffa08a','#d8383a']); P.outline(q, 3.4, OL, .97); q = np.array([(-8,-20),(8,-20),(8,46),(-8,46)], float); gold(P, q, 2.4, 4)
    for sg in (-1,1): q = pth([(0,-20,1),(sg*10,-42),(sg*32,-46),(sg*34,-26),(sg*14,-18)]); gold(P, q, 3.0, 6)
    sph(P, 0, -22, 7, '#ffe08a', 2.4)
@ic('u_gio')
def _(P): huy(P, '#e8eef6'); q = ov(0,0,38,38,0,60); P.rgrad(topath(q), (-10,-12), 56, ['#ffffff','#f0f4fa','#b8c4d4']); P.outline(q, 2.2, OL, .8); [P.ink([(math.sin(a)*29,-math.cos(a)*29),(math.sin(a)*34,-math.cos(a)*34)], 3, OL, .8, (0,0)) for a in np.linspace(0,2*math.pi,13)[:-1]]; P.ink([(0,2),(0,-24)], 5, OL, .95, (0,.1)); P.ink([(0,0),(17,8)], 5, hexc('#d8382e')[:3], 1, (0,.1)); sph(P, 0, 0, 5, '#ffcf4a', 1.8)
@ic('u_canh')
def _(P): glow(P,0,0,56,'#ff5a4a',.5); sph(P, 0, 0, 42, '#f0382f', 3.6); P.ink([(0,-24),(0,6)], 13, (1,1,1), 1, (0,.05)); sph(P, 0, 22, 6.5, '#ffffff', 0, hl=0)
@ic('u_len')
def _(P): glow(P,0,0,56,'#6aff9a',.45); [ (lambda q: (P.grad(topath(q), (0,y-24), (0,y+22), ['#d8ffd8','#4ae07a','#1a9a48']), P.outline(q, 3.4, OL, .97)))(np.array([(0,y-26),(36,y+8),(36,y+22),(0,y-8),(-36,y+22),(-36,y+8)], float)) for y in (20,-12)]
@ic('u_so')
def _(P): glow(P,0,0,56,'#ff4a4a',.4); q = pth([(0,-44),(30,-36),(42,-10),(34,12),(22,18),(22,38),(-22,38),(-22,18),(-34,12),(-42,-10),(-30,-36)]); P.grad(topath(q), (-20,-44), (20,38), ['#ffffff','#e8e0d0','#a89a88']); P.vol(topath(q), 13, .4, .4); P.outline(q, 3.4, OL, .97); [P.fill(topath(ov(x,-6,11,12)), (.12,.04,.08)) for x in (-16,16)]; [glow(P, x, -5, 8, '#ff3a2a', .95) for x in (-16,16)]; P.fill(topath(np.array([(0,4),(6,15),(-6,15)], float)), (.12,.04,.08)); [P.ink([(x,24),(x,37)], 3, (.12,.04,.08), .85, (0,0)) for x in (-10,0,10)]
@ic('u_tu')
def _(P):
    glow(P,0,0,56,'#6ad8ff',.4)
    for k in (0,1):
        a0 = k*math.pi-.5; pts = [(math.cos(a0+t*2.2)*34, math.sin(a0+t*2.2)*34) for t in np.linspace(0,1,14)]; P.ink(pts, 17, OL, .97, (0,0)); 
    for k in (0,1):
        a0 = k*math.pi-.5; pts = [(math.cos(a0+t*2.2)*34, math.sin(a0+t*2.2)*34) for t in np.linspace(0,1,14)]; P.ink(pts, 10.5, hexc('#7ae0ff')[:3], 1, (0,0)); T = lambda l: [p[:2] for p in shift(l, pts[-1][0], pts[-1][1], 1, a0+2.2+math.pi)]; q = np.array(T([(-16,-3),(16,-3),(0,-23)]), float); P.grad(topath(q), tuple(q[0]), tuple(q[2]), ['#7ae0ff','#c8f6ff']); P.outline(q, 3.2, OL, .97)
@ic('u_nhanh')
def _(P): glow(P,0,0,54,'#ffd86a',.4); [ (lambda q: (P.grad(topath(q), (x-10,-30), (x+20,30), ['#fff6c8','#ffc83a','#d88a1a']), P.outline(q, 3.4, OL, .97)))(np.array([(x-20,-34),(x+22,0),(x-20,34)], float)) for x in (-16,20)]
@ic('u_but')
def _(P):
    glow(P,0,0,54,'#ffd86a',.36); q = np.array(shift([(-8,-46),(8,-46),(8,12),(-8,12)], 4, -4, 1, .72))[:, :2]; P.grad(topath(q), tuple(q[0]), tuple(q[1]), ['#ffb07a','#d8482e','#8a1c1c']); P.outline(q, 3.2, OL, .97); q = np.array(shift([(-9,8),(9,8),(9,18),(-9,18)], 4, -4, 1, .72))[:, :2]; gold(P, q, 2.8, 3)
    q = np.array(shift([(-9,18),(-13,30),(0,54),(13,30),(9,18)], 4, -4, 1, .72))[:, :2]; q = pth([tuple(a) for a in q]); P.grad(topath(q), tuple(q[0]), tuple(q[len(q)//2]), ['#fff6e0','#d8c8a8','#2a2230']); P.outline(q, 3.0, OL, .97)
@ic('u_sao')
def _(P): glow(P,0,0,58,'#ffd35a',.45); saom(P, 0, 2, 48)
@ic('u_mua')
def _(P): glow(P,0,0,54,'#6aff9a',.4); huy(P, '#2f9a5a'); [P.ink(l, w, k, 1, (0,0), raw=True) for w,k in ((17,OL),(10.5,(1,1,1))) for l in ([(-21,0),(21,0)], [(0,-21),(0,21)])]
# ------- nghiên cứu, động phủ, trợ thủ -------
@ic('rs_qc')
def _(P): glow(P,0,0,56,'#ffb86a',.38); q = pth([(-40,-10,1),(-22,-12),(26,-40,1),(34,-10),(26,30,1),(-22,10),(-40,8,1)]); P.grad(topath(q), (-20,-36), (20,28), ['#ffd8a0','#f08a3a','#a84a1a']); P.vol(topath(q), 10, .45, .4); P.outline(q, 3.4, OL, .97); q = ov(28,-5,9,34,-.05); P.grad(topath(q), (22,-36), (34,28), ['#fff0c8','#d89a4a']); P.outline(q, 3.2, OL, .97); P.ink([(-24,10),(-18,40)], 11, OL, .97, (0,0)); P.ink([(-24,10),(-18,39)], 6, hexc('#c86a2a')[:3], 1, (0,0)); [P.ink([(44,y),(56,y*1.35)], 4.4, hexc('#ffe39a')[:3], .95, (.1,.5)) for y in (-24,-5,14)]
@ic('rs_dd')
def _(P): glow(P,0,0,54,'#d8ae78',.3); q = pth([(-44,-10,1),(-14,-22),(18,-14),(44,-24,1),(44,42,1),(-44,42,1)]); P.clip(topath(q)); [P.fill(topath(pth([(-60,y,1),(-20,y-9),(16,y+4),(60,y-8,1),(60,60,1),(-60,60,1)])), c) for y,c in ((-14,'#6ab85a'),(-2,'#c89a5a'),(12,'#9a6a3e'),(27,'#5a4438'))]; [crystal(P, x, y, .22, r, c) for x,y,r,c in ((-18,22,.3,'#5ad8ff'),(16,30,-.4,'#ffcf4a'),(28,12,.2,'#c88aff'))]; P.unclip(); P.outline(q, 3.4, OL, .97); cuoc(PShift(P, 8, -20, .62), 0, 0, 1.0)
@ic('rs_mt')
def _(P): glow(P,0,0,58,'#5ab4ff',.42); khien(P, 0, 0, 1.0, '#3a8ad8'); tich(P, 0, 0, 1.1, '#ffffff')
@ic('rs_dt')
def _(P):
    glow(P,0,0,56,'#c08aff',.42); t = np.linspace(-1,1,20); [P.ink([(-math.sin(y*.075)*26,y),(math.sin(y*.075)*26,y)], 4.4, hexc(c)[:3], 1, (0,0)) for y,c in zip(np.linspace(-44,44,9), ('#ff8a7a','#ffd35a','#7ae08a','#6fc8ff')*3)]
    for sg,c in ((1,'#8a5af0'),(-1,'#f05aa8')): pts = [(sg*math.sin(k*50*.075)*26, k*50) for k in t]; P.ink(pts, 13, OL, .97, (0,0), n=70); P.ink(pts, 8, hexc(c)[:3], 1, (0,0), n=70); P.ink(np.array(pts)+[-1.5,-1], 2.4, lt(c,.6)[:3], .8, (.05,.05), raw=True, n=70)
# ------- thêm cho giao diện mới -------
@ic('u_nuoc')
def _(P): glow(P,0,4,56,'#6ad8ff',.5); giot(P, 0, 6, 1.0)
@ic('u_set')
def _(P): glow(P,0,0,60,'#ffe27a',.6); q = np.array([(10,-50),(-30,6),(-4,6),(-12,50),(32,-12),(6,-12),(20,-50)], float); P.grad(topath(q), (-20,-50), (16,50), ['#fffbe0','#ffd23a','#f08a1a']); P.vol(topath(q), 8, .4, .4); P.outline(q, 3.8, OL, .97)
@ic('u_tha')
def _(P):
    glow(P,0,0,58,'#ffcf7a',.4); T = lambda l: [p[:2] for p in shift(l, -4, -14, 1, .62)]
    q = pth([(*p, *([1] if i in (0,1) else [])) for i,p in enumerate(T([(-40,-10),(40,-10),(30,16),(12,26),(-12,26),(-30,16)]))]); P.grad(topath(q), tuple(q[0]), tuple(q[len(q)//2]), ['#a8d8e8','#4a86a8','#234a68']); P.vol(topath(q), 9, .45, .4); P.outline(q, 3.4, OL, .97)
    q = pth(T([(-40,-10),(-20,-20),(20,-20),(40,-10),(20,-3),(-20,-3)])); P.grad(topath(q), tuple(q[0]), tuple(q[len(q)//2]), ['#d8a068','#a8683a','#7a4422']); P.outline(q, 2.6, OL, .95)
    for x,y,r in ((26,18,7),(38,30,6),(22,36,6.5),(34,46,5),(12,50,4.5),(44,14,5)): sph(P, x, y, r, '#c88a4a', 2.0)
@ic('noan')
def _(P):
    glow(P,0,2,60,'#ffe8a8',.5); q = pth([(0,-48),(24,-26),(34,8),(24,38),(0,48),(-24,38),(-34,8),(-24,-26)]); P.rgrad(topath(q), (-12,-16), 74, ['#ffffff','#fff2cc','#f0cc88','#b8804a'], [0,.35,.7,1]); P.clip(topath(q))
    [P.fill(topath(ov(x,y,r,r*.8,.4)), c, a=.75) for x,y,r,c in ((16,-14,7,'#7ad0b8'),(-16,8,9,'#7ad0b8'),(12,22,10,'#7ad0b8'),(-8,-26,5,'#7ad0b8'),(-20,32,6,'#7ad0b8'))]; P.unclip(); P.vol(topath(q), 15, .5, .4); P.outline(q, 3.6, OL, .97); P.light(topath(ov(-11,-22,6,12,.4)), .85, 2)
@ic('nd_benh')
def _(P): glow(P,0,0,56,'#8ae06a',.4); sph(P, 0, 0, 42, '#9ad05a', 3.6); [P.ink(l, 5, OL, .95, (.1,.1)) for l in ([(-24,-14),(-10,-6)],[(-24,-2),(-10,-6)],[(24,-14),(10,-6)],[(24,-2),(10,-6)])]; P.ink([(-18,22),(-9,14),(0,22),(9,14),(18,22)], 5, OL, .95, (.05,.05))
@ic('xa0')
def _(P):
    glow(P,0,4,58,'#ff9ab8',.4); q = pth([(-50,48,1),(-30,34),(0,30),(30,34),(50,48,1)]); P.grad(topath(q), (0,30), (0,50), ['#e8d0a0','#a88a5a']); P.outline(q, 3.0, OL, .95)
    def nh(pts, w, c):
        P.ink(pts, w+5, OL, .97, (0,.15)); P.ink(pts, w, hexc(c)[:3], 1, (0,.15)); P.ink(np.array(spl(pts))+[-w*.18,-w*.1], w*.28, lt(c,.6)[:3], .8, (.1,.2), raw=True)
    nh([(-14,38),(-20,10),(-36,-8)], 9, '#ff7a9a'); nh([(-19,14),(-12,-10),(-18,-34)], 9, '#ff7a9a'); nh([(-13,-4),(0,-20),(0,-38)], 8, '#ff7a9a'); nh([(18,38),(20,14),(36,-4),(40,-22)], 8, '#ffb04a'); nh([(20,16),(14,-6),(22,-24)], 7.5, '#ffb04a'); nh([(4,40),(4,22),(-4,8)], 7, '#b88aff')
@ic('xa1')
def _(P):
    glow(P,0,4,58,'#7ab8d8',.38); P.ink([(4,20),(-8,-44)], 9, OL, .97, (0,0)); P.ink([(4,20),(-8,-43)], 4.6, hexc('#a8743e')[:3], 1, (0,0)); q = pth([(-8,-40,1),(26,-30,1),(18,-14),(28,-2,1),(0,4,1)]); P.grad(topath(q), (-8,-40), (26,4), ['#f4ead0','#c8b890','#8a7a5a']); P.outline(q, 2.8, OL, .95)
    q = pth([(-48,2,1),(-30,14),(20,16),(48,-2,1),(40,28),(26,42,1),(-26,42,1),(-42,26)]); P.grad(topath(q), (-20,4), (10,44), ['#c88a4e','#8a5428','#4a2a14']); P.clip(topath(q)); [P.ink([(-60,y),(0,y+8),(60,y-4)], 2.2, (.18,.09,.04), .7, (0,0)) for y in (14,23,32)]; P.fill(topath(ov(14,28,8,6,.3)), (.05,.05,.09)); P.unclip(); P.vol(topath(q), 9, .4, .4); P.outline(q, 3.6, OL, .97)
    q = pth([(-54,50,1),(-24,40),(10,44),(54,50,1)]); P.grad(topath(q), (0,40), (0,52), ['#d8c08a','#9a8252']); P.outline(q, 2.4, OL, .9)
@ic('xa2')
def _(P):
    glow(P,0,0,60,'#6a5aff',.45); q = ov(0,0,46,46,0,60); P.rgrad(topath(q), (0,8), 48, ['#02020a','#0c1038','#2a3a8a','#5a86d8'], [0,.4,.75,1]); P.outline(q, 3.8, OL, .97); P.clip(topath(q))
    for r,a in ((38,.5),(29,.6),(20,.7)): P.outline(ov(3,5,r,r*.92,.3,60), 2.2, hexc('#8fc8ff')[:3], a, lo=.2)
    P.unclip(); [(glow(P, x, 6, 13, '#ff5a4a', .9), P.fill(topath(ov(x, 6, 6, 3.6, sg*.35)), '#ffd84a')) for x,sg in ((-11,1),(12,-1))]; [glow(P, x, y, r, '#a8e8ff', .9) for x,y,r in ((-26,-22,6),(24,-26,5),(30,20,5),(-20,30,4))]
IC['dl_lm'] = IC['f_canhgioi']; IC['dl_tb'] = IC['f_kho']
@ic('dl_dv')
def _(P): glow(P,0,0,56,'#ff8a6a',.36); huy(P, '#7a2a24'); kiem(P, 1, 0, .74, .78); kiem(P, -1, 0, .74, -.78, chuoi='#2a5a8a')
@ic('dl_al')
def _(P): glow(P,0,-4,60,'#ffc8e0',.5); q = pth([(-40,24),(40,24),(48,48,1),(-48,48,1)]); P.grad(topath(q), (-30,24), (30,48), ['#dcecff','#8aa8c8','#4a6484']); P.outline(q, 3.4, OL, .97); q = ov(0,24,40,10); P.grad(topath(q), (0,14), (0,34), ['#ffffff','#a8c4e0']); P.outline(q, 3.0, OL, .97); trung(P, 0, -8, .82, '#ffe8f4', '#ff9ac8'); spark(P, 26, -30, 12)
@ic('dl_tc')
def _(P): glow(P,0,0,60,'#8a9aff',.5); q = ov(0,0,46,46,0,60); gold(P, q, 3.4, 8); q = ov(0,0,37,37,0,60); P.rgrad(topath(q), (0,0), 44, ['#3a4ab8','#1f2a78','#101440']); P.outline(q, 2.4, OL, .9); pt = [(-22,-14),(-6,-24),(10,-10),(24,-16),(16,12),(-4,20),(-18,8)]; [P.ink([pt[i],pt[i+1]], 1.6, hexc('#bcd0ff')[:3], .7, (0,0)) for i in range(6)]; [spark(P, x, y, 8 if i%2 else 11) for i,(x,y) in enumerate(pt)]; P.outline(ov(0,0,46,16,.6), 3.4, hexc('#ffd86a')[:3], .9, lo=1)
@ic('pt_oc')
def _(P):
    glow(P,0,4,54,'#ffcf7a',.25); q = pth([(-50,44,1),(-40,30),(-10,30),(20,26),(34,4),(44,-2),(52,8),(48,30),(36,44,1)]); P.grad(topath(q), (0,0), (10,44), ['#fff0c0','#f0c87a','#b8803a']); P.vol(topath(q), 9, .4, .4); P.outline(q, 3.4, OL, .97); [(P.ink([(x,2),(x+dx,-18)], 6, OL, .95, (0,0)), P.ink([(x,2),(x+dx,-17)], 3, hexc('#f0c87a')[:3], 1, (0,0)), sph(P, x+dx, -20, 6, '#ffffff', 2.0, hl=0), P.fill(topath(ov(x+dx+1,-20,2.8,3.4)), OL)) for x,dx in ((38,-3),(48,5))]; P.ink([(42,20),(47,22),(51,19)], 2.4, (.4,.2,.1), .85)
    sph(P, -12, 6, 34, '#d8743a', 3.4); P.clip(topath(ov(-12,6,33,33))); P.ink([(-12+math.cos(t*13)*(2+t*32), 6+math.sin(t*13)*(2+t*32)) for t in np.linspace(0,1,50)], 5.4, dk('#d8743a',.5)[:3], .75, (.05,.05), n=120); P.unclip(); q = pth([(-40,-22),(-28,-42),(-2,-46),(18,-30),(20,-20),(-10,-26)]); gold(P, q, 3.2, 7); sph(P, -4, -40, 7, '#fff8c8', 2.4); glow(P, -4, -40, 16, '#fff8c0', .7)
@ic('pt_rua')
def _(P):
    glow(P,0,4,54,'#8ae0a0',.25); [ (lambda q: (P.grad(topath(q), (x,20), (x,48), ['#b8e87a','#5a9a3a']), P.outline(q, 3.0, OL, .96)))(pth([(x-10,22),(x+10,22),(x+13,46),(x-13,46)])) for x in (-30,16)]; q = pth([(26,16),(32,-8),(46,-14),(56,-2),(54,14),(38,24)]); P.grad(topath(q), (30,-12), (50,22), ['#d8f8a0','#8ac84a','#4a8a2a']); P.vol(topath(q), 8, .4, .35); P.outline(q, 3.2, OL, .97); sph(P, 46, -2, 4.6, '#ffffff', 1.6, hl=0); P.fill(topath(ov(47.4,-2,2.4,3)), OL); P.ink([(44,12),(50,12),(54,8)], 2.4, OL, .85); q = pth([(-50,24,1),(-46,-4),(-22,-28),(8,-28),(30,-6),(34,24,1),(-8,30)]); P.grad(topath(q), (-26,-26), (16,28), ['#7ad8a0','#2f8a5a','#14503a']); P.clip(topath(q)); [ (lambda h: (P.grad(topath(h), (x,y-12), (x,y+12), ['#a8f0c0','#4aa874']), P.outline(h, 2.4, dk('#2f8a5a',.6)[:3], .9)))(np.array([(x+math.cos(k*1.047)*13,y+math.sin(k*1.047)*13) for k in range(6)])) for x,y in ((-8,-8),(-30,4),(14,4),(-8,16),(-30,28),(14,28))]; P.unclip(); P.vol(topath(q), 14, .4, .45); P.outline(q, 3.4, OL, .97); P.ink([(-50,24),(-8,31),(34,24)], 6, hexc('#ffe39a')[:3], .95, (.03,.03)); q = np.array([(-14,-42),(4,-42),(4,-26),(-14,-26)], float); P.fill(topath(q), '#ffffff'); P.outline(q, 2.6, OL, .95); chu_thap(P, -5, -34, 6)
@ic('pt_muc')
def _(P):
    glow(P,0,0,56,'#c08aff',.35)
    for i,x in enumerate((-26,-13,0,13,26)): pts = [(x*.7,10),(x*1.1,28),(x*1.5+(-1)**i*5,42),(x*1.4+(-1)**i*12,54)]; P.ink(pts, 13, OL, .97, (0,.5)); P.ink(pts, 8, hexc('#b070e8')[:3], 1, (0,.5))
    for sg in (-1,1): q = pth([(sg*18,-24,1),(sg*42,-22),(sg*34,-4),(sg*20,0)]); P.grad(topath(q), (sg*18,-22), (sg*38,-4), ['#d8a8ff','#9a5ad8']); P.outline(q, 3.0, OL, .96)
    q = pth([(0,-54,1),(20,-28),(28,-2),(22,16),(0,22),(-22,16),(-28,-2),(-20,-28)]); P.grad(topath(q), (-16,-48), (18,20), ['#ecd0ff','#b070e8','#6a34a0']); P.vol(topath(q), 13, .45, .45); P.outline(q, 3.4, OL, .97); [(sph(P, x, 2, 8.5, '#ffffff', 2.2, hl=0), P.fill(topath(ov(x+1.2,3,4,5)), OL), P.light(topath(ov(x-1.4,0,1.7,1.7)), 1, .2)) for x in (-11,11)]; [P.ink([(sg*20,-12),(sg*5,-6)], 4, OL, .95, (0,.2)) for sg in (-1,1)]
@ic('pt_cua')
def _(P):
    glow(P,0,4,54,'#ff8a6a',.28); [ (P.ink([(sg*22,22+k*7),(sg*(38+k*3),24+k*6),(sg*(44+k*2),38+k*5)], 7.5, OL, .96, (0,.4)), P.ink([(sg*22,22+k*7),(sg*(38+k*3),24+k*6),(sg*(44+k*2),37+k*5)], 4, hexc('#e85a3a')[:3], 1, (0,.4))) for sg in (-1,1) for k in range(3)]
    for sg in (-1,1): P.ink([(sg*24,8),(sg*40,-4),(sg*38,-18)], 12, OL, .97, (0,0)); P.ink([(sg*24,8),(sg*39,-4),(sg*37,-18)], 7.4, hexc('#f0683f')[:3], 1, (0,0)); q = pth([(sg*34,-16),(sg*22,-30),(sg*24,-48,1),(sg*34,-36),(sg*42,-52,1),(sg*54,-34),(sg*48,-18)]); P.grad(topath(q), (sg*26,-46), (sg*46,-16), ['#ffb08a','#f0583a','#a82a1a']); P.vol(topath(q), 7, .4, .4); P.outline(q, 3.2, OL, .97)
    q = pth([(-34,14),(-26,-6),(0,-14),(26,-6),(34,14),(24,34),(0,40),(-24,34)]); P.grad(topath(q), (-20,-12), (20,40), ['#ffb890','#f0603a','#a82a1a']); P.vol(topath(q), 13, .45, .45); P.outline(q, 3.4, OL, .97); [(P.ink([(x,-6),(x,-20)], 6, OL, .95, (0,0)), P.ink([(x,-6),(x,-19)], 3, hexc('#f0683f')[:3], 1, (0,0)), sph(P, x, -22, 7, '#ffffff', 2.2, hl=0), P.fill(topath(ov(x+.8,-22,3.2,4)), OL)) for x in (-11,11)]; P.ink([(-12,18),(0,25),(12,18)], 3.4, OL, .9)
# ------- bản 1.17: chương truyện, boss thế giới, niết bàn -------
def vay_rong(P, x, y, r, a, c, vien_=2.6):
    T = lambda l: shift(l, x, y, r/20, a); q = pth(T([(-15,-14,1),(0,-19),(15,-14,1),(17,2),(9,15),(0,23,1),(-9,15),(-17,2)])); g = T([(-10,-18),(10,22)]); P.grad(topath(q), tuple(g[0][:2]), tuple(g[1][:2]), [lt(c,.7), c, dk(c,.5)]); P.vol(topath(q), r*.3, .5, .5); P.clip(topath(q))
    P.ink(T([(0,-18),(0,20)]), r*.10, dk(c,.6)[:3], .6, (.1,.4)); [P.ink(T([(0,-8+k*8),(s_*8,-13+k*8),(s_*16,-14+k*8)]), r*.07, dk(c,.6)[:3], .5, (.1,.5)) for k in range(3) for s_ in (-1,1)]
    P.light(topath(np.array(T([(-11,-13),(-3,-15),(-5,6),(-11,2)]))), .55, r*.05); P.unclip(); P.outline(q, vien_, OL, .97)
@ic('lan')
def _(P): glow(P,0,0,62,'#ffd86a',.75); vay_rong(P, 0, -4, 41, 0, '#ffbe36', 3.4); spark(P, 26, -34, 15)
@ic('t_hanh')
def _(P):
    glow(P,0,0,60,'#ffd35a',.45); q = np.array([(-40,-34),(40,-34),(40,34),(-40,34)], float); P.grad(topath(q), (-30,-34), (30,34), ['#fff6dc','#f0d8a0','#c09a58']); P.vol(topath(q), 9, .35, .35)
    P.ink([(-30,22),(-20,10),(-6,18),(4,24),(20,14),(30,20)], 3.6, hexc('#c8502e')[:3], .9, (.05,.05)); P.ink([(-30,-20),(-14,-24)], 2.6, hexc('#a8824a')[:3], .8, (.1,.4)); P.ink([(16,-24),(31,-19)], 2.6, hexc('#a8824a')[:3], .8, (.1,.4)); P.outline(q, 3.2, OL, .97)
    for sg in (-1,1): q = pth([(sg*33,-46,1),(sg*50,-46,1),(sg*52,0),(sg*50,46,1),(sg*33,46,1),(sg*31,0)]); P.grad(topath(q), (sg*31,0), (sg*52,0), ['#c84a32','#f08a5a','#8a2418']); P.outline(q, 3.4, OL, .97); [sph(P, sg*41.5, y, 7, '#ffcf4a', 2.4) for y in (-48,48)]
    glow(P, 0, -4, 34, '#ffe08a', .9); vay_rong(P, 0, -5, 23, 0, '#ffbe36', 3.0)
@ic('f_thegioi')
def _(P):
    glow(P,0,0,62,'#ff3a2a',.6)
    for sg in (-1,1): q = pth([(sg*14,-20,1),(sg*30,-30),(sg*44,-44),(sg*46,-58,1),(sg*56,-40),(sg*48,-18),(sg*28,-4,1)]); P.grad(topath(q), (sg*44,-56), (sg*20,-8), ['#fff0d0','#d8a86a','#6a3a24']); P.outline(q, 3.2, OL, .97); [P.ink([(sg*(27+k*6),-28-k*7),(sg*(36+k*6),-16-k*8)], 2.2, OL, .55, (.1,.3)) for k in range(3)]; q = pth([(sg*30,2,1),(sg*52,-10,1),(sg*46,8),(sg*56,20,1),(sg*32,24,1)]); P.grad(topath(q), (sg*30,0), (sg*54,20), ['#ff7a4a','#8a1a14']); P.outline(q, 3.0, OL, .96)
    q = pth([(-32,-14),(-20,-32),(0,-26,1),(20,-32),(32,-14),(34,10),(22,30),(12,46),(0,52),(-12,46),(-22,30),(-34,10)]); P.rgrad(topath(q), (-8,-16), 74, ['#6a4a72','#2c1a34','#120810']); P.vol(topath(q), 11, .5, .5); P.outline(q, 3.6, OL, .98); q = pth([(0,-24,1),(7,-10),(4,14),(-4,14),(-7,-10)]); P.grad(topath(q), (0,-24), (0,14), ['#ff9a5a','#a82a1a']); P.outline(q, 2.2, OL, .9)
    for sg in (-1,1): glow(P, sg*17, 0, 20, '#ff3a1a', .9); q = pth([(sg*6,6,1),(sg*14,-8),(sg*30,-10,1),(sg*24,8)]); P.grad(topath(q), (sg*14,-8), (sg*20,8), ['#fff6a0','#ff8a2a']); P.outline(q, 2.6, OL, .97); P.ink([(sg*17,-6),(sg*18,6)], 3.4, OL, 1, (.2,.2)); P.fill(topath(ov(sg*6,26,2.8,2)), OL)
    P.ink([(-18,36),(0,40),(18,36)], 3.4, OL, .95, (.1,.1)); [P.fill(topath(np.array([(x-4.5,35.5),(x,47),(x+4.5,35.5)])), (1,.97,.88)) or P.outline(np.array([(x-4.5,35.5),(x,47),(x+4.5,35.5)], float), 1.6, OL, .95) for x in (-13,13)]
@ic('nbh')
def _(P):
    glow(P,0,0,64,'#ff5aa8',.6)
    for sg in (-1,1):
        for k,(L,a) in enumerate(((44,1.95),(47,1.48),(42,1.02))): leaf(P, sg*9, 26, L, 19, sg*a, ['#ff4a7a','#ff7a4a','#ffb03a'][k], 2.4)
    lua(P, 0, 52, 1.10, ('#fffbe0','#ffcf4a','#ff3a6a')); q = pth([(0,-2,1),(9,14),(8,28),(0,36),(-8,28),(-9,14)]); P.grad(topath(q), (0,-2), (0,36), ['#8af4ff','#3aa8ff']); P.outline(q, 1.8, (.10,.20,.45), .8); spark(P, 20, -34, 14); spark(P, -26, -20, 9)
@ic('f_bicanh')
def _(P):
    glow(P,0,2,62,'#6a8aff',.6)
    q = pth([(-46,52,1),(-46,-4),(-32,-38),(0,-54),(32,-38),(46,-4),(46,52,1),(27,52,1),(27,2),(17,-20),(0,-28),(-17,-20),(-27,2),(-27,52,1)], n=8); v = pth([(-27,52,1),(-27,2),(-17,-20),(0,-28),(17,-20),(27,2),(27,52,1)], n=8)
    P.rgrad(topath(v), (0,12), 44, ['#ffffff','#a8f0ff','#5a7aff','#3a1a8a'], [0,.22,.6,1]); P.clip(topath(v)); [P.ink([(math.cos(t+k*.42)*(4+k*3.6), 12+math.sin(t+k*.42)*(4+k*3.6)*1.1) for k in range(11)], 5.0, (.86,.97,1), .75, (.1,.6)) for t in (0,2.1,4.2)]; P.unclip(); P.outline(v, 2.6, OL, .95)
    P.rgrad(topath(q), (-16,-26), 96, ['#e4e0f4','#a49ec4','#5e5884','#2e2a48'], [0,.3,.65,1]); P.vol(topath(q), 6, .5, .5); P.clip(topath(q)); [P.ink(l, 2.2, OL, .55, (.1,.2)) for l in ([(-46,20),(-27,22)],[(-46,-4),(-27,2)],[(-34,-36),(-18,-19)],[(-10,-53),(-6,-27)],[(12,-52),(7,-27)],[(35,-36),(18,-19)],[(46,-4),(27,2)],[(46,22),(27,20)])]; P.unclip(); P.outline(q, 3.4, OL, .98)
    q = pth([(0,-62,1),(9,-46),(0,-34,1),(-9,-46)], n=6); P.grad(topath(q), (-6,-60), (6,-36), ['#fff6c0','#ffc23a','#c86a1a']); P.outline(q, 2.6, OL, .97); spark(P, 36, -46, 11); spark(P, -48, 26, 8)
@ic('bc_tinh')
def _(P):
    glow(P,0,2,62,'#ff3a3a',.65)
    for sg in (-1,1): q = pth([(sg*18,-22,1),(sg*36,-28),(sg*50,-44),(sg*50,-62,1),(sg*62,-40),(sg*52,-14),(sg*28,-4,1)], n=8); P.grad(topath(q), (sg*50,-58), (sg*24,-8), ['#ff9a7a','#c82a2a','#5a0a14']); P.outline(q, 3.2, OL, .97)
    q = pth([(-34,-6),(-26,-32),(0,-42),(26,-32),(34,-6),(27,14),(20,20,1),(18,38,1),(-18,38,1),(-20,20,1),(-27,14)], n=8); P.rgrad(topath(q), (-10,-20), 78, ['#fffdf2','#f0dcc0','#b88a72','#5a3038'], [0,.35,.7,1]); P.vol(topath(q), 9, .5, .5); P.outline(q, 3.6, OL, .98)
    for sg in (-1,1): e = pth([(sg*5,-1,1),(sg*12,-14),(sg*27,-13,1),(sg*23,5)], n=8); P.fill(topath(e), (.13,.03,.06)); P.outline(e, 2.4, OL, .97); glow(P, sg*16, -4, 14, '#ff3a1a', 1.0); P.fill(topath(ov(sg*15,-4,4.2,4.8)), (1,.86,.36))
    P.fill(topath(pth([(0,4,1),(6,15,1),(-6,15,1)], n=3)), OL); [P.ink([(x,25),(x,38)], 2.8, OL, .92, (0,0)) for x in (-10,-3.4,3.4,10)]; P.ink([(-18,25),(0,28),(18,25)], 2.6, OL, .8, (0,0))
    q = pth([(0,-58,1),(8,-46),(0,-32,1),(-8,-46)], n=6); P.grad(topath(q), (-6,-56), (6,-34), ['#ffe8a0','#ff7a2a','#a81a1a']); P.outline(q, 2.6, OL, .97)
@ic('bc_bia')
def _(P):
    glow(P,0,-4,62,'#8affc0',.55); q = pth([(-46,54,1),(-40,38,1),(40,38,1),(46,54,1)], n=3); P.grad(topath(q), (0,38), (0,56), ['#a8b0c0','#4a5264']); P.outline(q, 3.2, OL, .98)
    q = pth([(-28,40,1),(-31,-30,1),(-22,-50),(0,-58),(22,-50),(31,-30,1),(28,40,1)], n=8); P.rgrad(topath(q), (-12,-26), 100, ['#e8f0f4','#a4b0bc','#66727e','#333c48'], [0,.3,.65,1]); P.vol(topath(q), 7, .5, .5); P.clip(topath(q)); P.ink([(31,-8),(20,-2),(24,10)], 2.2, OL, .6, (.1,.5)); P.ink([(-30,22),(-20,26)], 2.2, OL, .6, (.1,.5)); P.unclip(); P.outline(q, 3.4, OL, .98)
    f = pth([(-18,-12,1),(-9,-24),(5,-26),(15,-17),(25,-28,1),(22,-12),(26,3,1),(14,-6),(3,4),(-9,1)], n=8); glow(P, 2, -12, 30, '#6affb0', .9); P.grad(topath(f), (0,-28), (0,4), ['#ffffff','#a8ffd0','#3ad890']); P.outline(f, 2.2, (.06,.28,.20), .95); P.fill(topath(ov(-9,-14,2.4,2.4)), (.06,.28,.20))
    [P.ink([(-15,y),(-5,y-1.4),(5,y+1),(w,y)], 3.4, (.62,1,.80), .95, (.1,.2)) for y,w in ((14,15),(23,9),(31,15))]; spark(P, 34, -42, 12); spark(P, -38, -8, 8)
def nuong():
    """xếp mọi biểu tượng vào ảnh 2048 (16 ô mỗi hàng, 128 điểm mỗi ô, alpha nhân sẵn) và ghi bảng tên"""
    import cv2, os
    goc = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..'); trung = {'dl_lm': 'f_canhgioi', 'dl_tb': 'f_kho'}; ks = [k for k in IC if k not in trung]; assert len(ks) <= 256, len(ks)
    A = np.zeros((2048, 2048, 4), np.float32); o = {}
    for i,k in enumerate(ks): P = Part(k, 128, 128, 64, 64); IC[k](P); a,_ = P.out(); y, x = i//16*128, i%16*128; A[y:y+128, x:x+128] = a; o[k] = i
    for k,g in trung.items(): o[k] = o[g]
    b = np.clip(A*255+.5, 0, 255).astype(np.uint8); cv2.imwrite(os.path.join(goc, 'assets/bieu_tuong.png'), cv2.cvtColor(b, cv2.COLOR_RGBA2BGRA), [cv2.IMWRITE_PNG_COMPRESSION, 9])
    with open(os.path.join(goc, 'src/bt_bang.rs'), 'w') as f: f.write('// Sinh ra bởi tools/nhan_dang/bt.py (python3 bt.py nuong), đừng sửa tay. Tên biểu tượng và số ô trong assets/bieu_tuong.png, xếp theo tên.\npub const O: [(&str, u8); %d] = [\n' % len(o) + ''.join('    ("%s", %d),\n' % (k, o[k]) for k in sorted(o)) + '];\n')
    print(len(ks), 'biểu tượng', os.path.getsize(os.path.join(goc, 'assets/bieu_tuong.png'))//1024, 'KB')
if __name__ == '__main__':
    import sys
    if sys.argv[1:] == ['nuong']: nuong(); sys.exit()
    ks = [k for k in IC if any(k.startswith(p) for p in sys.argv[1].split(','))] if len(sys.argv) > 1 else list(IC); n = 10; W = np.concatenate([bg(136, 136*n, (.10,.19,.21),(.10,.19,.21)) for _ in range((len(ks)+n-1)//n)])
    for i,k in enumerate(ks): P = Part(k, 128, 128, 64, 64); IC[k](P); A,_ = P.out(); over(W, A, 4+(i%n)*136, 4+(i//n)*136)
    save(W, '/tmp/bt.png'); print(len(ks))
