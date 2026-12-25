#!/bin/bash
# như ck.sh nhưng cho cây mã khác: ckk.sh <thư mục mã> <thư mục dựng> check|build|test
cd $1; export RUSTFLAGS="-L /tmp/lib" CARGO_TARGET_DIR=$2; echo 900 > /proc/self/oom_score_adj; L=${3:-check}; A="--release --message-format=json"; [ $L = test ] && A="--release --no-run --message-format=json"
timeout 590 cargo $L $A 2>/dev/null | python3 -c "
import sys,json
n=0
for l in sys.stdin:
    try: d=json.loads(l)
    except: continue
    if d.get('reason')=='compiler-artifact' and d.get('executable') and 'game' in d['executable']: print('->', d['executable'])
    if d.get('reason')!='compiler-message': continue
    m=d['message']; sp=[s for s in m['spans'] if s['is_primary']]
    if sp and 'vendor/' in sp[0]['file_name']: continue
    if m['level'] not in ('error','warning'): continue
    if m['message'].startswith('aborting') or 'warnings emitted' in m['message']: continue
    n+=1
    if n>40: continue
    w=sp[0] if sp else None
    print(m['level'].upper(), (w['file_name']+':'+str(w['line_start'])+':'+str(w['column_start'])) if w else '', m['message'][:260], '|', (w['label'] or '')[:160] if w else '')
    for c in m.get('children',[])[:2]:
        if c['level'] in ('help','note') and m['level']=='error': print('    ', c['message'][:200])
print('tong', n)
"
