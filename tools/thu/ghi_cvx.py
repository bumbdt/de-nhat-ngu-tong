# ghi hệ số mười chủ vị diện vào chuvd.rs và chiến lực đo được vào can.rs: ghi_cvx.py <cây mã> <tệp ra của chinh_chu>
import re, sys
R=sys.argv[1]; t=open(sys.argv[2]).read(); X=eval(re.search(r'^CVX (.*)$',t,re.M).group(1)); D=[float(a) for a in re.findall(r'^CV \d+ đo (\d+)',t,re.M)]
p=R+'/src/chuvd.rs'; s=open(p).read(); i=s.index('pub const CV: [Cv; 10] = ['); j=s.index('\n];',i); b=s[i:j]; n=0
def f(m):
    global n; x=X[n]; n+=1; return '%s(%s, %s))' % (m.group(1), x[0], x[1])
b=re.sub(r'(cv\(\d+, "\w+", &\[[^\]]*\], \[[^\]]*\], )\([\d.]+, [\d.]+\)\)',f,b); assert n==10, n
open(p,'w').write(s[:i]+b+s[j:])
from math import log10, floor
tr=lambda x: round(x/10**max(floor(log10(x))-2,0))*10**max(floor(log10(x))-2,0)
p=R+'/src/can.rs'; s=open(p).read(); s=re.sub(r'pub const CHU: \[f64; 10\] = \[[^\]]*\];','pub const CHU: [f64; 10] = [%s];' % ', '.join('%.1f'%tr(d) for d in D),s); open(p,'w').write(s); print(X, D)
