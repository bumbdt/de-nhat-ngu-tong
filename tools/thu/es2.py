# es2.py <tệp do NGU_GHI_SH ghi ra>: thử dựng cả shader đủ loại và shader nhẹ bằng WebGL (cùng ngữ pháp GLES 2 của điện thoại)
import sys
from playwright.sync_api import sync_playwright
q=[x.strip('\n') for x in open(sys.argv[1]).read().split('\n=====\n')]; v=q[0]
with sync_playwright() as p:
 b=p.chromium.launch(args=['--use-gl=swiftshader','--enable-unsafe-swiftshader']);g=b.new_page()
 for ten,s in zip(('nhẹ','thường','thiên y'),q[1:]):
  print(ten,len(s),g.evaluate('''([v,f])=>{const g=document.createElement('canvas').getContext('webgl');if(!g)return 'no gl';const m=(t,s)=>{const x=g.createShader(t);g.shaderSource(x,s);g.compileShader(x);return [x,g.getShaderInfoLog(x),g.getShaderParameter(x,g.COMPILE_STATUS)]};const a=m(g.VERTEX_SHADER,v),c=m(g.FRAGMENT_SHADER,f);const q=g.createProgram();g.attachShader(q,a[0]);g.attachShader(q,c[0]);g.linkProgram(q);return JSON.stringify([a[2],a[1],c[2],c[1],g.getProgramParameter(q,g.LINK_STATUS),g.getProgramInfoLog(q),g.getProgramParameter(q,g.ACTIVE_UNIFORMS)])}''',[v,s]))
