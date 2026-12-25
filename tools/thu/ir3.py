# ir3.py <tệp NGU_GHI_SH> [hàm...]: đo từng hàm shader bằng trình biên dịch Adreno mã nguồn mở của Mesa (ir3, chip 750): số lệnh, số thanh ghi, số đợt điểm ảnh chạy song song
import sys,re,subprocess,os,tempfile
B='/home/claude/mesa/b25/src/gallium/drivers/freedreno/ir3_compiler'; CHIP=os.environ.get('CHIP','0x43051401')
def do(v,f,them=()):
    d=tempfile.mkdtemp(); open(d+'/a.vert','w').write(v+'\n'); open(d+'/a.frag','w').write(f+'\n')
    r=subprocess.run([B,'--gpu',CHIP,d+'/a.vert',d+'/a.frag'],capture_output=True,text=True,timeout=300); o=r.stdout+r.stderr
    if r.returncode: return None,o[-600:]
    g=lambda p:(lambda m:int(m.group(1)) if m else 0)(re.search(p,o)); k=dict(lenh=g(r'(\d+) instr,'),nop=g(r'(\d+) nops'),mov=g(r'non-nops, (\d+) mov'),half=g(r'(\d+) half'),full=g(r'(\d+) full'),cat2=g(r'(\d+) cat2'),cat3=g(r'(\d+) cat3'),cat4=g(r'(\d+) cat4'),tex=g(r'(\d+) cat5'),ss=g(r'(\d+) sstall'),sy=g(r'(\d+) systall'))
    k['dot']=g(r'WAVES (\d+)'); k['co']=g(r'SIZE (\d+)'); return k,o
def ham(fs):
    out={}; p=0
    for m in re.finditer(r'^(vec4|float|vec2|vec3|mat2|void) (\w+)\(',fs,re.M):
        i=fs.index('{',m.start()); n=0
        for j in range(i,len(fs)):
            if fs[j]=='{': n+=1
            elif fs[j]=='}':
                n-=1
                if n==0: break
        out[m.group(2)]=fs[m.start():j+1]
    return out
def in_(ten,k):
    if k is None: print(f'{ten:16} HỎNG'); return
    print(f"{ten:16} {k['lenh']:6} lệnh {k['full']:3} thanh ghi | {k['dot']:2} đợt x {k['co']} | tính {k['cat2']+k['cat3']+k['cat4']:5} ảnh {k['tex']:3} | chờ ss {k['ss']:4} sy {k['sy']:4}")
if __name__=='__main__':
    q=[x.strip('\n') for x in open(sys.argv[1]).read().split('\n=====\n')]; v=q[0]; f=q[2]; H=ham(f); than=f[:f.index('void main()')]
    if len(sys.argv)<3:
        for ten,s in zip(('NHẸ','THƯỜNG','THIÊN Y'),q[1:]): in_(ten,do(v,s)[0])
    ds=sys.argv[2:]
    if ds==['het']: ds=list(dict.fromkeys(re.findall(r'o = (\w+)\(',H['main'])))
    for h in ds:
        goi=re.search(r'o = ('+h+r'\([^;]*\));',H['main']).group(1); main='void main() {\n  float t = _Time.x, k = inf.x; vec4 o;\n  o = '+goi+';\n  gl_FragColor = o;\n}'
        k,o=do(v,than+main); in_(h,k)
        if k is None: print(o)
