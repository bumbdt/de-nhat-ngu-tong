# Chạy: pip install skia-python opencv-python-headless numpy; python3 tools/nhan_dang/dong.py
# Đóng các bộ phận nhân dạng vào một tấm ảnh 2048 (màu gốc ở trên, mặt nạ nhuộm nửa cỡ ở dưới) và bảng toạ độ cho Rust.
import sys, os
from tay import *
from multiprocessing import Pool
W, H, OX, OY = 760, 860, 420, 340
def blink(P, fem):
    ey = 3.0; h = 9.6 if fem else 8.0
    for cx, w, far_ in ((-3.0,14.0,0),(32.0,9.0,1)):
        q = topath(ov(cx-(0 if far_ else 1.0), ey-.6, w*1.10, h*1.22)); P.fill(q, SK['lt']); P.dark(topath(ov(cx, ey-h*.6, w*1.0, h*.5)), .30, 2.0, hexc(SK['sh'])[:3])
        if far_: P.ink([(cx-w*1.0,ey+h*.05),(cx-w*.1,ey+h*.62),(cx+w*1.02,ey+h*.02),(cx+w*1.3,ey-h*.15)], h*.36, INK, 1, (.3,.4), n=50)
        else: P.ink([(cx+w*1.0,ey+h*.10),(cx+w*.1,ey+h*.66),(cx-w*1.02,ey+h*.10),(cx-w*1.38,ey-h*.16)], h*.38, INK, 1, (.3,.4), n=50)
def inhead(P, f):
    for q in (P.c,P.cm): q.save(); q.translate(HX,HY)
    f()
    for q in (P.c,P.cm): q.restore()
def job(name):
    P = Part(name, W, H, OX, OY); a = name.split('_'); k = a[0]
    if k == 'choang': back(P, a[1])
    elif k == 'xa': far(P, a[1])
    elif k == 'gan': near(P, a[1])
    elif k == 'vat': skirt(P, a[1])
    elif k == 'than': torso(P, a[1], int(a[2])); belt(P, a[1], int(a[2])); (scarf_neck(P) if a[1]=='sat' else None)
    elif k == 'dau': head(P, int(a[2]), a[1], 0, HX, HY)
    elif k == 'sung': inhead(P, lambda: horns(P))
    elif k == 'toc': inhead(P, lambda: hairback(P, int(a[1])))
    elif k == 'khan': scarf(P)
    elif k == 'nham': inhead(P, lambda: blink(P, int(a[1])))
    A, M = P.out(); ys, xs = np.where(A[...,3] > .004); x0,x1,y0,y1 = xs.min(),xs.max()+1,ys.min(),ys.max()+1
    if x0 == 0 or y0 == 0 or x1 == W or y1 == H: print('CHẠM MÉP', name, x0,y0,x1,y1)
    x0,y0 = max(0,x0-2)&~1, max(0,y0-2)&~1; x1,y1 = min(W,(x1+3)&~1), min(H,(y1+3)&~1); return name, A[y0:y1,x0:x1], M[y0:y1,x0:x1], int(x0-OX), int(y0-OY)
R5 = ['tuong','su','tran','sat','ve']
NAMES = ['choang_tuong','choang_ve']+[f'{k}_{r}' for k in ('xa','gan','vat') for r in R5]+[f'than_{r}_{g}' for r in R5 for g in (0,1)]+[f'dau_{r}_{g}' for r in ('su','sat') for g in (0,1)]+['sung','toc_0','toc_1','khan','nham_0','nham_1']
if __name__ == '__main__':
    with Pool(2) as p: L = p.map(job, NAMES, 1)
    S = 2048; HB_ = 1536; pos = {}; free = [(0,0,S,HB_)]
    for n,A,M,_,_ in sorted(L, key=lambda l: -max(l[1].shape[:2])*1000-min(l[1].shape[:2])):   # maxrects
        h,w = A.shape[0]+8, A.shape[1]+8; best = min(((min(fw-w,fh-h),fx,fy) for fx,fy,fw,fh in free if fw >= w and fh >= h), default=None)
        if best is None: sys.exit('không đủ chỗ: '+n)
        _,x,y = best; pos[n] = (x+4,y+4); nf = []
        for fx,fy,fw,fh in free:
            if x >= fx+fw or x+w <= fx or y >= fy+fh or y+h <= fy: nf.append((fx,fy,fw,fh)); continue
            if x > fx: nf.append((fx,fy,x-fx,fh))
            if x+w < fx+fw: nf.append((x+w,fy,fx+fw-x-w,fh))
            if y > fy: nf.append((fx,fy,fw,y-fy))
            if y+h < fy+fh: nf.append((fx,y+h,fw,fy+fh-y-h))
        free = [r for i,r in enumerate(nf) if r[2] > 8 and r[3] > 8 and not any(j != i and o[0] <= r[0] and o[1] <= r[1] and o[0]+o[2] >= r[0]+r[2] and o[1]+o[3] >= r[1]+r[3] and (o != r or j < i) for j,o in enumerate(nf))]
    T = np.zeros((S,S,4), np.float32); C = np.zeros((HB_,S,3), np.float32); rs = []
    for n,A,M,dx,dy in L:
        x,y = pos[n]; h,w = A.shape[:2]; T[y:y+h,x:x+w] = A; a = M[...,3:4]; pm = M[...,:3]; p = 4
        a_ = cv2.copyMakeBorder(a[...,0], p,p,p,p, cv2.BORDER_CONSTANT); q_ = cv2.copyMakeBorder(pm, p,p,p,p, cv2.BORDER_CONSTANT); w_ = cv2.GaussianBlur(a_, (0,0), 1.6)[...,None]; b_ = cv2.GaussianBlur(q_, (0,0), 1.6)/np.maximum(w_,1e-4)
        c = np.where(a_[...,None] > .6, q_/np.maximum(a_[...,None],1e-3), np.clip(b_,0,1)); C[y-p:y+h+p, x-p:x+w+p] = c   # nong mặt nạ ra ngoài mép
        rs.append(f'    ("{n}", [{x}, {y}, {w}, {h}, {dx}, {dy}]),')
    T[HB_:,:,:3] = cv2.resize(C, (S,S-HB_), interpolation=cv2.INTER_AREA); T[HB_:,:,3] = 1
    im = np.clip(T*255+.5,0,255).astype(np.uint8); out = os.path.dirname(os.path.abspath(__file__))+'/../../'
    cv2.imwrite(out+'assets/nguoi.png', cv2.cvtColor(im, cv2.COLOR_RGBA2BGRA), [cv2.IMWRITE_PNG_COMPRESSION, 9])
    open(out+'src/nguoi_bang.rs','w').write("// Tạo tự động bởi tools/nhan_dang/dong.py: x, y, rộng, cao trong ảnh; lệch gốc so với chân cổ.\npub const BANG: [(&str, [i16; 6]); %d] = [\n%s\n];\n" % (len(rs), '\n'.join(rs)))
    print(sum(l[1].shape[0]*l[1].shape[1] for l in L)/1e6, 'M điểm; cao nhất', max(pos[n][1]+A.shape[0] for n,A,_,_,_ in L))
