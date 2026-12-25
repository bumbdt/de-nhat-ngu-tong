import re
from playwright.sync_api import sync_playwright
import sys
s=open((sys.argv[1] if len(sys.argv)>1 else '/home/claude/de-nhat-ngu-tong')+'/src/fx.rs').read()
v,f=re.findall(r'r#"(.*?)"#',s,re.S)[:2]; f=f.replace("CHK","46.0").replace("CHR","92.0")
with sync_playwright() as p:
 b=p.chromium.launch(args=['--use-gl=swiftshader','--enable-unsafe-swiftshader']);g=b.new_page()
 print(g.evaluate('''([v,f])=>{const g=document.createElement('canvas').getContext('webgl');if(!g)return 'no gl';const m=(t,s)=>{const x=g.createShader(t);g.shaderSource(x,s);g.compileShader(x);return [x,g.getShaderInfoLog(x),g.getShaderParameter(x,g.COMPILE_STATUS)]};const a=m(g.VERTEX_SHADER,v),c=m(g.FRAGMENT_SHADER,f);const q=g.createProgram();g.attachShader(q,a[0]);g.attachShader(q,c[0]);g.linkProgram(q);return JSON.stringify([a[2],a[1],c[2],c[1],g.getProgramParameter(q,g.LINK_STATUS),g.getProgramInfoLog(q)])}''',[v,f]))
