from kit import *
from dau import *
HB = (.40,.40,.40); HL = (.10,.10,.10); HH = (.86,.86,.86)
def ov(x,y,a,b,r=0,n=40): return np.array([(x+a*math.cos(k)*math.cos(r)-b*math.sin(k)*math.sin(r), y+a*math.cos(k)*math.sin(r)+b*math.sin(k)*math.cos(r)) for k in np.linspace(0,2*math.pi,n,endpoint=False)])
def gold(P, poly, w=1.8, r=6, c=('#fff3c4','#e6bb58','#8a5a1e')):
    q = topath(poly); y0, y1 = poly[:,1].min(), poly[:,1].max(); x0, x1 = poly[:,0].min(), poly[:,0].max(); P.grad(q, (x0,y0), (x1*.4+x0*.6,y1), list(c), [0,.45,1]); P.vol(q, r, .55, .45); P.outline(poly, w, (.30,.16,.05), .95)
def gem(P, x, y, a, b, mat='d2'):
    q = ov(x,y,a,b); p = topath(q); P.grad(p, (x,y-b), (x,y+b), [(.35,)*3,(.55,)*3,(.85,)*3], None, mat+'g' if mat in('d1','d2') else mat); P.light(topath(ov(x-a*.3,y-b*.35,a*.35,b*.28)), .95, .3); P.outline(q, 1.2, (.25,.14,.08), .9)
def lock(P, sp, wd, seed=1, n=None, band=.35, bw=.12, w=2.0, edge=True, gl=.9, band2=None, base=HB):
    """lọn tóc theo sống và bề rộng"""
    s = resamp(spl(sp), 50); t = np.linspace(0,1,50); ww = np.interp(t, np.linspace(0,1,len(wd)), wd)/2; N = normals(s); A = s+N*ww[:,None]; B = s-N*ww[:,None]
    return P.hair(A[::3].tolist()+[A[-1]], B[::3].tolist()+[B[-1]], base, HH, n or max(8, int(max(wd)*1.1)), 'd1', HL, band, bw, seed, w, edge=edge, gl=gl, band2=band2)
def earfin(P, x=-37, y=4, s=1.0, r=0.0):
    """tai vây"""
    tips = [(-20,-34),(-42,-27),(-52,-9),(-46,9),(-28,20)]; pts = [(0,-8,1)]
    for i,(a,b) in enumerate(tips):
        pts.append((a,b,1))
        if i < len(tips)-1: a2,b2 = tips[i+1]; pts.append(((a+a2)*.5*.80, (b+b2)*.5*.80))
    pts += [(-4,12,1),(4,2)]; pts = shift(pts, x, y, s, r); q = spl(pts, True); p = topath(q)
    P.grad(p, (x,y), (x-50*s,y-8*s), [(.42,)*3,(.60,)*3,(.92,)*3], None, 'd2', .94); P.clip(p)
    for a,b in tips:
        e = shift([(a,b)], x, y, s, r)[0]; P.ink([(x,y),((x+e[0])/2,(y+e[1])/2-2*s),e], 3.4*s, (1,1,1), .42, (0,.6)); P.ink([(x,y+1.6*s),((x+e[0])/2,(y+e[1])/2),(e[0],e[1]+2*s)], 1.3*s, (.10,.08,.20), .55, (0,.4))
    P.dark(topath(ov(x-2,y,16*s,18*s)), .45, 5, (.10,.06,.22)); P.unclip(); P.outline(q, 1.7, (.12,.10,.24), .9)
def hair_front(P, fem, role, hi):
    # khối tóc trên đầu
    P.hair([(16,-74),(-14,-82),(-44,-62),(-56,-26),(-54,14),(-46,40)], [(16,-58),(-2,-51),(-22,-32),(-33,-8),(-37,14),(-40,40)], HB, HH, 46, 'd1', HL, .36, .10, 3, 2.3, edge=False, band2=(.80,.08,.35))
    P.hair([(12,-74),(32,-72),(48,-52),(53,-26),(51,2),(46,22)], [(14,-58),(28,-52),(40,-36),(45.5,-16),(46,4),(45,22)], HB, HH, 22, 'd1', HL, .34, .10, 5, 2.1, edge=False)
    P.ink([(14,-74),(-14,-82),(-44,-62),(-56,-26),(-54,14)], 2.2, (.06,.05,.09), .95, (.1,.1)); P.ink([(12,-74),(32,-72),(48,-52),(53,-26),(51,2)], 2.2, (.06,.05,.09), .95, (.1,.1))
def bangs(P, fem, role):
    # tóc mai, mái rủ
    lock(P, [(46,-34),(51,-8),(49,24),(51,56),(46,84)], [9,10,8,5,0], 21, 9, .3, .12)
    if fem:
        lock(P, [(14,-66),(28,-50),(38,-32),(43,-14),(45,2)], [12,13,10,6,0], 9, 13, .42, .12)
        lock(P, [(17,-66),(4,-54),(-12,-38),(-24,-18),(-30,4)], [12,19,16,9,0], 8, 18, .42, .12)
        lock(P, [(18,-64),(18,-50),(12,-38),(2,-29)], [6,8,6,0], 12, 8, .4, .14)
        lock(P, [(15,-64),(22,-50),(27,-38),(28,-28)], [5,7,5,0], 14, 7, .4, .14)
    else:
        lock(P, [(18,-68),(34,-52),(43,-30),(45,-8),(41,14)], [12,13,10,7,0], 9, 13, .40, .12)
        lock(P, [(16,-68),(-2,-56),(-18,-36),(-27,-12),(-29,14)], [14,18,14,9,0], 8, 18, .40, .12)
        lock(P, [(20,-66),(15,-50),(6,-34),(3,-14)], [8,9,7,0], 12, 9, .40, .14)
        lock(P, [(17,-64),(26,-50),(31,-36),(31,-22)], [6,7,5,0], 14, 7, .40, .14)
def sidelock(P, fem):
    lock(P, [(-42,-20),(-48,14),(-44,48),(-34,84),(-36,122),(-26,160)] if fem else [(-42,-20),(-48,14),(-46,48),(-38,82),(-42,116),(-34,146)], [12,16,15,12,8,0], 31, 16, .26, .08, band2=(.62,.07,.6))
def horns(P):
    for sp, s in (([(-30,-66),(-44,-88),(-48,-112),(-40,-134)], 10), ([(34,-68),(46,-88),(50,-108),(46,-126)], 8)):
        q = resamp(spl(sp), 40); t = np.linspace(0,1,40); N = normals(q); w = (s*(1-t)**.7/2)[:,None]; poly = np.r_[q+N*w, (q-N*w)[::-1]]; gold(P, poly, 1.8, 5)
        for k in (.18,.32,.46): i = int(k*39); a = q[i]+N[i]*w[i]*.9; b = q[i]-N[i]*w[i]*.9; P.ink([a,(a+b)/2+(0,2),b], 1.2, (.35,.18,.06), .8, (.2,.2))
        i = 17; d = -1 if sp[0][0] < 0 else 1; b = q[i]; gold(P, spl([(b[0],b[1]+4,1),(b[0]+d*10,b[1]-4),(b[0]+d*15,b[1]-16,1),(b[0]+d*5,b[1]-9),(b[0],b[1]-4,1)],True), 1.5, 4)
def bun(P, fem, role):
    if fem:
        for (x,y,a,b,r,sd) in ((-26,-88,25,15,-.55,41),(24,-86,18,13,.45,42),(-2,-96,22,19,0,43)):
            u = np.linspace(-1,1,14); A = [(x+a*k*math.cos(r)+b*math.sqrt(max(0,1-k*k))*math.sin(r), y+a*k*math.sin(r)-b*math.sqrt(max(0,1-k*k))*math.cos(r)) for k in u]; B = [(x+a*k*math.cos(r)-b*math.sqrt(max(0,1-k*k))*math.sin(r), y+a*k*math.sin(r)+b*math.sqrt(max(0,1-k*k))*math.cos(r)) for k in u]
            P.hair(A, B, HB, HH, 24, 'd1', HL, .42, .13, sd, 2.0)
        # trâm hoa sen, chuỗi ngọc rủ
        for i in range(5): a = -math.pi/2+(i-2)*.52; x,y = -2,-76; q = spl([(x,y,1),(x+math.cos(a-.24)*15,y+math.sin(a-.24)*15),(x+math.cos(a)*25,y+math.sin(a)*25,1),(x+math.cos(a+.24)*15,y+math.sin(a+.24)*15)],True); gold(P, q, 1.5, 4)
        gem(P, -2, -78, 5.5, 5.5)
        for x0,y0,L in ((-34,-74,34),(-41,-70,26)): 
            P.ink([(x0,y0),(x0-3,y0+L*.5),(x0-4,y0+L)], 1.5, '#e6bb58', 1, (0,0))
            for k in (.35,.65,1.0): q = ov(x0-3.6*k,y0+L*k,2.7,2.9); P.rgrad(topath(q), (x0-3.6*k-1,y0+L*k-1), 4, ['#ffffff','#dfe6f4','#93a0bd']); 
        gold(P, spl([(-64,-92,1),(-30,-84),(6,-80,1),(-30,-79)],True), 1.4, 3); gem(P, -64, -92, 5, 5)
    else:
        P.hair([(-24,-76),(-29,-98),(-14,-116),(4,-112),(12,-94),(10,-76)][:3]+[(-6,-119)], [(12,-76),(16,-94),(8,-110),(-6,-119)], HB, HH, 26, 'd1', HL, .45, .14, 44, 2.2)
        lock(P, [(-6,-112),(-26,-126),(-52,-122),(-74,-104)], [12,17,12,0], 46, 14, .4, .14); lock(P, [(-6,-110),(-24,-112),(-44,-100),(-58,-78)], [10,14,9,0], 47, 12, .4, .14)
        gold(P, spl([(-25,-76,1),(-27,-90),(-15,-99,1),(-6,-94),(-2,-110,1),(3,-94),(12,-98,1),(17,-88),(14,-75,1),(-6,-70)],True), 1.8, 6); gem(P, -3, -85, 5.5, 6.5)
        gold(P, spl([(-54,-92,1),(-20,-86),(38,-80,1),(-20,-82)],True), 1.4, 3); gem(P, -54, -92, 4.5, 4.5)
def head(P, fem, role, hi=False, dx=0, dy=0, r=0.0):
    for q in (P.c,P.cm): q.save(); q.translate(dx,dy); q.rotate(r)
    if hi: horns(P)
    face(P, fem, role=='sat', 1)
    hair_front(P, fem, role, hi); bangs(P, fem, role); sidelock(P, fem); earfin(P, -40, 6, .92); bun(P, fem, role)
    for q in (P.c,P.cm): q.restore()
if __name__ == '__main__':
    W = []; cs = [((.10,.11,.20),(.35,.62,.95)),((.75,.80,.92),(.95,.45,.55)),((.55,.16,.20),(.98,.75,.35)),((.12,.40,.42),(.45,.95,.80))]
    for i,(fem,rl,hi) in enumerate(((0,'su',0),(1,'su',1),(0,'sat',1),(1,'tran',0))):
        P = Part('h', 260, 340, 135, 155); head(P, fem, rl, hi); A, M = P.out(); d = bg(340,260,(0.35,0.42,0.52),(0.25,0.3,0.4)); over(d, tint(A, M, *cs[i])); W.append(d)
    save(np.concatenate(W, 1), 'toc.png', 1.7)
