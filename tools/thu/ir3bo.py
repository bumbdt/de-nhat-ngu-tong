# ir3bo.py <tệp NGU_GHI_SH ghi ra> "0,22,23" "24" ... : ghép từng bộ loại hình thành một shader rồi đo bằng trình biên dịch Adreno
import sys,re; sys.path.insert(0,'/home/claude/rt')
from ir3 import do,ham,in_
GOI={0:'phang()',1:'fin(t)',2:'aura(t)',3:'eye(t)',4:'circ(t)',5:'trail(t)',6:'star()',7:'water(t)',8:'floorl(t)',9:'rock(t)',10:'slash(inf.z)',11:'flame(t)',12:'wavek(t)',13:'bolt()',14:'ringk()',15:'shieldk(t)',16:'cloud(t)',17:'vortex(t)',18:'pillar(t)',19:'egg(t)',20:'giao(t)',21:'giao(t)',22:'chu()',23:'bieu()',24:'hop(t)',25:'canh()',26:'nui()',27:'nui()',28:'quai()',29:'ca(t)',30:'chieu()',31:'ca(t)'}
def main(ks):
    ks=sorted(ks); nh=[]
    for k in ks:
        if nh and nh[-1][0]==GOI[k]: nh[-1][1].append(k)
        else: nh.append([GOI[k],[k]])
    def cay(a):
        if len(a)==1: return 'o = '+a[0][0]+';'
        i=len(a)//2; return 'if (k < %.1f) { %s } else { %s }'%((a[i-1][1][-1]+a[i][1][0])/2.0,cay(a[:i]),cay(a[i:]))
    return 'void main() {\n  float t = _Time.x, k = inf.x; vec4 o;\n  '+cay(nh)+'\n  gl_FragColor = o;\n}'
def nguon(f,ks,main_=None):
    H=ham(f); m=main_ or main(ks); can=set()
    def quet(x):
        for w in re.findall(r'\b(\w+)\(',x):
            if w in H and w!='main' and w not in can: can.add(w); quet(H[w])
    quet(m); dau=f[:f.index('float h1(')]; return dau+'\n'.join(H[n] for n in H if n in can)+'\n'+m
if __name__=='__main__':
    q=[x.strip('\n') for x in open(sys.argv[1]).read().split('\n=====\n')]; v,f=q[0],q[2]
    for b in sys.argv[2:]:
        k,o=do(v,nguon(f,[int(x) for x in b.split(',')])); in_(b[:40],k)
        if k is None: print(o)
