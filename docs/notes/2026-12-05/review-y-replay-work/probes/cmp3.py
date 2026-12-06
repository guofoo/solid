import sys,os
R='/private/tmp/claude-501/s/283008210176/scratchpad/reviewY'
def same(a,b):
    ta,tb=open(a+'.txt').read(),open(b+'.txt').read()
    ea,eb=os.path.exists(a+'.solid'),os.path.exists(b+'.solid')
    if ea!=eb: return 'save differs (one saved)'
    if ea and open(a+'.solid','rb').read()!=open(b+'.solid','rb').read(): return 'saved bytes differ'
    la,lb=ta.splitlines(),tb.splitlines()
    if len(la)!=len(lb): return 'lines differ'
    for x,y in zip(la,lb):
        if x==y: continue
        px,py=x.split(),y.split()
        if len(px)!=len(py) or px[0] not in('P','R'): return 'differs: '+x[:100]+' | '+y[:100]
        for u,v in zip(px,py):
            if u==v: continue
            try:
                if abs(float(u)-float(v))>1e-9: return 'number differs: '+x[:80]+' | '+y[:80]
            except ValueError: return 'differs: '+x[:80]
    return 'same'
for st in sys.argv[1:] or ['corpus','corpus2','old']:
    files=open(f'{R}/parts/{st}/files').read().split()
    tally={}
    for i,f in enumerate(files):
        a=f'{R}/replay/out/main-{st}/{i:03d}'; b=f'{R}/replay/out/branch-{st}/{i:03d}'
        r=same(a,b)
        oa=open(a+'.txt').read().startswith('OPEN ERROR'); ob=open(b+'.txt').read().startswith('OPEN ERROR')
        key=r if r=='same' else r.split(':')[0]
        key+=f' (main {"refused" if oa else "opened"}, branch {"refused" if ob else "opened"})'
        tally.setdefault(key,[]).append(f)
    for k,v in tally.items(): print(st,len(v),k, v[:4] if not k.startswith('same') else '')
