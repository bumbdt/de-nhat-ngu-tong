# đọc các bản mô phỏng, tính mức SUC_BOSS mới: chương 1-6 lấy đội yếu nhất, từ chương 7 lấy đội yếu thứ nhì (người chơi rất ít phải nuôi thêm, còn lại thì vừa sức); đội mạnh hẳn thì đã có trum_suc nâng boss theo
# chinhsuc.py <cây mã> <tệp mô phỏng ...>
import re, sys, math
R = sys.argv[1]; B = eval(re.search(r'BOSS: \[f64; 25\] = (\[[^\]]*\])', open(R + '/src/can.rs').read()).group(1)); p = R + '/src/mophong.rs'; s = open(p).read(); m = re.search(r'const SUC_BOSS: \[f64; 25\] = (\[[^\]]*\])', s); S = eval(m.group(1)); L = []
for f in sys.argv[2:]: L.append({int(a): float(b.replace('.', '')) for a, b in re.findall(r'chương\s+(\d+) xong .*?CP3 ([\d.]+) /', open(f).read())})
o = []
for i in range(25):
    v = sorted(d[i + 1] / B[i] for d in L if i + 1 in d); g = (v[0] if i < 6 else v[min(1, len(v) - 1)]) if v else 1; muc = [2.2, 1.6, 1.45, 1.35, 1.3, 1.2][i] if i < 6 else 1.12; k = min(max(g / muc, 0.75), 2.2); o.append(round(S[i] * k, 2)); print(i + 1, 'tỉ lệ', ' '.join('%.2f' % x for x in v), '-> nhân %.2f' % k, S[i], o[-1])
open(p, 'w').write(s[:m.start(1)] + str(o) + s[m.end(1):])
