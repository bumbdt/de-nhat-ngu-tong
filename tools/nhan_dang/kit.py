# Bộ cọ vẽ: mọi bộ phận vẽ bằng đường cong, tô khối, nét mực thon đầu, tóc theo từng sợi.
import skia, numpy as np, cv2, math
K = 3  # vẽ ở 3x rồi thu về
def hexc(h, a=1.0): h = h.lstrip('#'); h = ''.join(c*2 for c in h) if len(h) == 3 else h; return (int(h[0:2],16)/255, int(h[2:4],16)/255, int(h[4:6],16)/255, a)
def col(c, a=None):
    if isinstance(c, str): c = hexc(c)
    if isinstance(c, (int, float)): c = (c, c, c, 1.0)
    if len(c) == 3: c = (*c, 1.0)
    if a is not None: c = (c[0], c[1], c[2], c[3]*a)
    return skia.Color4f(*[float(max(0, min(1, v))) for v in c])
def mix(a, b, t):
    a = hexc(a) if isinstance(a, str) else a; b = hexc(b) if isinstance(b, str) else b
    if isinstance(a, (int, float)): a = (a, a, a, 1.0)
    if isinstance(b, (int, float)): b = (b, b, b, 1.0)
    a = tuple(a) + ((1.0,) if len(a) == 3 else ()); b = tuple(b) + ((1.0,) if len(b) == 3 else ())
    return tuple(a[i] + (b[i]-a[i])*t for i in range(4))
def spl(pts, closed=False, n=14):
    """Catmull-Rom hướng tâm. Điểm có phần tử thứ ba là góc nhọn."""
    P = [np.array(p[:2], float) for p in pts]; C = [len(p) > 2 for p in pts]; m = len(P); out = []
    segs = m if closed else m-1
    for i in range(segs):
        p1, p2 = P[i], P[(i+1) % m]
        p0 = P[(i-1) % m] if (closed or i > 0) else 2*p1-p2
        p3 = P[(i+2) % m] if (closed or i+2 < m) else 2*p2-p1
        if C[i]: p0 = 2*p1-p2
        if C[(i+1) % m]: p3 = 2*p2-p1
        d1 = max(np.linalg.norm(p1-p0)**.5, 1e-4); d2 = max(np.linalg.norm(p2-p1)**.5, 1e-4); d3 = max(np.linalg.norm(p3-p2)**.5, 1e-4)
        t1 = (p1-p0)/d1 - (p2-p0)/(d1+d2) + (p2-p1)/d2; t2 = (p2-p1)/d2 - (p3-p1)/(d2+d3) + (p3-p2)/d3
        t1 *= d2; t2 *= d2
        for j in range(n):
            t = j/n; out.append((2*t**3-3*t*t+1)*p1 + (t**3-2*t*t+t)*t1 + (-2*t**3+3*t*t)*p2 + (t**3-t*t)*t2)
    if not closed: out.append(P[-1])
    return np.array(out)
def resamp(a, n):
    d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(a, axis=0), axis=1))]; t = np.linspace(0, d[-1], n)
    return np.c_[np.interp(t, d, a[:,0]), np.interp(t, d, a[:,1])]
def topath(a, closed=True):
    b = skia.PathBuilder() if hasattr(skia, 'PathBuilder') else None
    if b is not None:
        b.moveTo(*map(float, a[0]))
        for p in a[1:]: b.lineTo(*map(float, p))
        if closed: b.close()
        return b.detach()
    p = skia.Path(); p.moveTo(*map(float, a[0])); [p.lineTo(*map(float, q)) for q in a[1:]]
    if closed: p.close()
    return p
def normals(a):
    t = np.gradient(a, axis=0); l = np.linalg.norm(t, axis=1, keepdims=True); t = t/np.maximum(l, 1e-6); return np.c_[-t[:,1], t[:,0]]
MAT = {'fix': (0,0,0), 'd1': (1,0,0), 'd2': (0,1,0), 'glow': (0,0,1), 'd1g': (1,0,1), 'd2g': (0,1,1)}
class Part:
    """Hai lớp: màu gốc và mặt nạ nhuộm (đỏ: màu nhuộm 1, lục: màu nhuộm 2, lam: phát sáng). Vùng nhuộm vẽ bằng xám, 0.5 là đúng màu nhuộm."""
    def __init__(s, name, w, h, ox, oy):
        s.name, s.w, s.h, s.ox, s.oy = name, w, h, ox, oy
        s.b = skia.Surface(w*K, h*K); s.m = skia.Surface(w*K, h*K); s.c = s.b.getCanvas(); s.cm = s.m.getCanvas()
        for c in (s.c, s.cm): c.clear(0); c.scale(K, K); c.translate(ox, oy)
    def clip(s, path):
        for c in (s.c, s.cm): c.save(); c.clipPath(path, skia.ClipOp.kIntersect, True)
    def unclip(s):
        for c in (s.c, s.cm): c.restore()
    def _p(s, c, a=1.0, blur=0, mode=None, shader=None):
        p = skia.Paint(AntiAlias=True); p.setColor4f(col(c, a))
        if blur > 0: p.setMaskFilter(skia.MaskFilter.MakeBlur(skia.kNormal_BlurStyle, blur))
        if mode is not None: p.setBlendMode(mode)
        if shader is not None: p.setShader(shader)
        return p
    def fill(s, path, c, mat='fix', a=1.0):
        s.c.drawPath(path, s._p(c, a)); s.cm.drawPath(path, s._p((*MAT[mat], 1.0), a))
    def grad(s, path, p0, p1, cols, pos=None, mat='fix', a=1.0):
        cs = [col(c).toColor() for c in cols]; sh = skia.GradientShader.MakeLinear([p0, p1], cs, pos)
        s.c.drawPath(path, s._p((1,1,1), a, shader=sh)); s.cm.drawPath(path, s._p((*MAT[mat], 1.0), a))
    def rgrad(s, path, p0, r, cols, pos=None, mat='fix', a=1.0):
        cs = [col(c).toColor() for c in cols]; sh = skia.GradientShader.MakeRadial(p0, r, cs, pos)
        s.c.drawPath(path, s._p((1,1,1), a, shader=sh)); s.cm.drawPath(path, s._p((*MAT[mat], 1.0), a))
    # các lớp sau chỉ tác động lớp màu
    def dark(s, path, a=.3, blur=1.5, c=(0.16,0.08,0.18)): s.c.drawPath(path, s._p(c, a, blur, skia.BlendMode.kMultiply if False else None))
    def light(s, path, a=.3, blur=1.5, c=(1,1,1)): s.c.drawPath(path, s._p(c, a, blur))
    def ink(s, pts, w=2.0, c=(0.15,0.09,0.13), a=1.0, tp=(.25,.35), blur=0, n=40, raw=False, bias=0.0, canvas=None):
        """nét thon hai đầu; tp: phần thuôn ở đầu và cuối"""
        p = resamp(np.asarray(pts, float) if raw else spl(pts), n); t = np.linspace(0, 1, n)
        q = np.minimum(np.where(tp[0] > 0, np.clip(t/max(tp[0],1e-6), 0, 1), 1), np.where(tp[1] > 0, np.clip((1-t)/max(tp[1],1e-6), 0, 1), 1)); q = np.sin(q*math.pi/2)**.8
        N = normals(p); ww = (w/2*q)[:,None]; A = p + N*ww*(1+bias); B = p - N*ww*(1-bias)
        (canvas or s.c).drawPath(topath(np.r_[A, B[::-1]]), s._p(c, a, blur))
    def outline(s, poly, w=2.0, c=(0.15,0.09,0.13), a=1.0, lo=.55, sd=(0.5,0.85), closed=True):
        """viền kín, dày hơn ở phía khuất sáng"""
        n = max(60, int(np.sum(np.linalg.norm(np.diff(poly, axis=0), axis=1))/2.0)); pp = np.r_[poly, poly[:1]] if closed else poly; p = resamp(pp, n)
        N = normals(p); area = np.sum(p[:-1,0]*p[1:,1]-p[1:,0]*p[:-1,1]); N = N*(-1 if area > 0 else 1); d = np.clip(N@np.array(sd), 0, 1); ww = w*(lo+(1.15-lo)*d); ww = cv2.GaussianBlur(ww.reshape(-1,1).astype(np.float32), (1,9), 2).ravel() if n > 20 else ww
        A = p+N*(ww*.35)[:,None]; B = p-N*(ww*.65)[:,None]
        for i in range(n-1): pass
        s.c.drawPath(topath(np.r_[A, B[::-1]]), s._p(c, a))
    def vol(s, path, r=10, up=.35, dn=.45, L=(-0.45,-0.8), cd=(0.12,0.06,0.20), cl=(1,1,1), gain=1.0):
        """tô khối phồng: coi vùng như gối mềm, sáng từ trên trái"""
        W, H = s.w*K, s.h*K; sf = skia.Surface(W, H); c = sf.getCanvas(); c.clear(0); c.setMatrix(s.c.getTotalMatrix()); c.drawPath(path, s._p((1,1,1)))
        m = sf.makeImageSnapshot().toarray()[...,3].astype(np.float32)/255; q = max(1, int(r*K/12)); sm = cv2.resize(m, (max(2,W//q), max(2,H//q)), interpolation=cv2.INTER_AREA)
        g = cv2.GaussianBlur(sm, (0,0), r*K/q/2.0); g = np.minimum(1, g)**1.0; gx = cv2.Sobel(g, cv2.CV_32F, 1, 0, ksize=3); gy = cv2.Sobel(g, cv2.CV_32F, 0, 1, ksize=3); sc = r*K/q*.42*gain
        nx, ny = -gx*sc, -gy*sc; nz = 1/np.sqrt(1+nx*nx+ny*ny); l = np.array([*L, .75]); l = l/np.linalg.norm(l); d = (nx*l[0]+ny*l[1]+l[2])*nz - l[2]
        d = cv2.resize(d, (W,H), interpolation=cv2.INTER_CUBIC); A = np.zeros((H,W,4), np.float32); pos = np.clip(d*1.6,0,1)*up; neg = np.clip(-d*1.6,0,1)*dn; al = np.where(d > 0, pos, neg)*m
        for i in range(3): A[...,i] = np.where(d > 0, cl[i], cd[i])*al
        A[...,3] = al; s.img(A)
    def img(s, A, mode=None):
        a = np.clip(A*255, 0, 255).astype(np.uint8).copy(); im = skia.Image.fromarray(a, colorType=skia.ColorType.kRGBA_8888_ColorType, alphaType=skia.AlphaType.kPremul_AlphaType) if False else skia.Image.MakeRasterData(skia.ImageInfo.Make(a.shape[1], a.shape[0], skia.ColorType.kRGBA_8888_ColorType, skia.AlphaType.kPremul_AlphaType), skia.Data.MakeWithCopy(a.tobytes()), a.shape[1]*4)
        s.c.save(); s.c.resetMatrix(); s.c.drawImage(im, 0, 0); s.c.restore()
    def hair(s, A, B, base, hi, n=60, mat='d1', lo=None, band=.38, bw=.13, seed=1, w=2.2, dark=.55, edge=True, cap=None, tone=.16, gl=.9, seg=48, band2=None):
        """lọn tóc giữa hai đường biên A, B (cùng chiều gốc tới ngọn), dệt bằng từng sợi; band: vị trí vệt bóng"""
        rng = np.random.RandomState(seed); a = resamp(spl(A), 60); b = resamp(spl(B), 60); poly = np.r_[a, b[::-1]]; path = topath(poly); lo = lo if lo is not None else mix(base, (0,0,0), .45)
        s.fill(path, mix(base, lo, .35), mat); s.clip(path); t = np.linspace(0, 1, seg+1)
        for i in range(n):
            u = (i+.5)/n + (rng.rand()-.5)*1.1/n; u2 = u + (rng.rand()-.5)*.14; g = (1-t)[:,None]*u + t[:,None]*u2; ra = resamp(a, seg+1); rb = resamp(b, seg+1); p = ra*(1-g)+rb*g; N = normals(p)
            jt = (rng.rand()-.5)*.10; tn = (rng.rand()-.5)*2*tone; ed = 1-abs(2*u-1)**2.2; ww = w*(.6+.8*rng.rand())
            br = np.exp(-((t-band-jt)/bw)**2)*gl*(.45+.55*rng.rand())
            if band2: br = br + np.exp(-((t-band2[0]-jt)/band2[1])**2)*band2[2]*(.4+.6*rng.rand())
            # mỗi sợi là một dải tam giác, màu chuyển liền từng đỉnh nên vệt bóng không lộ ô vuông
            C = []
            for j in range(seg+1):
                sh = (.30+.70*ed)*(1-.25*t[j]); c = mix(lo, base, max(0, min(1, sh+tn))); C.append(mix(c, hi, float(min(1, br[j]*ed))))
            hw = (ww*(1-.55*t**2)/2)[:,None]; A_, B_ = p+N*hw, p-N*hw; V, K_ = [], []
            for j in range(seg+1):
                k = col(C[j], .85).toColor(); V += [skia.Point(*map(float, A_[j])), skia.Point(*map(float, B_[j]))]; K_ += [k, k]
            s.c.drawVertices(skia.Vertices(skia.Vertices.VertexMode.kTriangleStrip_VertexMode, V, None, K_), skia.Paint(AntiAlias=True), skia.BlendMode.kDst)
        s.unclip()
        if edge:
            ic = mix(lo, (0,0,0), dark); s.ink(a, 1.7, ic, .9, (.12,.05), raw=True, n=60); s.ink(b, 1.7, ic, .9, (.12,.05), raw=True, n=60)
        return poly
    def out(s):
        """trả về (rgba thẳng, mặt nạ rgb đã nong) ở cỡ 1x"""
        def g(sf): a = sf.makeImageSnapshot().toarray(colorType=skia.ColorType.kRGBA_8888_ColorType) if True else None; return a.astype(np.float32)/255
        a = g(s.b); al = a[...,3:4]; pm = a[...,:3]*al if s.b.imageInfo().alphaType() != 0 and True else a[...,:3]
        A = np.dstack([pm, al]); A = cv2.resize(A, (s.w, s.h), interpolation=cv2.INTER_AREA)
        m = g(s.m); ml = m[...,3:4]; M = np.dstack([m[...,:3]*ml, ml]); M = cv2.resize(M, (s.w, s.h), interpolation=cv2.INTER_AREA)
        return A, M
def tint(A, M, t1, t2, glow=1.0):
    """A premul, M premul mặt nạ; trả về premul đã nhuộm (giống shader trong game)"""
    al = np.maximum(A[...,3:4], 1e-5); c = np.clip(A[...,:3]/al, 0, 1); ma = np.maximum(M[...,3:4], 1e-5); m = np.clip(M[...,:3]/ma, 0, 1)*(M[...,3:4] > 1e-4)
    g = c.mean(axis=2, keepdims=True)
    def T(t): t = np.array(t[:3])[None,None]; return np.where(g < .5, t*2*g, t+(1-t)*(2*g-1))
    o = c*(1-np.clip(m[...,0:1]+m[...,1:2],0,1)) + T(t1)*m[...,0:1] + T(t2)*m[...,1:2]
    return np.dstack([o*A[...,3:4], A[...,3:4]])
def over(dst, src, x=0, y=0):
    h, w = src.shape[:2]; H, W = dst.shape[:2]; x0, y0 = max(0,x), max(0,y); x1, y1 = min(W,x+w), min(H,y+h)
    if x1 <= x0 or y1 <= y0: return
    s = src[y0-y:y1-y, x0-x:x1-x]; d = dst[y0:y1, x0:x1]; dst[y0:y1, x0:x1] = s + d*(1-s[...,3:4])
def bg(h, w, c0=(0.05,0.09,0.20), c1=(0.02,0.04,0.10)):
    t = np.linspace(0,1,h)[:,None,None]; a = np.ones((h,w,4), np.float32); a[...,:3] = np.array(c0)*(1-t)+np.array(c1)*t; return a
def save(a, path, sc=1.0):
    im = np.clip(a[...,:3]*255,0,255).astype(np.uint8)[...,::-1]
    if sc != 1: im = cv2.resize(im, None, fx=sc, fy=sc, interpolation=cv2.INTER_LANCZOS4 if sc > 1 else cv2.INTER_AREA)
    cv2.imwrite(path, im)
def shift(pts, dx, dy, s=1.0, r=0.0):
    c, n = math.cos(r), math.sin(r); o = []
    for p in pts: x, y = p[0]*s, p[1]*s; o.append((x*c-y*n+dx, x*n+y*c+dy, *p[2:]))
    return o
