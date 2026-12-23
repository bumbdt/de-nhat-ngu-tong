from kit import *
SK = dict(hi='#fff3ea', lt='#fde3d4', md='#f3c6b2', sh='#d99a8c', dp='#a8606a'); INK = (0.20,0.10,0.14)
def eye(P, cx, cy, w, h, far, fem, iris='d2'):
    """mắt phượng nhìn sang phải; w, h nửa rộng, nửa cao"""
    ol = -1  # đuôi mắt bên trái (mắt gần), mắt xa đuôi bên phải
    s = 1 if far else -1
    # lòng trắng
    up = [(cx-w*1.0, cy+h*.10,1),(cx-w*.55, cy-h*.78),(cx+w*.05, cy-h*1.0),(cx+w*.62, cy-h*.66),(cx+w*1.0, cy+h*.18,1)]
    dn = [(cx+w*.55, cy+h*.72),(cx-w*.05, cy+h*.92),(cx-w*.62, cy+h*.66)]
    if not far: up[0] = (cx-w*1.04, cy-h*.16, 1)
    else: up[4] = (cx+w*1.02, cy-h*.08, 1)
    poly = spl(up+dn, True); path = topath(poly); P.fill(path, '#fbf6f4'); P.clip(path)
    P.dark(topath(spl([(cx-w*1.3,cy-h*1.4),(cx+w*1.3,cy-h*1.4),(cx+w*1.2,cy-h*.35),(cx,cy-h*.62),(cx-w*1.2,cy-h*.35)],True)), .42, 1.2, (.35,.30,.48))
    # tròng mắt
    ix = cx+w*(.12 if not far else .10); iy = cy-h*.04; rx = w*(.60 if not far else .66); ry = h*1.0
    ov = lambda x,y,a,b: (lambda q: q)(topath(np.array([(x+a*math.cos(k), y+b*math.sin(k)) for k in np.linspace(0,2*math.pi,48,endpoint=False)])))
    P.grad(ov(ix,iy,rx,ry), (ix,iy-ry), (ix,iy+ry), [(.10,)*3,(.30,)*3,(.62,)*3,(.80,)*3], [0,.42,.78,1], iris)
    P.fill(ov(ix,iy-ry*.10,rx*.46,ry*.50), '#120a18'); P.light(ov(ix+rx*.05,iy+ry*.58,rx*.55,ry*.26), .55, .8)
    P.dark(ov(ix,iy-ry*.85,rx*1.3,ry*.42), .55, .8, (.08,.03,.10))
    P.fill(ov(ix-rx*.30,iy-ry*.38,rx*.30,ry*.26), '#ffffff'); P.fill(ov(ix+rx*.42,iy+ry*.34,rx*.15,ry*.13), (1,1,1,.85))
    P.unclip()
    # mi trên dày, đuôi hất
    if not far: P.ink([(cx+w*1.02,cy+h*.12),(cx+w*.62,cy-h*.72),(cx+w*.05,cy-h*1.06),(cx-w*.58,cy-h*.86),(cx-w*1.08,cy-h*.22),(cx-w*(1.42 if fem else 1.34),cy-h*(.62 if fem else .42))], h*(.46 if fem else .40), INK, 1, (.30,.42), n=60)
    else: P.ink([(cx-w*1.02,cy+h*.10),(cx-w*.55,cy-h*.80),(cx+w*.05,cy-h*1.05),(cx+w*.66,cy-h*.74),(cx+w*1.06,cy-h*.12),(cx+w*(1.34 if fem else 1.20),cy-h*.46)], h*(.42 if fem else .36), INK, 1, (.30,.42), n=60)
    if fem and not far:
        for k in (.0,.22): P.ink([(cx-w*(1.0-k),cy-h*(.35+k*1.2)),(cx-w*(1.32-k*.9),cy-h*(.80+k*1.6))], h*.16, INK, .9, (0,.9))
    # mí trên, mi dưới
    P.ink([(cx-w*.92,cy-h*.72),(cx-w*.30,cy-h*1.36),(cx+w*.40,cy-h*1.28),(cx+w*.86,cy-h*.70)], h*.11, (.62,.34,.34), .75)
    P.ink([(cx-w*.90,cy+h*.30),(cx-w*.35,cy+h*.86),(cx+w*.30,cy+h*.92),(cx+w*.80,cy+h*.52)], h*.12, (.42,.20,.24), .65, (.5,.5))
def face(P, fem, mask=False, mark=0, dx=0, dy=0):
    """mặt nghiêng 3/4 nhìn sang phải, tâm mặt (0,0), cằm khoảng y=57"""
    c = P.c, P.cm
    for q in c: q.save(); q.translate(dx, dy)
    j = 0 if fem else 1
    con = [(-38,-34),(-20,-62),(12,-66),(36,-50),(43,-26),(41.5,-10),(43.5,3),(42,17),(36.5-j*.0,33+j*1),(27+j*1.5,48+j*2),(17+j*1,57.5+j*3),(9-j*1,57+j*3),(-6-j*2,49+j*2.5),(-23-j*2,33+j*3),(-33-j*1,12),(-38,-10)]
    poly = spl(con, True); path = topath(poly)
    P.grad(path, (-34,-20), (40,40), [SK['lt'],SK['hi'],SK['lt']], [0,.5,1]); P.clip(path)
    P.dark(topath(spl([(-60,-20),(-34,2),(-27,28),(-8,50),(12,62),(24,66),(-10,80),(-70,60)],True)), .50, 5, hexc(SK['sh'])[:3])       # quai hàm khuất
    P.dark(topath(spl([(-60,-90),(60,-90),(60,-26),(38,-30),(22,-20),(4,-26),(-14,-16),(-30,-4),(-60,10)],True)), .62, 3, hexc(SK['sh'])[:3])  # bóng tóc đổ
    P.light(topath(spl([(2,16),(14,14),(20,24),(8,32),(-4,26)],True)), .5, 5)
    for (x,y,rx,a) in ((-7,23,13,.36 if fem else .20),(34,22,8,.36 if fem else .20)): P.dark(topath(np.array([(x+rx*math.cos(k), y+5.5*math.sin(k)) for k in np.linspace(0,6.28,30)])), a, 4, (.95,.42,.42))
    # mũi
    P.dark(topath(spl([(24,8),(29,20),(30,27),(24,29),(23,18)],True)), .30, 1.6, hexc(SK['sh'])[:3]); P.light(topath(spl([(25,10),(27.5,20),(27,24),(24.5,20)],True)), .75, .9)
    P.ink([(30.5,21),(31.5,25.5),(28,27.6)], 1.7, (.62,.32,.30), .85, (.6,.4))
    P.ink([(23.5,27.5),(25.2,28.3)], 1.3, (.62,.32,.30), .6)
    # môi
    my = 39.5
    P.fill(topath(spl([(11.5,my,1),(17,my-1.8),(20.5,my-.9),(24,my-1.9),(28,my-.2,1),(24,my+3.1),(19.5,my+3.9),(15,my+2.7)],True)), '#d9727a' if fem else '#d08a86', a=.95 if fem else .75)
    P.light(topath(spl([(18,my+1.7),(23,my+1.5),(22,my+2.7),(19,my+2.8)],True)), .6, .5)
    P.ink([(10.8,my-.6),(16,my-.2),(20.3,my+.6),(24.4,my-.2),(28.8,my-1.1)], 1.7, (.48,.17,.22), .95, (.35,.35))
    P.dark(topath(spl([(15,my+6),(24,my+6),(22,my+8),(17,my+8)],True)), .22, 1.2, hexc(SK['sh'])[:3])
    P.unclip()
    # vảy ngọc trên gò má
    for i,(x,y,r) in enumerate([(-22,17,2.6),(-17.5,20.5,2.3),(-22.5,22.5,2.2),(-17,25.5,1.8),(-26,13,2.0)]):
        P.fill(topath(spl([(x-r,y,1),(x,y-r*1.1),(x+r,y,1),(x,y+r*1.5)],True)), (.82,.82,.82,1), 'd2', .75); P.light(topath(np.array([(x-.5+r*.35*math.cos(k), y-.6+r*.3*math.sin(k)) for k in np.linspace(0,6.28,12)])), .9, .3)
    P.outline(poly, 1.9, (.50,.24,.26), .95)
    # mắt, mày
    ey = 3.0; eh = 9.6 if fem else 8.0
    if fem:
        P.dark(topath(spl([(-22,ey-5),(-8,ey-13),(10,ey-10),(4,ey-6),(-10,ey-7)],True)), .30, 2.2, (.92,.36,.42)); P.dark(topath(spl([(24,ey-9),(34,ey-11),(43,ey-6),(34,ey-6)],True)), .28, 2, (.92,.36,.42))
    eye(P, -3.0, ey, 14.0, eh, False, fem); eye(P, 32.0, ey, 9.0, eh*.97, True, fem)
    if fem: P.ink([(12,-13.5),(3,-18.5),(-9,-18.5),(-21,-12)], 3.0, (.26,.16,.20), .92, (.25,.8), n=50); P.ink([(24,-13.5),(31,-18),(40,-14.5)], 2.6, (.26,.16,.20), .92, (.25,.7))
    else: P.ink([(13,-10.0),(4,-14.8),(-8,-17.6),(-23,-14.5)], 4.4, (.16,.09,.13), .96, (.22,.75), n=50); P.ink([(23.5,-10.2),(31,-15.2),(41,-15.0)], 3.8, (.16,.09,.13), .96, (.22,.7))
    # ấn giữa trán
    if mark:
        mx, myy = 18, -27
        for a,b in (((mx,myy-8),(mx,myy+7)),): P.fill(topath(spl([(mx,myy-9,1),(mx+2.4,myy-1),(mx,myy+7,1),(mx-2.6,myy-1)],True)), (.72,.72,.72), 'd2g')
        for s in (-1,1): P.fill(topath(spl([(mx+s*1.8,myy+4,1),(mx+s*5.2,myy-1),(mx+s*5.4,myy-6.5,1),(mx+s*2.6,myy-1.5)],True)), (.66,.66,.66), 'd2g')
    if mask:
        mk = spl([(-37,16,1),(-16,17.5),(6,14.5),(22,12.5),(30,11.5,1),(43.5,14.5,1),(38,34),(27,51),(16,61.5),(7,60.5),(-10,51),(-27,35)],True); q = topath(mk)
        P.grad(q, (-30,20), (34,50), ['#3a3448','#1c1826','#2c2638']); P.vol(q, 12, .30, .4); P.outline(mk, 2.0, (.05,.03,.08))
        for pts in ([(-34,22),(-10,27),(12,25)],[(-28,34),(-8,38),(14,35)],[(30,13),(27,30),(18,58)]): P.ink(pts, 1.3, (.05,.03,.08), .7)
        P.ink([(-36,18),(-14,20),(8,17),(29,14)], 1.6, (.72,.58,.36), .95, (0,.1)); P.fill(topath(spl([(24,26,1),(27,32),(24,39,1),(20.5,32)],True)), '#c9a45c'); P.light(topath(spl([(24,28),(25,32),(24,34),(22.6,32)],True)), .8, .4)
    for q in c: q.restore()
if __name__ == '__main__':
    W = []
    for fem, mk in ((0,0),(1,0),(0,1)):
        P = Part('h', 200, 200, 95, 105); face(P, fem, mk, 1); A, M = P.out(); d = bg(200,200,(0.35,0.42,0.52),(0.25,0.3,0.4)); over(d, tint(A, M, (.2,.2,.3), (.35,.62,.95))); W.append(d)
    save(np.concatenate(W, 1), 'dau.png', 2.6)
