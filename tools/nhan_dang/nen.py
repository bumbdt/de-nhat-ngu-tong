# Bóng núi, cung điện, cây cổ... làm nền bể. Mỗi nền có bốn lớp xa đến gần, lưu bốn kênh R G B A là khoảng cách tới mép (128 = mép, cao hơn là bên trong),
# nên phóng to bao nhiêu mép vẫn nét, shader (loại 26) tự chọn độ nhòe theo độ xa.
# Vẽ trong khung 420 x 600 điểm game: x 0..420, y 600 là mặt cát. Xem thử: python3 nen.py  -> /tmp/nen.png. canh.py nuong tự gọi ghep() để chép vào đáy canh.png.
import skia, cv2, math, numpy as np, random, sys, os
W, H = 420, 600; OW, OH = 408, 372; SS = 4; TAM = 12.0     # ô 408 x 372 điểm ảnh, dò mép trong tầm 12 điểm ảnh
TAU = 2*math.pi
class V:
    def __init__(s):
        s.sf = skia.Surface(OW*SS, OH*SS); s.c = s.sf.getCanvas(); s.c.clear(0); s.c.scale(OW*SS/W, OH*SS/H); s.p = [skia.Paint(AntiAlias=True, Color=skia.ColorWHITE), skia.Paint(AntiAlias=True, BlendMode=skia.BlendMode.kClear)]
    def ds(s, p, xoa=False): q = skia.Path(); q.addPoly([skia.Point(float(a), float(b)) for a, b in p], True); s.c.drawPath(q, s.p[xoa])
    def cong(s, p, xoa=False): s.ds(muot(p, True), xoa)
    def net(s, p, w, w1=None):
        """nét thon dần từ w tới w1"""
        p = muot(p, False); n = len(p); w1 = w if w1 is None else w1; a = []; b = []
        for i in range(n):
            q = i/(n-1); x0, y0 = p[max(i-1,0)]; x1, y1 = p[min(i+1,n-1)]; d = math.hypot(x1-x0, y1-y0) or 1; r = (w+(w1-w)*q)/2; nx, ny = -(y1-y0)/d*r, (x1-x0)/d*r; a.append((p[i][0]+nx, p[i][1]+ny)); b.append((p[i][0]-nx, p[i][1]-ny))
        s.ds(a+b[::-1]); s.tron(*p[0], w/2); s.tron(*p[-1], w1/2)
    def tron(s, x, y, r, xoa=False): s.elip(x, y, r, r, 0, xoa)
    def elip(s, x, y, rx, ry, g=0, xoa=False): s.c.save(); s.c.translate(x, y); s.c.rotate(g*180/math.pi); s.c.drawOval(skia.Rect.MakeLTRB(-rx,-ry,rx,ry), s.p[xoa]); s.c.restore()
    def hcn(s, x, y, w, h, xoa=False): s.c.drawRect(skia.Rect.MakeXYWH(x,y,w,h), s.p[xoa])
    def mat(s): return s.sf.makeImageSnapshot().toarray()[:, :, 3].copy()
def muot(p, kin):
    p = [tuple(map(float, q)) for q in p]; n = len(p); o = []
    if n < 3: return p
    for i in range(n if kin else n-1):
        a, b, c, d = (p[(i-1)%n], p[i], p[(i+1)%n], p[(i+2)%n]) if kin else (p[max(i-1,0)], p[i], p[i+1], p[min(i+2,n-1)])
        for k in range(8): t = k/8; o.append(tuple(.5*(2*b[j]+(c[j]-a[j])*t+(2*a[j]-5*b[j]+4*c[j]-d[j])*t*t+(3*b[j]-a[j]-3*c[j]+d[j])*t**3) for j in (0,1)))
    if not kin: o.append(p[-1])
    return o
# ---- các khối dựng cảnh ----
def nui(v, sd, y0, ds, gai=2.2, day=620):
    """dãy núi đá vôi: ds = [(x tâm, nửa rộng, cao, dốc)]; dốc lớn thì vách đứng"""
    g = np.random.RandomState(sd); xs = np.arange(-20, 441, 2.0); y = np.full(len(xs), float(day)); n1 = np.interp(xs, np.arange(-30, 460, 9), g.randn(55)); n2 = np.interp(xs, np.arange(-30, 460, 3.5), g.randn(140))
    for cx, r, h, k in ds: u = np.clip(np.abs(xs-cx)/r, 0, 1); y = np.minimum(y, y0-h*(1-u**k)-0*u)
    y = np.where(y < y0-1, y+gai*n1*1.6+gai*n2*.7, np.minimum(y, y0+3*n1)); v.ds([(-20,day)]+list(zip(xs, y))+[(440,day)])
def mai(v, x, y, w, h, cong=.45):
    """mái cong: y là mép dưới"""
    e = w*.16; v.ds([(x-w-e, y-h*cong), (x-w*.86, y-h*.18), (x-w*.55, y-h*.62), (x-w*.40, y-h), (x+w*.40, y-h), (x+w*.55, y-h*.62), (x+w*.86, y-h*.18), (x+w+e, y-h*cong), (x+w*.92, y+h*.12), (x-w*.92, y+h*.12)])
def thap(v, x, y, w, n, k=.86, cao=1.0):
    """tháp nhiều tầng, y là chân"""
    for i in range(n):
        h = w*.62*cao; v.hcn(x-w*.52, y-h, w*1.04, h+1); [v.hcn(x+u*w*.30-w*.09, y-h*.66, w*.18, h*.46, True) for u in (-1,0,1)] if w > 15 else None; y -= h; mai(v, x, y+1, w*.86, w*.36); y -= w*.36*.86; w *= k
    v.ds([(x-w*.16,y+2),(x+w*.16,y+2),(x+w*.05,y-w*.5),(x,y-w*1.15),(x-w*.05,y-w*.5)]); v.tron(x, y-w*.48, w*.13)
def dien(v, x, y, w, h):
    """điện lớn hai mái trên nền bậc"""
    v.hcn(x-w*1.12, y-h*.14, w*2.24, h*.14+2); v.hcn(x-w*1.0, y-h*.24, w*2.0, h*.12); v.hcn(x-w*.82, y-h*.60, w*1.64, h*.38)
    for i in range(6): v.hcn(x-w*.70+i*w*.255, y-h*.53, w*.125, h*.29, True)
    mai(v, x, y-h*.56, w*.94, h*.24); v.hcn(x-w*.52, y-h*.80, w*1.04, h*.10); mai(v, x, y-h*.78, w*.64, h*.24); [v.tron(x+s*w*.27, y-h*1.03, w*.035) for s in (-1,1)]
def cong_da(v, x, y, w, h):
    """cổng tam quan"""
    for s in (-1,1): v.hcn(x+s*w*.30-w*.045, y-h*.86, w*.09, h*.88); v.hcn(x+s*w*.80-w*.04, y-h*.62, w*.08, h*.64); v.hcn(x+s*w*.55-w*.28, y-h*.54, w*.56, h*.07); mai(v, x+s*w*.60, y-h*.60, w*.30, h*.13); v.hcn(x+s*w*.80-w*.07, y-h*.06, w*.14, h*.08); v.hcn(x+s*w*.30-w*.08, y-h*.07, w*.16, h*.09)
    v.hcn(x-w*.36, y-h*.74, w*.72, h*.075); v.hcn(x-w*.33, y-h*.84, w*.66, h*.05); mai(v, x, y-h*.86, w*.46, h*.17)
def cot(v, x, y, w, h, gay=False, g=0):
    c = v.c; c.save(); c.translate(x, y); c.rotate(g*180/math.pi); v.hcn(-w*.74, -w*.42, w*1.48, w*.5); v.hcn(-w*.62, -w*.8, w*1.24, w*.42); v.hcn(-w*.42, -h, w*.84, h)
    if gay: v.ds([(-w*.42,-h+1),(-w*.42,-h-w*.5),(-w*.1,-h-w*.15),(w*.12,-h-w*.75),(w*.42,-h-w*.1),(w*.42,-h+1)])
    else: v.hcn(-w*.62, -h-w*.36, w*1.24, w*.38); v.hcn(-w*.8, -h-w*.74, w*1.6, w*.40)
    c.restore()
def cay(v, x, y, h, sd, la=1.0, ng=0, tan=1.0):
    """cây cổ thụ thân vặn, tán thành từng đám"""
    g = random.Random(sd); d = []
    def canh(x, y, a, l, w, k):
        n = 4; p = [(x,y)]
        for i in range(n): a += g.uniform(-.24,.24); x += math.cos(a)*l/n; y += math.sin(a)*l/n; p.append((x,y))
        v.net(p, w, w*.55)
        if k == 0 or w < 1.6: d.append((x,y)); return
        for s in ((-1,1) if g.random() < .8 else (-1,0,1)): canh(x, y, a+s*g.uniform(.34,.72)-(.08*s), l*g.uniform(.62,.80), w*.60, k-1)
        if k <= 2: d.append((x,y))
    canh(x, y, -math.pi/2+ng, h*.40, h*.085, 3); [v.net([(x,y-h*.05),(x+s*h*.09,y-h*.01),(x+s*h*.18,y+h*.03)], h*.05, h*.015) for s in (-1,1)]
    for (px,py) in d:
        for _ in range(5): v.elip(px+g.gauss(0,h*.05)*tan, py+g.gauss(0,h*.028), h*g.uniform(.030,.062)*la*tan, h*g.uniform(.018,.034)*la)
def day(v, x, y, l, sd, w=1.7):
    """dây leo rủ có lá"""
    g = random.Random(sd); p = [(x+math.sin(i*.7+sd)*5*(i/8), y+l*i/8) for i in range(9)]; v.net(p, w*1.3, w*.6)
    for i in range(2, int(l/7)): q = i*7/l; px = x+math.sin(q*8*.7+sd)*5*q; py = y+l*q; s = 1 if i%2 else -1; v.elip(px+s*4, py+1.5, 4.6*(1-q*.4), 2.1, s*.6)
def san_ho(v, x, y, h, sd, w=None, k=4, xo=.62):
    g = random.Random(sd)
    def n(x, y, a, l, w, k):
        x1, y1 = x+math.cos(a)*l, y+math.sin(a)*l; xm, ym = (x+x1)/2+g.uniform(-.08,.08)*l, (y+y1)/2; v.net([(x,y),(xm,ym),(x1,y1)], w, w*.80)
        if k: [n(x1, y1, a+s*g.uniform(.25,xo), l*g.uniform(.66,.86), w*.76, k-1) for s in (-1,1)]
        else: v.tron(x1, y1, w*.62)
    n(x, y+4, -math.pi/2+g.uniform(-.1,.1), h*.32, w or h*.085, k)
def quat(v, x, y, r, g0=0):
    """san hô quạt"""
    for i in range(15): a = -math.pi/2+g0+(i-7)*.155; v.net([(x,y),(x+math.cos(a)*r*.55,y+math.sin(a)*r*.55),(x+math.cos(a+.04*(i-7))*r*(1-.012*abs(i-7)),y+math.sin(a+.04*(i-7))*r*(1-.02*abs(i-7)))], 2.8, 1.7)
    for q in (.40,.58,.75,.90): v.net([(x+math.cos(-math.pi/2+g0+(i-7)*.168)*r*q, y+math.sin(-math.pi/2+g0+(i-7)*.168)*r*q) for i in range(15)], 1.6)
def co(v, x, y, h, n, sd, w=4.0, xo=.5):
    """búi cỏ, lau"""
    g = random.Random(sd)
    for i in range(n): u = (i-(n-1)/2)/max(n-1,1); a = u*xo*2+g.uniform(-.1,.1); l = h*g.uniform(.6,1); v.net([(x+u*n*1.6,y+3),(x+u*n*1.6+a*l*.35,y-l*.55),(x+u*n*1.6+a*l*.95,y-l*.94)], w, .5)
def may(v, x, y, w, sd=1):
    """dải mây cát tường, đáy phẳng"""
    g = random.Random(sd); v.c.save(); v.c.clipRect(skia.Rect.MakeXYWH(-60, y-w, 560, w+1))
    for i in range(9): u = -1+i/4; v.elip(x+u*w*.86, y-w*.02, w*g.uniform(.17,.24), w*g.uniform(.11,.17)*(1.25-u*u*.8))
    v.elip(x-w*.18, y-w*.10, w*.30, w*.20); v.elip(x+w*.22, y-w*.07, w*.26, w*.16); v.c.restore(); v.elip(x, y, w*1.12, w*.035)
def dao(v, x, y, w, sd, cl=True):
    """đảo bay: mặt trên phẳng có cây, đáy đá nhọn"""
    g = random.Random(sd); p = [(x-w,y)]; n = 11
    for i in range(1, n): u = -1+2*i/n; p.append((x+u*w*.96, y+w*(.95*(1-abs(u)**1.35)+.10)*(1 if i%2 else .62)*g.uniform(.86,1.1)))
    p.append((x+w,y)); p += [(x+w*.9,y-w*.06),(x+w*.3,y-w*.13),(x-w*.35,y-w*.11),(x-w*.9,y-w*.05)]; v.ds(p)
    if cl: cay(v, x-w*.45, y-w*.06, w*1.05, sd+3, 1.35, .10, 1.2); cay(v, x+w*.62, y-w*.03, w*.62, sd+5, 1.3, -.1, 1.1)
def cau(v, x, y, w, h):
    n = 24; t = [(x-w+2*w*i/n, y-h*math.sin(math.pi*i/n)) for i in range(n+1)]; v.ds(t+[(x+w,y+9),(x-w,y+9)]); v.elip(x, y+9, w*.60, h*.74, 0, True); v.hcn(x-w*.62, y+9, w*1.24, 40, True)
    for i in range(1, n, 2): v.hcn(t[i][0]-1.2, t[i][1]-9, 2.4, 10)
    v.net([(a,b-9) for a,b in t[1:-1]], 2.2)
def den_da(v, x, y, h): v.hcn(x-h*.20,y-h*.10,h*.40,h*.12); v.hcn(x-h*.06,y-h*.55,h*.12,h*.48); v.hcn(x-h*.17,y-h*.60,h*.34,h*.07); v.hcn(x-h*.14,y-h*.80,h*.28,h*.21); v.hcn(x-h*.075,y-h*.765,h*.15,h*.13,True); mai(v,x,y-h*.79,h*.26,h*.13); v.tron(x,y-h*.95,h*.045)
def hoa_sen(v, x, y, r):
    for a in (-1.15,-.62,0,.62,1.15): v.c.save(); v.c.translate(x,y); v.c.rotate(a*180/math.pi); v.ds(muot([(0,0),(-r*.24,-r*.5),(0,-r),(r*.24,-r*.5)], True)); v.c.restore()
def la_sen(v, x, y, w, l): v.net([(x,y),(x+4,y+l*.5),(x+1,y+l)], 2.6); v.elip(x, y, w, w*.24, -.08); v.ds([(x-w*.1,y-w*.24),(x+w*.14,y-w*.26),(x+w*.02,y+w*.02)], True)
def nam(v, x, y, h, w): v.net([(x,y+3),(x+h*.05,y-h*.5),(x-h*.02,y-h*.86)], h*.13, h*.09); v.ds(muot([(x-w,y-h*.80),(x-w*.72,y-h*1.02),(x,y-h*1.16),(x+w*.72,y-h*1.02),(x+w,y-h*.80),(x,y-h*.86)], True))
def re(v, p, w, w1): v.net(p, w, w1)

# ---- năm nền, mỗi nền bốn lớp xa đến gần ----
def bich_hai():
    a = V(); nui(a, 1, 430, [(60,46,250,2.6),(118,30,150,2.2),(205,40,210,2.8),(262,26,120,2.0),(335,52,275,2.6),(405,34,170,2.2)], 2.0)
    b = V(); nui(b, 2, 480, [(18,52,250,3.0),(96,30,110,2.0),(385,60,300,3.0),(312,30,120,2.2)], 2.4); nui(b, 5, 520, [(150,120,60,1.6),(270,90,50,1.6)], 2.0); thap(b, 212, 466, 25, 5, .86); dien(b, 262, 474, 34, 46); dien(b, 163, 476, 30, 40)
    c = V(); nui(c, 3, 560, [(-6,64,330,3.2),(56,34,130,2.2),(428,66,290,3.0),(362,32,110,2.2)], 2.8); c.ds(muot([(20,300),(60,262),(112,268),(140,318),(146,380),(140,560),(108,560),(112,400),(100,340),(66,318),(30,350)], True)); nui(c, 6, 585, [(210,160,34,1.5)], 1.6)
    d = V(); nui(d, 4, 606, [(20,70,46,1.6),(396,80,54,1.6),(210,150,12,1.4)], 1.6); san_ho(d, 26, 562, 118, 3); san_ho(d, 66, 580, 70, 8); quat(d, 398, 566, 82, -.15); san_ho(d, 352, 584, 74, 12); san_ho(d, 414, 520, 96, 15); [co(d, x, 602, h, 7, i) for i,(x,h) in enumerate([(108,46),(300,40),(246,28),(158,30)])]
    return a, b, c, d
def hoang_hon():
    a = V(); nui(a, 11, 470, [(30,70,150,3.4),(130,44,100,3.2),(300,40,120,3.4),(382,66,190,3.6)], 1.4)
    b = V(); nui(b, 12, 520, [(70,110,60,1.8),(330,130,80,1.8)], 1.8); cong_da(b, 210, 506, 104, 190); cot(b, 70, 478, 13, 120); cot(b, 38, 484, 13, 90, True); cot(b, 352, 466, 13, 130); cot(b, 386, 462, 13, 84, True)
    c = V(); nui(c, 13, 566, [(20,90,60,1.7),(400,100,74,1.7),(200,120,18,1.5)], 1.8); cot(c, 26, 532, 24, 250); cot(c, 84, 548, 22, 128, True, .05); cot(c, 392, 520, 25, 228, True); cot(c, 336, 556, 18, 40, True, -.9); c.hcn(-10, 262, 74, 16); c.hcn(-10, 246, 84, 14)
    d = V(); nui(d, 14, 606, [(30,90,34,1.6),(400,90,40,1.6),(210,150,10,1.4)], 1.4); [co(d, x, 598, h, 9, 20+i, 4.4, .6) for i,(x,h) in enumerate([(26,120),(60,80),(392,130),(352,76),(128,44),(288,40)])]; san_ho(d, 410, 570, 70, 22); quat(d, 14, 566, 60, .1); den_da(d, 316, 596, 74)
    return a, b, c, d
def co_lam():
    a = V(); nui(a, 21, 520, [(210,300,40,1.4)], 2.0); g = random.Random(4)
    for x, w in ((20,20),(66,13),(112,18),(158,10),(196,15),(248,12),(292,19),(338,11),(378,17),(414,20)): a.net([(x,560),(x+g.uniform(-5,5),380),(x+g.uniform(-8,8),190),(x+g.uniform(-12,12),-10)], w, w*.66); [a.net([(x,470),(x+s*w*.8,520),(x+s*w*2.0,556)], w*.5, w*.14) for s in (-1,1)]; a.net([(x,200+20*g.random()),(x+g.choice((-1,1))*28,150),(x+g.choice((-1,1))*52,120)], w*.34, 2)
    [a.elip(g.uniform(-10,430), g.uniform(-6,96), g.uniform(26,54), g.uniform(12,30)) for _ in range(44)]
    b = V(); nui(b, 22, 540, [(60,120,50,1.6),(350,120,56,1.6)], 2.2); cay(b, 92, 512, 330, 7, 1.15); cay(b, 330, 508, 360, 12, 1.15, -.06); [day(b, x, -6, l, 30+i) for i,(x,l) in enumerate([(150,150),(206,96),(250,170),(24,210),(404,190)])]; den_da(b, 214, 532, 62)
    c = V(); nui(c, 23, 578, [(0,110,60,1.6),(420,110,60,1.6)], 2.0)
    for p, w in (([(-14,600),(30,470),(24,330),(-6,150),(-30,-10)],64), ([(436,600),(398,480),(404,340),(430,180),(452,-10)],58)): c.net(p, w, w*.7)
    for p, w in (([(20,470),(70,520),(118,590)],22), ([(24,430),(62,440),(96,500),(104,600)],13), ([(398,470),(350,528),(306,596)],20), ([(402,420),(362,440),(338,520),(334,600)],11), ([(10,250),(56,214),(104,216)],15), ([(410,270),(366,238),(330,244)],13)): c.net(p, w, w*.4)
    [c.elip(g.gauss(98,16), g.gauss(208,9), 15, 7, g.uniform(-.4,.4)) for _ in range(16)]; [c.elip(g.gauss(334,15), g.gauss(238,8), 14, 6.5, g.uniform(-.4,.4)) for _ in range(14)]; [day(c, x, y, l, 50+i, 2.0) for i,(x,y,l) in enumerate([(70,214,120),(104,212,84),(356,240,110),(330,244,70)])]; nam(c, 132, 586, 52, 25); nam(c, 158, 592, 30, 15); nam(c, 284, 590, 44, 21)
    d = V(); nui(d, 24, 606, [(20,80,30,1.5),(400,80,34,1.5)], 1.4)
    for x, h, sg in ((10,104,1),(40,80,1),(404,110,-1),(372,76,-1),(66,54,1),(340,50,-1)):
        for k in range(5): e = (k-2)*.42+sg*.16; l = h*(1-.09*abs(k-2)); p = [(x,600),(x+math.sin(e)*l*.55,600-math.cos(e)*l*.72),(x+math.sin(e)*l*1.05,600-math.cos(e)*l*.86)]; d.net(p, 2.6, .8); m = muot(p, False); [d.elip(m[i][0]+s*4.2*(1-i/len(m)), m[i][1]+2, 5.6*(1.1-i/len(m)), 1.7, s*.5) for i in range(3, len(m), 1) for s in (-1,1) if i%2 == 0]
    nam(d, 104, 602, 34, 17); nam(d, 312, 602, 26, 13); return a, b, c, d
def da_nguyet():
    a = V(); nui(a, 31, 480, [(50,90,210,1.5),(150,70,130,1.4),(262,70,150,1.5),(372,90,250,1.5)], 2.4)
    b = V(); nui(b, 32, 530, [(90,120,70,1.7),(330,130,84,1.7)], 2.0); thap(b, 78, 470, 34, 7, .87); dien(b, 146, 486, 44, 58); thap(b, 338, 458, 28, 5, .86); dien(b, 284, 478, 40, 52); dien(b, 392, 474, 34, 46); b.hcn(0, 484, 420, 60)
    c = V(); nui(c, 33, 576, [(8,80,70,1.8),(412,80,64,1.8)], 2.0); cau(c, 210, 570, 118, 46); den_da(c, 62, 560, 112); den_da(c, 366, 562, 100); cay(c, -8, 540, 300, 41, .9, .34, 1.1)
    d = V(); nui(d, 34, 608, [(20,90,22,1.5),(400,90,24,1.5)], 1.2); [la_sen(d, *q) for q in ((40,556,28,46),(84,574,21,30),(384,552,30,50),(338,576,20,28),(122,588,14,16))]; hoa_sen(d, 60, 548, 26); d.net([(60,546),(62,600)], 2.4); hoa_sen(d, 360, 544, 28); d.net([(360,542),(357,600)], 2.4); hoa_sen(d, 104, 574, 16); [co(d, x, 604, h, 8, 60+i, 3.4, .35) for i,(x,h) in enumerate([(8,150),(412,160),(300,34),(180,26)])]
    return a, b, c, d
def tien_canh():
    a = V(); nui(a, 41, 470, [(36,24,290,2.0),(76,18,200,2.0),(168,20,170,2.0),(338,26,310,2.0),(384,18,210,2.0),(286,16,130,2.0)], 1.6); may(a, 80, 410, 120, 3); may(a, 340, 380, 120, 4); a.hcn(-5, 452, 440, 40); may(a, 210, 456, 210, 6)
    b = V(); dao(b, 84, 216, 58, 3); dao(b, 338, 156, 50, 8); dao(b, 222, 292, 30, 11); thap(b, 98, 210, 17, 4, .85); dien(b, 344, 150, 22, 30); dien(b, 210, 486, 62, 92); thap(b, 128, 492, 20, 4); thap(b, 294, 492, 20, 4); may(b, 60, 500, 130, 7); may(b, 350, 504, 140, 8); b.hcn(-5, 496, 440, 50)
    c = V(); [c.hcn(210-34-i*7, 512+i*11, 68+i*14, 7) for i in range(8)]; may(c, 24, 552, 130, 9); may(c, 404, 560, 140, 10); may(c, 120, 590, 100, 12); may(c, 310, 592, 100, 13); cot(c, 142, 566, 15, 118); cot(c, 278, 566, 15, 118); c.hcn(-5, 588, 440, 30)
    d = V(); nui(d, 44, 610, [(10,80,20,1.4),(410,80,20,1.4)], 1.2); g = random.Random(9)
    for x0, sg, ds in ((-10,1,((60,40,130,96),(96,150,104,150),(30,90,70,60))), (430,-1,((70,20,140,60),(60,120,96,118)))):
        for ax, ay, bx, by in ds: p = [(x0,ay+40),(x0+sg*ax*.6,ay+14),(x0+sg*bx,by)]; d.net(p, 7, 1.8); m = muot(p, False); [d.elip(q[0]+g.gauss(0,9), q[1]+g.gauss(0,8), g.uniform(4,7.4), g.uniform(3.4,5.6), g.uniform(0,3)) for q in m[5:] for _ in range(4)]
    [co(d, x, 604, h, 7, 80+i, 3.6, .45) for i,(x,h) in enumerate([(20,70),(396,80),(60,40),(350,36)])]; hoa_sen(d, 84, 590, 24); hoa_sen(d, 330, 592, 20); return a, b, c, d
NEN = [bich_hai, hoang_hon, co_lam, da_nguyet, tien_canh]
def o(f):
    """một ô: bốn kênh khoảng cách tới mép"""
    r = np.zeros((OH, OW, 4), np.uint8)
    for i, v in enumerate(f()):
        m = v.mat(); e = (m > 127).astype(np.uint8); d = cv2.distanceTransform(e, cv2.DIST_L2, 5)-cv2.distanceTransform(1-e, cv2.DIST_L2, 5); d = cv2.resize(d, (OW, OH), interpolation=cv2.INTER_AREA)/SS; r[:, :, i] = np.clip(128+d*127/TAM, 0, 255)
    return r
def ghep(A):
    """chép năm ô vào đáy ảnh lớn (A: số thực 0..1); trả về hàng đầu của ô. Sáu hàng phía trên lặp lại hàng đầu để shader dò viền sáng không đọc lấn sang tranh khác"""
    y0 = A.shape[0]-OH-2; assert A[y0-7:].max() == 0, 'đáy ảnh hết chỗ'
    for i, f in enumerate(NEN): r = o(f)/255; x = 1+i*409; A[y0:y0+OH, x:x+OW] = r; A[y0-6:y0, x:x+OW] = r[:1]; A[y0+OH:, x:x+OW] = r[-1:]
    return y0
if __name__ == '__main__':
    def hx(c): return np.array([int(c[i:i+2],16) for i in (1,3,5)], np.float32)
    B = [("#3aa3ad","#0d4a58","#5fc4c6","#0a3a46","#e8fff0"),("#e08a62","#4a2c44","#f0b080","#2c1a30","#ffe0a0"),("#5aa06a","#143a2c","#86c088","#0c2a20","#f0ffc0"),("#2c4a92","#0b1636","#4a70b8","#0a1230","#d8e8ff"),("#a8b4ea","#4c4f8c","#d8d8f8","#34356a","#fff4e0")]; ra = []
    for f, (t, b, xa, gan, sg) in zip(NEN, B):
        r = cv2.resize(o(f), (W, 540), interpolation=cv2.INTER_LINEAR).astype(np.float32)/255; y = np.linspace(0, 1, 640)[:, None, None]; im = hx(t)*(1-y)+hx(b)*y; im = np.repeat(im, W, 1); im += np.exp(-((np.linspace(-1,1,W)[None,:,None])**2*3+(y*2.2)**2))*hx(sg)*.35; v = im[60:600]
        for i in range(4):
            q = i/3; c = hx(xa)*(1-q)+hx(gan)*q; yy = np.linspace(0,1,540)[:,None,None]; w = [.10,.05,.03,.02][i]; m = np.clip((r[:,:,i]-.5+w)/(2*w), 0, 1)[:,:,None]; up = np.roll(r[:,:,i], 5, 0); rim = np.clip((r[:,:,i]-up)*2.2, 0, 1)[:,:,None]*(1-q*.4); suong = np.clip((yy-.35)*1.3, 0, 1)*(1-q)*.55; k = c*(1-suong)+(hx(t)*.5+hx(xa)*.5)*suong; v[:] = v*(1-m*[.55,.8,.92,1.0][i])+(k+rim*hx(sg)*.42)*m*[.55,.8,.92,1.0][i]
        ra.append(np.clip(im, 0, 255).astype(np.uint8))
    cv2.imwrite('/tmp/nen.png', cv2.cvtColor(np.hstack(ra), cv2.COLOR_RGB2BGR))
