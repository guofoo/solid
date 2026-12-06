import sys,re
m=sys.argv[1]
for f in sys.argv[2:]:
    L=open(f,errors='replace').read().split('\n')
    cur=None; per={}
    for l in L:
        mm=re.match(r'^test (\S+) \.\.\. ?(.*)$',l)
        if mm:
            cur=mm.group(1); per.setdefault(cur,[0,0,'?'])
            r=mm.group(2).strip()
            if r in('ok','FAILED'): per[cur][2]=r
            continue
        if cur is None: continue
        if l.startswith('RY-INV-PASS'): pass
        if l.startswith('RY-MUT-APPLIED'): per[cur][0]+=1
        if l.endswith(' ok') or l=='ok': per[cur][2]='ok'
        if l.endswith('FAILED') : per[cur][2]='FAILED'
    # libtest prints result at line end after output: handle 'ok' alone lines
    mut_pass=[t for t,v in per.items() if v[0]>0 and v[2]=='ok']
    mut_fail=[t for t,v in per.items() if v[0]>0 and v[2]!='ok']
    print(f"{m} {f.split('-')[-1]}: tests with the mutation applied {len(mut_pass)+len(mut_fail)}, failed {len(mut_fail)}, PASSED {len(mut_pass)}: {' '.join(mut_pass)}")
