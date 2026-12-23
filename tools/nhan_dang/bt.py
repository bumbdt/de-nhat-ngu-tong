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
if __name__ == '__main__':
    import sys
    ks = [k for k in IC if any(k.startswith(p) for p in sys.argv[1].split(','))] if len(sys.argv) > 1 else list(IC); n = 10; W = np.concatenate([bg(136, 136*n, (.10,.19,.21),(.10,.19,.21)) for _ in range((len(ks)+n-1)//n)])
    for i,k in enumerate(ks): P = Part(k, 128, 128, 64, 64); IC[k](P); A,_ = P.out(); over(W, A, 4+(i%n)*136, 4+(i//n)*136)
    save(W, '/tmp/bt.png'); print(len(ks))
