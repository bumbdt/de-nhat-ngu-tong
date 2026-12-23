from toc import *
# gốc toạ độ: chân cổ (0,0). Eo khoảng y=150, đuôi bắt đầu y=182.
PAL = {
 'tuong': dict(a='#a52a36', b='#6d1522', c='#d8545a', tr='#e2b659', inn='#f0d9c8', met=('#ffe9b0','#c8953c','#5e3a14')),
 'su':    dict(a='#f1efea', b='#aab3cc', c='#ffffff', tr='#6fb3ab', inn='#dcebea', met=('#ffffff','#b9c8cf','#5f7480')),
 'tran':  dict(a='#3a5f9e', b='#1c2f5c', c='#6f9bd8', tr='#e9d49a', inn='#eaf2fb', met=('#fff3c4','#e6bb58','#8a5a1e')),
 'sat':   dict(a='#3a344e', b='#17131f', c='#665d82', tr='#a83348', inn='#4a4360', met=('#f4f6fa','#98a2b4','#3c4456')),
 've':    dict(a='#2f7078', b='#143c46', c='#5fb0b2', tr='#dcb869', inn='#e6efec', met=('#f2fbff','#93abba','#3f5564')),
}
OUTL = (.10,.07,.14)
def fold(P, pts, w=6, a=.35, c=(.10,.07,.22), hi=.30, side=1, crisp=True):
    p = resamp(spl(pts), 36); N = normals(p)
    P.ink(p, w, c, a, (.15,.6), blur=1.6, raw=True, n=36); P.ink(p+N*side*w*.75, w*.8, (1,1,1), a*hi*1.6, (.2,.6), blur=1.6, raw=True, n=36)
    if crisp: P.ink(p, 1.5, c, min(1,a*1.9), (.1,.7), raw=True, n=36)
def cloth(P, poly, c0, c1, g0=None, g1=None, r=14, folds=(), w=2.0, mat='fix', a=1.0, up=.30, dn=.45, fade=None, oc=OUTL, hem=None):
    q = topath(poly); x0,y0 = poly.min(0); x1,y1 = poly.max(0); g0 = g0 or (x0,y0); g1 = g1 or (x1,y1)
    if fade: P.grad(q, g0, g1, [col(c0,a) and (*mix(c0,c0,0)[:3],a), (*mix(c0,c1,.6)[:3],a*fade[1]), (*mix(c1,c1,0)[:3],a*fade[2])], [0,fade[0],1], mat)
    else: P.grad(q, g0, g1, [c0,mix(c0,c1,.45),c1], [0,.5,1], mat, a)
    P.clip(q); P.vol(q, r, up, dn)
    for f in folds: fold(P, *f) if isinstance(f, tuple) else fold(P, f)
    P.unclip()
    if hem:
        for h in hem: P.ink(h[0], h[1]+1.8, oc, .9, (0,0), n=50); P.ink(h[0], h[1], h[2], 1, (0,0), n=50); P.ink(np.array(spl(h[0]))+np.array([-.6,-.8]), h[1]*.35, (1,1,1), .5, (.1,.1), raw=True, n=50)
    if w: P.outline(poly, w, oc, .95 if not fade else .75)
def scales(P, path, x0, y0, nx, ny, s, met, a=1.0, skew=0.0):
    P.clip(path)
    for j in reversed(range(ny)):
        for i in range(nx):
            x = x0+(i+(j&1)*.5)*s+skew*j; y = y0+j*s*.78; q = spl([(x-s*.52,y-s*.45,1),(x+s*.52,y-s*.45,1),(x+s*.50,y+s*.30),(x+s*.30,y+s*.66),(x,y+s*.84),(x-s*.30,y+s*.66),(x-s*.50,y+s*.30)],True); p = topath(q)
            P.grad(p, (x-s*.3,y-s*.5), (x+s*.3,y+s*.6), [met[0],met[1],met[2]], [0,.45,1], 'fix', a); P.outline(q, 1.1, mix(met[2],(0,0,0),.55)[:3], .8)
    P.unclip()
def fist(P, x, y, r=0.0, s=1.0, glove=None):
    """nắm tay cầm cán, cán đi dọc trục y của bàn tay"""
    c = glove or (SK['lt'],SK['md']); T = lambda l: shift(l, x, y, s, r); q = spl(T([(-13,-10),(-3,-14),(9,-12.5),(13.5,-5),(13,8),(8,13),(-5,13.5),(-13,9)]),True); p = topath(q)
    P.grad(p, tuple(T([(-10,-12)])[0]), tuple(T([(10,12)])[0]), list(c)); P.vol(p, 6, .3, .4)
    for k in (-5.6,.6,6.8): P.ink(T([(12.6,k),(5,k+.6),(1.5,k+1.4)]), 1.5, (.50,.24,.26) if not glove else OUTL, .85, (.1,.5))
    P.ink(T([(-12,-3),(-3,-6),(5,-9)]), 1.5, (.50,.24,.26) if not glove else OUTL, .75, (.2,.4)); P.outline(q, 1.7, (.50,.24,.26) if not glove else OUTL, .95)
def fingers(P, x, y, r, s, segs, palm):
    """bàn tay: lòng bàn tay rồi các ngón"""
    T = lambda l: shift(l, x, y, s, r); IN = (.50,.24,.26)
    def fin(a, b, c, w):
        p = resamp(spl(T([a,b,c])), 24); t = np.linspace(0,1,24); N = normals(p); ww = (w*s/2*(1-.25*t)*np.sqrt(np.clip(1-((t-.86)/.14).clip(0)**2,0.02,1)))[:,None]; q = np.r_[p+N*ww, (p-N*ww)[::-1]]; P.grad(topath(q), tuple(p[0]), tuple(p[-1]), [SK['lt'],SK['hi']]); P.outline(q, 1.4, IN, .9)
    for sg in segs: fin(*sg)
    q = spl(T(palm),True); p = topath(q); P.grad(p, tuple(q.min(0)), tuple(q.max(0)), [SK['hi'],SK['md']]); P.vol(p, 6, .25, .35); P.outline(q, 1.6, IN, .95)
def neck(P, fem):
    w = 0 if fem else 4
    q = spl([(-17-w,-58,1),(18+w,-40,1),(15+w,-14),(22+w,4),(30,14,1),(0,40,1),(-34,16,1),(-20-w,2),(-15-w,-20)],True); p = topath(q); P.grad(p, (-20,-40), (30,20), [SK['md'],SK['lt'],SK['hi']]); P.clip(p)
    P.dark(topath(spl([(-60,-70),(60,-70),(46,-22),(24,-20),(2,-24),(-22,-34)],True)), .62, 3.5, hexc(SK['sh'])[:3]); P.dark(topath(spl([(-40,-50),(-14,-40),(-12,0),(-30,20)],True)), .4, 4, hexc(SK['sh'])[:3])
    P.ink([(14,-18),(6,2),(1,15)], 2.0, hexc(SK['sh'])[:3], .8, (.4,.4), blur=.6); P.ink([(-18,13),(-6,14),(0,18)], 1.6, hexc(SK['sh'])[:3], .8, (.4,.3)); P.unclip(); P.outline(q, 1.7, (.50,.24,.26), .9)
def torso(P, role, fem):
    c = PAL[role]; neck(P, fem); f = fem; sl, sr = (-58,44) if f else (-70,52); wl, wr = (-29,33) if f else (-37,41)
    con = [(-22,3,1),(-40,12),(sl,24),(sl-2,44),(sl+13 if f else sl+12,78),(wl-6 if f else wl-7,112),(wl,146,1),(wr,146,1),(wr+9 if f else wr+7,112),(sr+9 if f else sr+7,74),(sr+4,46),(sr,24),(33,11),(20,1,1),(4,28)]
    poly = spl(con, True); path = topath(poly)
    if role in ('su','tran','sat'):
        cloth(P, poly, c['c'], c['b'], (-50,0), (46,150), 26, [([(-46,44),(-30,80),(-24,140)],8,.30),([(46,60),(34,100),(26,142)],8,.34),([(-10,96),(-14,120),(-12,146)],6,.26),([(12,100),(12,124),(10,146)],6,.26)] + ([([(-40,74),(-20,92),(4,90)],7,.26),([(46,72),(30,90),(12,90)],7,.28)] if f else []), 2.0)
        P.clip(path)
        # áo lót trắng, vạt chéo
        inn = spl([(-20,2,1),(3,62,1),(24,0,1),(16,-8,1),(2,30,1),(-14,-6,1)],True); cloth(P, inn, c['inn'], mix(c['inn'],(.45,.5,.7),.35), r=6, w=1.6)
        lapR = [(21,-3),(16,30),(-2,72),(-34,118),(-46,150)]; lapL = [(-22,0),(-10,34),(8,74),(34,112),(46,146)]
        for l, sd in ((lapL,1),(lapR,-1)):
            s = resamp(spl(l), 40); N = normals(s)*sd; w = 15 if not role=='sat' else 11; q = np.r_[s, (s+N*-w)[::-1]]; p = topath(q)
            P.ink(s-N*(w+3), 7, (.08,.05,.20), .35, (.05,.05), blur=2.2, raw=True); P.grad(p, tuple(s[0]), tuple(s[-1]), [mix(c['tr'],(1,1,1),.25),c['tr'],mix(c['tr'],(0,0,0),.35)]); P.vol(p, 6, .35, .35); P.outline(q, 1.7, OUTL, .95)
            if role != 'sat':
                P.ink(s-N*w*.5, 1.6, mix(c['tr'],(1,1,1),.65)[:3], .9, (.02,.02), raw=True)
                for k in range(3,38,5): m = s[k]-N[k]*w*.5; P.fill(topath(ov(m[0],m[1],2.3,2.3)), mix(c['tr'],(1,1,1),.75)[:3])
        P.unclip(); P.outline(poly, 2.0, OUTL, .95)
        if role == 'sat':  # dây da chéo ngực
            s = resamp(spl([(sl+6,30),(-18,72),(20,112),(wr+2,138)]), 40); N = normals(s); q = np.r_[s+N*6,(s-N*6)[::-1]]; cloth(P, q, '#7a5236', '#3a2416', r=5, w=1.6)
            for k in (10,20,30): gold(P, spl([(s[k][0]-5,s[k][1]-6,1),(s[k][0]+6,s[k][1]-3,1),(s[k][0]+5,s[k][1]+6,1),(s[k][0]-6,s[k][1]+4,1)],True), 1.4, 3, PAL['sat']['met'])
    else:
        cloth(P, poly, c['c'], c['b'], (-50,0), (46,150), 26, [], 2.0); m = c['met']
        ch = spl([(-34,20,1),(-54 if not f else -46,48),(-46 if not f else -38,92),(-34 if not f else -28,122,1),(4,130),(38 if not f else 32,122,1),(48 if not f else 40,88),(48 if not f else 40,46),(32,18,1),(4,34)],True); p = topath(ch); P.fill(p, m[2]); scales(P, p, -60, 22, 12, 15, 11.5, m); P.vol(p, 26, .42, .55); P.outline(ch, 2.0, OUTL, .95)
        P.ink([(-34,20),(4,34),(32,18)], 8, OUTL, .95, (0,0)); P.ink([(-34,20),(4,34),(32,18)], 5.5, c['tr'], 1, (0,0)); P.ink([(-33,18.6),(4,32.4),(31,16.6)], 1.8, (1,1,1), .6, (.1,.1))
        # hộ tâm kính
        for x,y,a,b in ((8,72,19,20),): 
            q = ov(x,y,a,b); gold(P, q, 1.9, 9); q2 = ov(x,y,a*.66,b*.66); P.rgrad(topath(q2), (x-4,y-6), a, ['#ffffff',m[0],m[1],m[2]]); P.outline(q2, 1.5, OUTL, .9); gem(P, x, y, 6, 7)
        P.ink([(-48 if not f else -41,58),(-22,64),(-11,68)], 6, OUTL, .9, (0,0)); P.ink([(-48 if not f else -41,58),(-22,64),(-11,68)], 4, c['tr'], 1, (0,0)); P.ink([(27,68),(38,64),(47 if not f else 40,58)], 6, OUTL, .9, (0,0)); P.ink([(27,68),(38,64),(47 if not f else 40,58)], 4, c['tr'], 1, (0,0))
        # cổ áo lót
        inn = spl([(-24,4,1),(3,34,1),(24,0,1),(17,-9,1),(2,18,1),(-17,-8,1)],True); cloth(P, inn, c['inn'], mix(c['inn'],(.45,.5,.7),.35), r=6, w=1.6)
def belt(P, role, fem):
    c = PAL[role]; wl, wr = (-31,35) if fem else (-39,43)
    q = spl([(wl,137,1),(2,144),(wr,136,1),(wr+3,150),(wr+4,164,1),(2,173),(wl-4,165,1),(wl-3,150)],True); p = topath(q); P.grad(p, (wl,140), (wr,165), [(.62,)*3,(.50,)*3,(.26,)*3], [0,.4,1], 'd2'); P.clip(p); P.vol(p, 12, .4, .5)
    for y in (146,153,160): P.ink([(wl-6,y-1),(2,y+7),(wr+6,y-2)], 1.4, (.05,.04,.14), .55, (.1,.2))
    P.unclip(); P.outline(q, 1.9, OUTL, .95)
    for y in (138.5,166): P.ink([(wl-2,y),(2,y+7),(wr+2,y-1)], 4.6, OUTL, .9, (0,0)); P.ink([(wl-2,y),(2,y+7),(wr+2,y-1)], 2.9, c['tr'], 1, (0,0))
    gold(P, spl([(-3,141,1),(7,137),(17,141,1),(21,155),(17,169,1),(7,173),(-3,169,1),(-7,155)],True), 1.7, 6, c['met'] if role in('su','sat') else ('#fff3c4','#e6bb58','#8a5a1e')); gem(P, 7, 155, 6.5, 8)
def skirt(P, role):
    """vạt áo buông trên phần đầu đuôi, hất về phía sau"""
    c = PAL[role]; a, b, cc = c['a'], c['b'], c['c']; arm = role in ('tuong','ve')
    pans = [([(-34,160,1),(-60,196),(-96,236),(-146,268),(-178,276,1),(-142,300),(-92,304),(-50,276),(-20,226),(-4,166,1)], 0), ([(40,158,1),(56,190),(58,226),(44,262),(26,292,1),(14,268),(10,226),(12,166,1)], 1), ([(-22,163,1),(-40,206),(-66,250),(-94,292),(-104,322,1),(-58,308),(-18,270),(10,220),(20,165,1)], 2)]
    for pts, k in pans:
        q = spl(pts, True); g0 = (0,160); g1 = (-120,300) if k != 1 else (36,292)
        fo = {0:[([(-28,170),(-60,226),(-130,276)],9,.34),([(-16,180),(-44,244),(-96,290)],9,.32)], 1:[([(34,172),(42,214),(32,268)],8,.34),([(22,176),(26,214),(24,250)],6,.28)], 2:[([(-8,172),(-30,226),(-78,300)],9,.34),([(6,176),(-10,226),(-46,286)],9,.32),([(-18,174),(-44,226),(-88,290)],6,.26)]}[k]
        ed = {0:[(-178,276),(-142,300),(-92,304),(-50,276)], 1:[(58,226),(44,262),(26,292),(14,268)], 2:[(-94,292),(-104,322),(-58,308),(-18,270)]}[k]
        cloth(P, q, cc, b, g0, g1, 18, fo, 2.0, fade=(.55,.97,.80)); 
        P.clip(topath(q)); cen = q.mean(0)
        for seg_ in ([pts[3:8]] if k == 0 else [pts[1:5], pts[4:7]] if k == 1 else [pts[3:7]]):   # viền chạy hai bên rồi thon lại ở mũi vạt áo
            s = resamp(spl(seg_), 50); N = normals(s); N = N*np.sign(((cen-s)*N).sum(1).mean()); e = (.45,.45) if k == 1 else (.2,.2)
            P.ink((s+N*6)[4:-4], 3.4, c['tr'], .95, e, raw=True, n=50); P.ink((s+N*11.5)[8:-8], 1.4, c['tr'], .8, e, raw=True, n=50)
        P.unclip()
    if arm:  # giáp váy hai bên
        for pts,x0 in (([(-41,158,1),(-62,186),(-70,214),(-60,232,1),(-36,226),(-12,212,1),(-8,165,1)],-84),([(44,156,1),(54,180),(54,206,1),(38,212),(22,204,1),(20,164,1)],10)):
            q = spl(pts,True); p = topath(q); P.fill(p, c['met'][2]); scales(P, p, x0, 164, 9, 8, 11.5, c['met'], skew=-1.5 if x0 < 0 else .5); P.vol(p, 16, .4, .55); P.outline(q, 2.0, OUTL, .95)
            s = resamp(spl(pts[2:6] if x0 < 0 else pts[1:5]), 40); P.ink(s, 6, OUTL, .9, (0,0), raw=True); P.ink(s, 4, c['tr'], 1, (0,0), raw=True)
    # dải thắt lưng và ngọc bội
    for pts, sd in (([(6,168),(0,206),(-18,246),(-24,290),(-46,328)],1),([(12,168),(16,204),(8,244),(10,282),(-4,316)],2)):
        s = resamp(spl(pts), 40); N = normals(s); t = np.linspace(0,1,40); w = (4.5+4.5*t)[:,None]; q = np.r_[s+N*w,(s-N*w)[::-1]]; p = topath(q); P.grad(p, tuple(s[0]), tuple(s[-1]), [(.42,)*3,(.60,)*3,(.40,)*3], None, 'd2'); P.vol(p, 6, .4, .4); P.ink(s, 1.3, (.05,.04,.14), .5, (.1,.2), raw=True); P.outline(q, 1.6, OUTL, .95)
    q = ov(7,196,8.5,9.5); P.rgrad(topath(q), (4,192), 12, ['#ffffff','#bff0dc','#4fae92']); P.outline(q, 1.6, OUTL, .9); P.fill(topath(ov(7,196,2.8,3.2)), (.10,.25,.22)); P.ink([(7,206),(6,220),(3,236)], 5, (.75,.75,.75), 1, (.1,.5)); P.cm.drawPath(topath(ov(5,221,5,17,.1)), P._p((*MAT['d2'],1)))
if __name__ == '__main__':
    W = []; cs = [((.10,.11,.20),(.35,.62,.95)),((.75,.80,.92),(.95,.45,.55)),((.55,.16,.20),(.98,.75,.35)),((.12,.40,.42),(.45,.95,.80)),((.30,.18,.40),(.80,.55,.98))]
    for i,(rl,f) in enumerate((('su',0),('tran',1),('tuong',0),('sat',1),('ve',0))):
        P = Part('b', 320, 560, 180, 215); torso(P, rl, f); skirt(P, rl); belt(P, rl, f); head(P, f, rl, 0, 13, -92); A, M = P.out(); d = bg(560,320,(0.35,0.42,0.52),(0.25,0.3,0.4)); over(d, tint(A, M, *cs[i])); W.append(d)
    save(np.concatenate(W, 1), 'than.png', 1.15)
