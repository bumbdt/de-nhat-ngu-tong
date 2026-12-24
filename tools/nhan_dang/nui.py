# Bản đồ tông môn: 15 tòa lầu (tranh rời, để tô xám khi khóa) và nền núi 366 x 940 điểm game. Nướng vào assets/nui.png và src/nui_bang.rs.
# Xem thử lầu: python3 nui.py l_ -> /tmp/nui.png; xem nền: python3 nui.py nen -> /tmp/nui_nen.png; ghi vào game: python3 nui.py nuong
from canh import *
import canh
TLL = 2.45; TN = 2.0        # điểm ảnh trên một đơn vị: lầu, nền
L = {}
def l(ten, w, h):
    def d(f): L[ten] = (f, w, h); return f
    return d
NG, GO, DO_ = ['#f4f8fa','#bcc8d2','#6e7a86'], ['#c89a62','#8a5c34','#4e3018'], ['#e85a42','#a82a22']
def nen_(P, w, y=0, h=9, c=NG): poly(P, [(-w,y-h),(w,y-h),(w+5,y),(-w-5,y)], c, w=2.2)
def bac(P, x, y, w, n=4, h=3.4):
    for i in range(n): poly(P, [(x-w-i*1.8,y-(n-i)*h),(x+w+i*1.8,y-(n-i)*h),(x+w+i*1.8,y-(n-i-1)*h),(x-w-i*1.8,y-(n-i-1)*h)], ['#ffffff','#c8d2da'], w=1.3)
def dl(P, x, y, r=5.0): P.ink([(x,y-r*2),(x,y-r)], 1.6, OL, .9, (0,0)); glow(P, x, y, r*2.3, '#ffb05a', .6); q = ov(x, y, r, r*.92); P.rgrad(topath(q), (x-1,y-1), r*1.2, ['#fff0a8','#ff7a3a','#b8201a']); P.outline(q, 1.5, OL, .95); P.ink([(x,y+r),(x,y+r*2)], 1.8, hexc('#ffcf5a')[:3], .95, (0,.3))
def nha(P, x, y, w, h, mc, rh, cots=True, cs=(0,), cw=6, ch=None, mw=None):
    """một tầng: tường, cột, cửa, mái; trả về y đỉnh mái"""
    phuong(P, x, y, w, h, '#ffeccb', '#d8a066'); [cua(P, x+c, y-1, cw, ch or h*.70) for c in cs]
    if cots: [cot(P, x+s*w, y-h, y, 2.8) for s in (-1,1)]
    mai(P, x, y-h+4, mw or w+12, rh, mc, 8 if w > 16 else 6); return y-h+4-rh
def bui(P, x, y, r, c='#4fa85a', sd=1):
    g = np.random.RandomState(sd); q = pth([(x+math.cos(t)*r*(1+.14*math.sin(t*5+sd)), y-r*.5+math.sin(t)*r*.66*(1+.10*math.cos(t*6))) for t in np.linspace(0,2*math.pi,14,endpoint=False)], n=4); P.grad(topath(q), (x-r*.4,y-r), (x+r*.3,y+r*.2), [lt(c,.5), c, dk(c,.5)]); P.clip(topath(q)); [P.fill(topath(ov(x+g.uniform(-r,r), y-r*.5+g.uniform(-r*.6,r*.4), r*.22, r*.13, g.uniform(-1,1), 8)), lt(c, .55), a=.55) for _ in range(9)]; P.unclip(); P.outline(q, 1.8, OL, .92)
def khoi_(P, x, y, r, a=.6): [glow(P, x+dx*r, y+dy*r, r*k, '#ffffff', a) for dx,dy,k in ((-.7,0,.8),(0,-.2,1.0),(.7,.05,.75))]
def thong(P, x, y, s, c='#2f8a5a'):
    P.fill(topath(ov(x, y, 15*s, 4*s)), (.04,.10,.10), a=.35); P.ink([(x,y),(x+1*s,y-16*s)], 6.4*s, OL, .95, (0,.1)); P.ink([(x,y),(x+1*s,y-16*s)], 4.0*s, hexc('#8a5c3a')[:3], 1, (0,.1))
    for i, w in enumerate((18, 14.5, 10.5)): yb = y-(9+i*12)*s; w *= s; q = pth([(x-w,yb,1),(x-w*.55,yb-6*s),(x-w*.30,yb-13*s),(x,yb-21*s,1),(x+w*.30,yb-13*s),(x+w*.55,yb-6*s),(x+w,yb,1),(x+w*.5,yb+2.6*s),(x+w*.16,yb+.6*s,1),(x-w*.16,yb+2.8*s),(x-w*.55,yb+.8*s)], n=6); P.grad(topath(q), (x-w*.6,yb-16*s), (x+w*.6,yb+2*s), [lt(c,.55), c, dk(c,.55)]); P.outline(q, 1.8, OL, .93)
def dao_(P, x, y, s, c='#ff9ac4', sd=3):
    """cây hoa đào"""
    P.fill(topath(ov(x, y, 14*s, 4*s)), (.04,.10,.10), a=.35); [(P.ink(p, w+2, OL, .95, (0,.35)), P.ink(p, w, hexc('#8a5a44')[:3], 1, (0,.35))) for p,w in (([(x,y),(x-2*s,y-12*s),(x+3*s,y-24*s)],5.4*s),([(x-1*s,y-13*s),(x-10*s,y-24*s)],3.4*s),([(x+1*s,y-16*s),(x+12*s,y-27*s)],3.4*s))]; g = np.random.RandomState(sd)
    for dx, dy, r in ((-13,-27,10),(13,-29,10.5),(0,-36,12),(-4,-25,9)):
        q = pth([(x+dx*s+math.cos(t)*r*s*(1+.12*math.sin(t*5+dx)), y+dy*s+math.sin(t)*r*.74*s*(1+.1*math.cos(t*6))) for t in np.linspace(0,2*math.pi,13,endpoint=False)], n=4); P.grad(topath(q), (x+(dx-6)*s,y+(dy-8)*s), (x+(dx+4)*s,y+(dy+8)*s), [lt(c,.62), c, dk(c,.38)]); P.clip(topath(q)); [P.fill(topath(ov(x+(dx+g.uniform(-r,r))*s, y+(dy+g.uniform(-r,r)*.7)*s, 2.1*s, 1.6*s, 0, 7)), (1,.93,.97) if g.rand() < .6 else dk(c,.3), a=.85) for _ in range(12)]; P.unclip(); P.outline(q, 1.7, OL, .92)
def tre(P, x, y, s):
    for i, (dx, h) in enumerate(((-6,44),(0,56),(6,40),(11,48))):
        X = x+dx*s; P.ink([(X,y),(X+3*s,y-h*s)], 4.4*s, OL, .92, (0,.3)); P.ink([(X,y),(X+3*s,y-h*s)], 2.6*s, hexc('#7ac85a')[:3], 1, (0,.3)); [P.ink([(X-1.5*s+3*s*k/h,y-k*s),(X+1.8*s+3*s*k/h,y-k*s)], 1.0, hexc('#2f6a3a')[:3], .9, (0,0)) for k in range(8,h,9)]
        [leaf(P, X+3*s+math.cos(a)*7*s, y-(h-7*j)*s+math.sin(a)*4*s, 13*s, 3.6*s, a, '#58b44e', 1.2, False) for j in range(3) for a in (.35, 2.7, -.3)]
def da_vien(P, x, y, w, c='#9aa4ae', sd=2, moss='#5fae6a'): da(P, [(x-w,y,1),(x-w*.86,y-w*.5),(x-w*.3,y-w*.82),(x+w*.35,y-w*.7),(x+w*.88,y-w*.36),(x+w,y,1)], c, sd, moss, 2.0, 12)

@l('l_phi', 116, 122)
def _(P):
    glow(P, 0, -62, 56, '#ffe9a8', .8); da(P, [(-50,0,1),(-46,-10),(-20,-13),(22,-13),(46,-10),(50,0,1)], '#aab4c2', 4, '#7ac08a', 2.2, 22)
    for w, y in ((42,-8),(33,-16),(24,-24)): q = ov(0, y, w, w*.24); P.grad(topath(ov(0,y+5,w,w*.24)), (-w,0), (w,0), ['#e8eef4','#98a4b2','#5a6674']); P.outline(ov(0,y+5,w,w*.24), 2, OL, .95); P.grad(topath(q), (0,y-8), (0,y+8), ['#ffffff','#c8d4de']); P.outline(q, 1.8, OL, .95)
    P.rgrad(topath(ov(0,-24,18,4.4)), (0,-24), 18, ['#fffbe0','#ffd86a','#e8a83a']); P.fill(topath(np.array([(-15,-24),(15,-24),(22,-118),(-22,-118)], float)), (1,.93,.66), a=.38); P.fill(topath(np.array([(-7,-24),(7,-24),(11,-120),(-11,-120)], float)), (1,1,.92), a=.55)
    for sg in (-1,1): cot(P, sg*31, -84, -12, 5.6, '#e0ecf4'); P.ink([(sg*31,-78),(sg*24,-68),(sg*37,-56),(sg*25,-44),(sg*36,-32),(sg*28,-20)], 6.6, OL, .95, (.2,.5)); P.ink([(sg*31,-78),(sg*24,-68),(sg*37,-56),(sg*25,-44),(sg*36,-32),(sg*28,-20)], 4.0, hexc('#ffcf4a')[:3], 1, (.2,.5)); sph(P, sg*31, -91, 7, '#8ae8ff', 2); glow(P, sg*31, -91, 14, '#8ae8ff', .6)
    q = [(math.cos(a)*25, -66+math.sin(a)*25) for a in np.linspace(0,2*math.pi,40,endpoint=False)]; q2 = [(math.cos(a)*18.5, -66+math.sin(a)*18.5) for a in np.linspace(0,2*math.pi,40,endpoint=False)]; P.rgrad(topath(np.array(q2)), (0,-66), 18, ['#ffffff','#fff0b0','#ffc84a']); P.ink(q+[q[0]], 8.4, OL, .95, (0,0), raw=True); P.ink(q+[q[0]], 5.4, hexc('#ffcf5a')[:3], 1, (0,0), raw=True); [sph(P, math.cos(a)*25, -66+math.sin(a)*25, 3.2, '#ff7a5a', 1.3) for a in np.linspace(0,2*math.pi,9)[:-1]]
    [crystal(P, x, y, .24, r, '#9ae0ff') for x,y,r in ((-48,-44,.2),(48,-52,-.2),(-42,-98,.1),(44,-102,-.1))]; may(P, -40, -4, .34); may(P, 42, -3, .36)
@l('l_tang', 112, 116)
def _(P):
    nen_(P, 42); bac(P, 0, 0, 11); y = nha(P, 0, -9, 34, 26, '#2f9a86', 18, cs=(-20,0,20), cw=6); y = nha(P, 0, y+3, 24, 19, '#2f9a86', 15, cs=(-12,0,12), cw=4.4); y = nha(P, 0, y+3, 14, 14, '#2f9a86', 14, cs=(0,), cw=4)
    sph(P, 0, y-3, 4.4, '#ffd35a', 1.6); poly(P, [(-13,-46),(13,-46),(12,-37),(-12,-37)], ['#3a4ab0','#202a70'], w=1.8); [P.ink([(x,-44.5),(x,-38.5)], 2.0, hexc('#ffe39a')[:3], .95, (0,0)) for x in (-6,0,6)]
    for sg in (-1,1): dl(P, sg*36, -27, 4.6); [poly(P, [(sg*50-6,-i*4.4-4.4),(sg*50+6,-i*4.4-4.4),(sg*50+6,-i*4.4),(sg*50-6,-i*4.4)], [c, dk(c,.4)], w=1.3) for i,c in enumerate(('#c84a3a','#3a8ac8','#e0a83a'))]
    bui(P, -47, 0, 7, sd=2) if False else None
@l('l_deba', 124, 114)
def _(P):
    da(P, [(-56,0,1),(-52,-12),(-20,-15),(22,-15),(52,-12),(56,0,1)], '#5c5a78', 9, None, 2.4, 26); [ (poly(P, [(sg*46-9,-46),(sg*46+9,-46),(sg*46+11,-8),(sg*46-11,-8)], ['#8a86a8','#5a567a','#34304e'], w=2.2), [poly(P, [(sg*46+d-2.6,-52),(sg*46+d+2.6,-52),(sg*46+d+2.6,-45),(sg*46+d-2.6,-45)], ['#8a86a8','#4e4a6c'], w=1.5) for d in (-7,0,7)], cua(P, sg*46, -14, 4, 13)) for sg in (-1,1)]
    poly(P, [(-40,-30),(40,-30),(42,-8),(-42,-8)], ['#7a7698','#4a4668'], w=2.2); q = pth([(-12,-8,1),(-12,-26),(0,-34),(12,-26),(12,-8,1)]); P.rgrad(topath(q), (0,-14), 22, ['#ffb04a','#c8301a','#3a0a14']); P.outline(q, 2.4, OL, .95); y = nha(P, 0, -30, 27, 20, '#4a4478', 19, cs=(-16,0,16), cw=5, mw=42); y = nha(P, 0, y+3, 16, 15, '#4a4478', 17, cs=(-7,7), cw=4, mw=28); P.ink([(0,y),(0,y-15)], 3, OL, .95, (0,.3)); sph(P, 0, y-7, 4.6, '#ff4a3a', 1.6)
    for sg in (-1,1): P.ink([(sg*57,0),(sg*57,-66)], 4, OL, .95, (0,.1)); P.ink([(sg*57,0),(sg*57,-66)], 2.2, hexc('#c89a5a')[:3], 1, (0,.1)); cong_(P, [(sg*56,-64,1),(sg*38,-60),(sg*40,-46),(sg*36,-38,1),(sg*46,-42),(sg*56,-40,1)], ['#ff5a4a','#b01c24','#5e0c18'], w=2, r=4); lua(P, sg*24, -12, .20)
@l('l_chinh', 156, 128)
def _(P):
    nen_(P, 64, 0, 7); nen_(P, 57, -7, 7); bac(P, 0, 0, 16, 5, 2.8); phuong(P, 0, -14, 46, 32, '#ffeccb', '#d8a066'); cua(P, 0, -14, 11, 25); [cua(P, x, -15, 6, 19) for x in (-32,-20,20,32)]; [cot(P, x, -46, -14, 3.6) for x in (-45,-27,-13,13,27,45)]; mai(P, 0, -41, 62, 25, '#e0a032', 13, goc='#fff0a8'); phuong(P, 0, -64, 30, 21, '#ffeccb', '#d8a066'); [cua(P, x, -65, 5, 13) for x in (-18,-6,6,18)]; [cot(P, x, -85, -64, 2.8, de=False) for x in (-29,29)]; mai(P, 0, -80, 46, 24, '#e0a032', 12, goc='#fff0a8')
    poly(P, [(-17,-62),(17,-62),(16,-51),(-16,-51)], ['#c8302a','#7a1418'], w=2); [sph(P, x, -56.5, 2.2, '#ffe08a', .9) for x in (-9,-3,3,9)]; ca(P, 0, -116, .30, '#ffb84a', '#fff4d8'); glow(P, 0, -116, 15, '#ffe08a', .5)
    for sg in (-1,1): dl(P, sg*52, -31, 5.4); P.ink([(sg*34,-104),(sg*42,-112),(sg*38,-120)], 5, OL, .95, (0,.5)); P.ink([(sg*34,-104),(sg*41.6,-112),(sg*38,-119)], 2.8, hexc('#ffd35a')[:3], 1, (0,.5)); q = pth([(sg*66-6,0,1),(sg*66-7,-9),(sg*66-3,-17),(sg*66+4,-15),(sg*66+7,-8),(sg*66+7,0,1)]); P.grad(topath(q), (0,-17), (0,0), NG); P.outline(q, 2, OL, .95)
@l('l_dan', 112, 98)
def _(P):
    nen_(P, 46, 0, 7); y = nha(P, -14, -7, 27, 26, '#d8503a', 21, cs=(-13,13), cw=6, mw=40); phuong(P, -14, y+3, 10, 9, '#ffeccb', '#d8a066'); mai(P, -14, y-4, 17, 11, '#d8503a', 6); bac(P, -14, 0, 8, 3, 3)
    q = pth([(-26,-50),(-20,-58),(-14,-52),(-8,-58),(-2,-50),(-8,-42),(-20,-42)]); glow(P, 32, -22, 26, '#ff8a3a', .75); [lua(P, x, -3, .24) for x in (24,32,40)]
    c = ('#f8dc98','#c4862f','#5e3212'); [gold(P, pth([(32+sg*13-3,-14),(32+sg*13+3,-14),(32+sg*15+3,-2,1),(32+sg*15-3,-2,1)]), 1.8, 3, c) for sg in (-1,1)]; [(P.ink([(32+sg*15,-32),(32+sg*22,-38),(32+sg*17,-43)], 5.4, OL, .95, (0,.1)), P.ink([(32+sg*15,-32),(32+sg*22,-38),(32+sg*17,-43)], 3.2, hexc('#e0a84a')[:3], 1, (0,.1))) for sg in (-1,1)]; gold(P, pth([(14,-34,1),(50,-34,1),(51,-22),(42,-12),(22,-12),(13,-22)]), 2.6, 9, c); gold(P, pth([(16,-36,1),(20,-44),(32,-48),(44,-44),(48,-36,1)]), 2.4, 6, c); sph(P, 32, -50, 3.6, '#ff6a4a', 1.4); q = ov(32,-22,6,6); P.rgrad(topath(q), (32,-22), 7, ['#fff0a0','#ff7a2a','#a8201a']); P.outline(q, 1.6, OL, .95); khoi_(P, 34, -66, 9, .5); khoi_(P, 40, -80, 12, .36)
    dl(P, -44, -26, 4.6)
@l('l_thap', 84, 146)
def _(P):
    nen_(P, 32, 0, 8); bac(P, 0, 0, 8, 4, 2.8); y = -8
    for i in range(5): w = 23-i*3.4; y = nha(P, 0, y, w, 18-i*1.2, '#2f8aa8', 13-i*.8, cs=(-w*.42,w*.42) if i%2 else (0,), cw=4.6-i*.3, mw=w+11-i*.8)+2.4
    P.ink([(0,y),(0,y-17)], 4, OL, .95, (0,.3)); P.ink([(0,y),(0,y-16)], 2.2, hexc('#ffd35a')[:3], 1, (0,.3)); [sph(P, 0, y-3-j*5, 3.8-j*.8, '#ffcf4a', 1.4) for j in range(3)]; glow(P, 0, y-12, 13, '#8ae0ff', .7)
@l('l_khi', 118, 98)
def _(P):
    nen_(P, 48, 0, 7); poly(P, [(24,-84),(38,-84),(40,-34),(22,-34)], ['#a86a4a','#6e3a26','#3e1c14'], w=2.2); poly(P, [(21,-88),(41,-88),(41,-82),(21,-82)], ['#c8865e','#7a4630'], w=2); khoi_(P, 33, -93, 8, .45); phuong(P, 0, -7, 36, 30, '#e8d0a8', '#a87a4e'); [cot(P, x, -37, -7, 3.4, '#8a5a34') for x in (-36,-12,12,36)]
    q = pth([(-10,-7,1),(-10,-24),(0,-32),(10,-24),(10,-7,1)]); P.rgrad(topath(q), (0,-12), 24, ['#fff0a0','#ff8a2a','#8a1c14']); P.outline(q, 2.2, OL, .95); lua(P, 0, -8, .30); glow(P, 0, -14, 22, '#ff9a3a', .5); mai(P, 0, -32, 50, 23, '#3a7a8a', 10); mai(P, 0, -52, 26, 14, '#3a7a8a', 7)
    [ (P.ink([(sg*14,-32),(-sg*13,-58)], 6.4, OL, .95, (0,.4)), P.ink([(sg*14,-32),(-sg*13,-58)], 4, hexc('#dfe8f0')[:3], 1, (0,.4)), P.ink([(sg*8,-31),(sg*17,-37)], 4.4, OL, .95, (0,0)), P.ink([(sg*8.4,-31.4),(sg*16.6,-36.6)], 2.6, hexc('#ffc84a')[:3], 1, (0,0))) for sg in (-1,1)]
    poly(P, [(-50,-15),(-28,-15),(-31,-10),(-34,-3),(-28,0),(-48,0),(-42,-4),(-42,-10),(-48,-12)], ['#b8c4d0','#6a7684','#3a444e'], w=2); [glow(P, x, y, 4, '#ffd86a', .95) for x,y in ((-34,-20),(-42,-22),(-38,-27))]; P.ink([(24,-8),(24,-24)], 3.4, hexc('#8a5a34')[:3], 1, (0,0))
@l('l_vuon', 126, 86)
def _(P):
    P.fill(topath(ov(0,-14,58,16)), hexc('#5fae5a')[:3], a=1); P.outline(ov(0,-14,58,16), 2, OL, .8); y = nha(P, 30, -24, 17, 20, '#3aa86a', 17, cs=(0,), cw=6, mw=28); sph(P, 30, y-2, 3.4, '#ffd35a', 1.4)
    for r, (yy, xs) in enumerate(((-30,(-40,-14)),(-17,(-46,-18,10,38)))):
        for i, x in enumerate(xs): poly(P, [(x-12,yy-3),(x+12,yy-3),(x+13,yy+5),(x-13,yy+5)], ['#a8744a','#6e4426','#3e2412'], w=1.7); [ (leaf(P, x-8+j*5.4, yy-3, 9, 4, -1.2+.3*(j%2), '#58c060', 1.1, False), leaf(P, x-8+j*5.4, yy-3, 9, 4, -1.9+.2*(j%2), '#3aa050', 1.1, False), sph(P, x-8+j*5.4, yy-10-(j%2)*2, 2.3, ('#ff8ac0','#ffd84a','#b08aff','#ff7a5a')[(i+r)%4], .9)) for j in range(4)]
    [ (P.ink([(x,1),(x,-9)], 4.2, OL, .95, (0,0)), P.ink([(x,1),(x,-9)], 2.6, hexc('#c89a62')[:3], 1, (0,0))) for x in range(-56,60,11)]; [ (P.ink([(-57,yy),(0,yy+1.6),(57,yy)], 3.6, OL, .95, (0,0)), P.ink([(-57,yy),(0,yy+1.6),(57,yy)], 2.0, hexc('#d8aa70')[:3], 1, (0,0))) for yy in (-7,-2.4)]
@l('l_dong', 120, 104)
def _(P):
    da(P, [(-54,0,1),(-56,-26),(-44,-56),(-20,-78),(6,-84),(32,-70),(50,-44),(56,-16),(54,0,1)], '#8a94a0', 21, '#5fb06a', 2.8, 60); glow(P, 0, -24, 30, '#6affd8', .8); q = pth([(-20,0,1),(-22,-22),(-14,-42),(0,-49),(14,-42),(22,-22),(20,0,1)]); P.rgrad(topath(q), (0,-16), 44, ['#c8fff0','#2fb0a0','#0a3a44','#061c26'], [0,.3,.7,1]); P.outline(q, 3, OL, .97); P.ink([(-20,0),(-22,-22),(-14,-42),(0,-49),(14,-42),(22,-22),(20,0)], 4.4, hexc('#c8d4dc')[:3], .95, (0,0)); q = [(math.cos(a)*11, -23+math.sin(a)*11) for a in np.linspace(0,2*math.pi,30)]; P.ink(q, 2.2, hexc('#eafff8')[:3], .95, (0,0), raw=True); P.ink([(0,-34),(4,-28),(-4,-18),(0,-12)], 2.2, hexc('#eafff8')[:3], .95, (0,0)); bac(P, 0, 0, 13, 3, 3)
    for sg in (-1,1): cot(P, sg*29, -28, 0, 3.6, '#c8d4dc'); lua(P, sg*29, -28, .20); [crystal(P, sg*x, y, s, sg*r, '#6ae8d8') for x,y,s,r in ((44,-4,.30,.3),(38,-1,.20,-.1))]
    thong(P, -34, -58, .46); thong(P, 30, -64, .40, '#3a9a5a'); [P.ink([(x,y),(x+2,y+10),(x-1,y+19)], 2.2, hexc('#4fae5a')[:3], .9, (0,.5)) for x,y in ((-12,-52),(16,-47),(-19,-44))]
@l('l_thuong', 122, 106)
def _(P):
    nen_(P, 46, 0, 6); phuong(P, 0, -6, 38, 26, '#ffeccb', '#d8a066'); cua(P, 0, -6, 8, 21); [cot(P, x, -32, -6, 3) for x in (-38,-13,13,38)]
    for sg in (-1,1):
        for j in range(5): x0 = sg*13+sg*j*5.6; poly(P, [(x0,-30),(x0+sg*5.6,-30),(x0+sg*6.6,-19),(x0+sg*1.0,-19)], ['#ff6a4a','#c8302a'] if j%2 else ['#ffffff','#e0d8c8'], w=1.2)
        poly(P, [(sg*17,-13),(sg*36,-13),(sg*36,-6),(sg*17,-6)], GO, w=1.7); [sph(P, sg*(20+j*4.6), -15, 2.7, c, 1.0) for j,c in enumerate(('#ff8a4a','#ffd84a','#8ae06a','#ff6a9a'))]
    mai(P, 0, -31, 52, 20, '#c8462f', 11); y = nha(P, 0, -49, 24, 18, '#c8462f', 17, cs=(-13,0,13), cw=4.8, mw=36); gold(P, ov(0, y+1, 9, 9), 2.4, 4); poly(P, [(-3,y-2),(3,y-2),(3,y+4),(-3,y+4)], ['#6a4010','#3a2008'], w=1.2); [dl(P, sg*45, -23, 5) for sg in (-1,1)]
    for x,y0,s in ((-52,0,9),(53,0,10),(44,0,7)): poly(P, [(x-s,y0-s*1.3),(x+s,y0-s*1.3),(x+s,y0),(x-s,y0)], GO, w=1.8); P.ink([(x-s,y0-s*.65),(x+s,y0-s*.65)], 1.5, (.2,.1,.05), .8, (0,0))
@l('l_hoi', 118, 98)
def _(P):
    for w, y in ((50,-3),(42,-10)): P.grad(topath(ov(0,y+4,w,w*.17)), (-w,0), (w,0), ['#f4f0ff','#a89ac8','#5e5284']); P.outline(ov(0,y+4,w,w*.17), 2, OL, .95); P.grad(topath(ov(0,y,w,w*.17)), (0,y-7), (0,y+7), ['#ffffff','#d8c8f0']); P.outline(ov(0,y,w,w*.17), 1.7, OL, .95)
    glow(P, 0, -30, 30, '#ffb8e0', .6); [cot(P, x, -50, -12, 3.2, '#c83a6a') for x in (-28,28)]; [cong_(P, [(sg*27,-49,1),(sg*13,-46),(sg*20,-32),(sg*24,-14,1),(sg*29,-14,1)], ['#ff9ac8','#d83a78','#8a1c4a'], w=1.8, r=4) for sg in (-1,1)]; mai(P, 0, -46, 42, 21, '#b8427a', 12, goc='#ffe08a'); mai(P, 0, -64, 20, 13, '#b8427a', 7, goc='#ffe08a'); sph(P, 0, -80, 4.4, '#ffe27a', 1.6)
    gold(P, pth([(-12,-16),(-6,-22),(4,-23),(13,-20),(19,-26),(14,-13),(6,-10),(-6,-10)]), 2, 4); glow(P, 1, -20, 13, '#ffe08a', .8)
    for sg in (-1,1): P.ink([(sg*52,-2),(sg*52,-54)], 4, OL, .95, (0,.1)); P.ink([(sg*52,-2),(sg*52,-54)], 2.2, hexc('#c89a5a')[:3], 1, (0,.1)); P.ink([(sg*52,-53),(sg*43,-45),(sg*30,-46)], 1.8, OL, .9, (0,0)); dl(P, sg*44, -38, 4.2); dl(P, sg*52, -46, 4.6)
@l('l_tien', 106, 100)
def _(P):
    nen_(P, 43, 0, 8); poly(P, [(-35,-40),(35,-40),(37,-8),(-37,-8)], ['#f0e0c0','#c8a878','#8a6a44'], w=2.4); [P.ink([(-36,y),(36,y)], 1.3, (.35,.22,.12), .45, (0,0)) for y in (-32,-24,-16)]; q = pth([(-13,-8,1),(-13,-26),(0,-35),(13,-26),(13,-8,1)]); P.grad(topath(q), (-12,-30), (12,-8), ['#a87a4a','#6e4424','#3e2210']); P.outline(q, 2.4, OL, .95); [P.ink([(x,-10),(x,-29)], 1.4, (.12,.06,.03), .8, (0,0)) for x in (-6,0,6)]; gold(P, ov(0,-17,4.4,4.4), 1.6, 2); [cua(P, sg*25, -14, 4.6, 15) for sg in (-1,1)]; [cot(P, sg*36, -40, -8, 3.6, '#c8902f') for sg in (-1,1)]; bac(P, 0, 0, 9, 3, 2.8)
    mai(P, 0, -36, 47, 22, '#d89a2a', 11, goc='#fff0a8'); mai(P, 0, -55, 24, 14, '#d89a2a', 7, goc='#fff0a8'); glow(P, 0, -46, 16, '#ffe08a', .7); gold(P, ov(0,-46,11,11), 2.6, 5); poly(P, [(-3.6,-49.6),(3.6,-49.6),(3.6,-42.4),(-3.6,-42.4)], ['#7a4a10','#3a2008'], w=1.4)
    for x,y,s in ((-44,0,1),(-34,1,.8),(43,0,1.05)): q = pth([(x-9*s,y-7*s,1),(x-6*s,y,1),(x+6*s,y,1),(x+9*s,y-7*s,1),(x+4*s,y-4.6*s),(x,y-9*s),(x-4*s,y-4.6*s)]); gold(P, q, 1.8, 3)
@l('l_cong', 126, 104)
def _(P):
    glow(P, 0, -32, 40, '#7ab8ff', .75); [da_vien(P, sg*52, 0, 9, '#98a2b0', 3+sg) for sg in (-1,1)]; q = ov(0,-30,21,28); P.rgrad(topath(q), (0,-30), 28, ['#ffffff','#8ad0ff','#3a5ad8','#1a1c6a'], [0,.3,.7,1]); [P.ink([(math.cos(a+k*2.1)*(3+k*7), -30+math.sin(a+k*2.1)*(4+k*9)) for k in np.linspace(0,2.5,16)], 2.6, (1,1,1), .75, (.1,.6), raw=True) for a in (0,2.1,4.2)]
    [cot(P, sg*26, -70, -4, 5.4) for sg in (-1,1)]; [cot(P, sg*46, -48, -4, 4.4) for sg in (-1,1)]; poly(P, [(-34,-66),(34,-66),(34,-58),(-34,-58)], ['#ff7a5a','#c8302a','#7a1418'], w=2); [poly(P, [(sg*26,-44),(sg*52,-44),(sg*52,-37),(sg*26,-37)], ['#ff7a5a','#c8302a','#7a1418'], w=2) for sg in (-1,1)]; poly(P, [(-13,-78),(13,-78),(12,-60),(-12,-60)], ['#3a5ac8','#1f2f80'], w=2); [ (P.ink([(sg*7,-62),(-sg*6,-76)], 3.8, OL, .95, (0,.4)), P.ink([(sg*7,-62),(-sg*6,-76)], 2.2, hexc('#eaf2fa')[:3], 1, (0,.4))) for sg in (-1,1)]; [mai(P, sg*46, -46, 18, 12, '#4a5a9a', 6) for sg in (-1,1)]; mai(P, 0, -76, 40, 18, '#4a5a9a', 10); bac(P, 0, 0, 19, 3, 2.6)
    for sg in (-1,1): P.ink([(sg*60,0),(sg*60,-60)], 3.8, OL, .95, (0,.1)); P.ink([(sg*60,0),(sg*60,-60)], 2, hexc('#c89a5a')[:3], 1, (0,.1)); cong_(P, [(sg*59,-59,1),(sg*46,-55),(sg*48,-46),(sg*45,-41,1),(sg*52,-43),(sg*59,-42,1)], ['#5ab0ff','#2a5ac8','#142a7a'], w=1.8, r=3)
@l('l_tuyen', 128, 98)
def _(P):
    for x in (-52,-34,-16,2,20,38,54): P.ink([(x,-6),(x,8)], 5.6, OL, .95, (0,0)); P.ink([(x,-6),(x,8)], 3.4, hexc('#8a5c38')[:3], 1, (0,0))
    poly(P, [(-58,-12),(58,-12),(60,-4),(-60,-4)], GO, w=2.2); [P.ink([(x,-12),(x+.6,-4)], 1.2, (.2,.1,.05), .7, (0,0)) for x in range(-52,58,8)]; [cot(P, x, -44, -12, 3) for x in (-40,-18,4)]; [cot(P, x, -40, -12, 2.4, de=False) for x in (-29,-7)]; poly(P, [(-42,-20),(6,-20),(6,-17),(-42,-17)], ['#e85a42','#a82a22'], w=1.5); mai(P, -18, -40, 36, 21, '#2f9ac0', 11); mai(P, -18, -58, 17, 13, '#2f9ac0', 6); sph(P, -18, -73, 3.8, '#ffd35a', 1.4); dl(P, -47, -30, 4.6)
    glow(P, 36, -26, 24, '#8af0ff', .8); poly(P, [(24,-12),(48,-12),(44,-19),(28,-19)], NG, w=1.8); [P.ink([(36,-20),(36+d*.5,-46),(36+d,-22)], 3.6, (.75,.96,1), .9, (.3,.3)) for d in (-16,-9,9,16)]; P.ink([(36,-18),(36,-50)], 5.4, (.92,1,1), .95, (.1,.5)); sph(P, 36, -21, 4, '#8ae8ff', 1.4)
@l('l_mo', 120, 100)
def _(P):
    da(P, [(-54,0,1),(-55,-24),(-40,-52),(-14,-70),(14,-74),(38,-58),(52,-32),(55,-10),(54,0,1)], '#9a8878', 31, '#7aa860', 2.8, 60); q = pth([(-19,0,1),(-19,-30),(-10,-38),(10,-38),(19,-30),(19,0,1)]); P.rgrad(topath(q), (0,-10), 40, ['#ffb85a','#6a3a1a','#1c100c','#0c0808'], [0,.24,.62,1]); P.outline(q, 2.6, OL, .97)
    for x in (-20,20): poly(P, [(x-4,-40),(x+4,-40),(x+4.6,0),(x-4.6,0)], GO, w=2.2)
    poly(P, [(-28,-47),(28,-47),(28,-39),(-28,-39)], GO, w=2.2); dl(P, 0, -31, 4.4); [P.ink([(sg*4,0),(sg*2.4,-16)], 2.4, hexc('#c8d0d8')[:3], .95, (0,0)) for sg in (-1,1)]; [P.ink([(-7,y),(7,y)], 2.6, hexc('#8a5c34')[:3], 1, (0,0)) for y in (-3,-8,-13)]
    [crystal(P, x, y, s, r, c) for x,y,s,r,c in ((-42,-6,.42,-.25,'#5ad0ff'),(-33,-2,.28,.2,'#8ae8ff'),(-30,-48,.30,-.3,'#7ad8ff'),(28,-52,.32,.3,'#b08aff'),(44,-30,.26,.5,'#b08aff'))]; poly(P, [(30,-17),(54,-17),(50,-4),(34,-4)], ['#9aa6b4','#5a6674','#323c46'], w=2.2); [sph(P, x, 0, 3.8, '#6a7684', 1.6) for x in (36,48)]; [crystal(P, x, y, .20, r, c) for x,y,r,c in ((36,-15,-.3,'#5ad0ff'),(43,-17,.1,'#ffd35a'),(49,-15,.4,'#5ad0ff'))]

def ve_l(ten, k=TLL):
    f, w, h = L[ten]; kit.K = math.ceil(3*k); P = kit.Part(ten, w, h+10, w/2, h-1); f(P); W, H = round(w*k), round((h+10)*k); a = P.b.makeImageSnapshot().toarray(colorType=kit.skia.ColorType.kRGBA_8888_ColorType).astype(np.float32)/255; al = a[...,3:4]; return cv2.resize(np.dstack([a[...,:3]*al, al]), (W, H), interpolation=cv2.INTER_AREA)
if __name__ == '__main__':
    A = sys.argv[1] if len(sys.argv) > 1 else 'l_'
    if A.startswith('l_'):
        ks = [k for k in L if any(k.startswith(p) for p in A.split(','))]; W = 1700; x = y = 8; cao = 0; o = []
        for k in ks:
            a = ve_l(k); h, w = a.shape[:2]
            if x+w+8 > W: x = 8; y += cao+8; cao = 0
            o.append((a, x, y)); x += w+8; cao = max(cao, h)
        B = bg(y+cao+8, W, (.50,.72,.52), (.36,.60,.46)); [over(B, a, x, y) for a,x,y in o]; save(B, '/tmp/nui.png'); print(len(ks))
