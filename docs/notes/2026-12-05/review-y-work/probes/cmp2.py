import sys,os
S=sys.argv[1]
main_files=open(S+'/parts/corpus/files').read().split()
idx={f:i for i,f in enumerate(main_files)}
def pairs():
    for i,f in enumerate(main_files):
        yield f, S+'/out-main/%03d'%i, S+'/out-branch/%03d'%i
    for j,f in enumerate(open(S+'/parts/corpus2/files').read().split()):
        yield f, S+'/out-main/%03d'%idx[f], S+'/out-branch2/%03d'%j
def same(a,b):
    if not (os.path.exists(a+'.txt') and os.path.exists(b+'.txt')): return None
    for ext in ('.solid',):
        ea,eb=os.path.exists(a+ext),os.path.exists(b+ext)
        if ea!=eb or (ea and open(a+ext,'rb').read()!=open(b+ext,'rb').read()): return False
    la=open(a+'.txt').read().splitlines(); lb=open(b+'.txt').read().splitlines()
    if len(la)!=len(lb): return False
    for x,y in zip(la,lb):
        if x==y: continue
        px,py=x.split(),y.split()
        if len(px)!=len(py) or px[0] not in('P','R','V'): return False
        for u,v in zip(px,py):
            if u==v: continue
            try:
                if abs(float(u)-float(v))>1e-9: return False
            except ValueError: return False
    return True
res={}
for f,a,b in pairs():
    r=same(a,b)
    if r is None: continue
    res.setdefault(f,r) if r else res.__setitem__(f,False)
t=[f for f in res if f.startswith('t-')]; y=[f for f in res if f.startswith('y-')]; o=[f for f in res if f.startswith('o-')]
for name,group in (('reviewer 78',t),('my perturbed 21',y),('other notes parts',o)):
    print(name, 'compared', len(group), 'same', sum(res[f] for f in group))
for f in res:
    if not res[f]: print('DIFF',f)
