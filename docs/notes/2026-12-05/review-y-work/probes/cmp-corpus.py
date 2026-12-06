import sys,os,re
S=sys.argv[1]
files=open(S+'/parts/corpus/files').read().split()
same=diff=0; out=[]
for i,f in enumerate(files):
    a=S+'/out-main/%03d.txt'%i; b=S+'/out-branch/%03d.txt'%i
    if not (os.path.exists(a) and os.path.exists(b)): continue
    ta=open(a).read(); tb=open(b).read()
    sa=S+'/out-main/%03d.solid'%i; sb=S+'/out-branch/%03d.solid'%i
    bytes_same = (os.path.exists(sa)==os.path.exists(sb)) and (not os.path.exists(sa) or open(sa,'rb').read()==open(sb,'rb').read())
    def nums(t):
        res=[]
        for l in t.splitlines():
            parts=l.split()
            res.append([p for p in parts])
        return res
    ok = bytes_same
    la=ta.splitlines(); lb=tb.splitlines()
    if len(la)!=len(lb): ok=False
    else:
        for x,y in zip(la,lb):
            if x==y: continue
            px=x.split(); py=y.split()
            if len(px)!=len(py) or px[0] not in ('P','R','V'): ok=False; break
            for u,v in zip(px,py):
                if u==v: continue
                try:
                    if abs(float(u)-float(v))>1e-9: ok=False
                except ValueError: ok=False
    if ok: same+=1
    else: diff+=1; out.append(f)
print('compared',same+diff,'same',same,'differ',diff)
for f in out: print('DIFF',f)
