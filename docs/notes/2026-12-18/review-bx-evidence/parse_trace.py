import sys,re
cur=None; target=None; rows={}
for line in open(sys.argv[1],errors="replace"):
    m=re.match(r"\s*Running (\S+)",line)
    if m: target=m.group(1); cur=None
    m=re.match(r"---- (\S+) std(out|err) ----",line)
    if m: cur=(target,m.group(1))
    if re.match(r"(successes|failures):",line.strip()) : cur=None
    for m in re.finditer(r"\[solid-engine\] (exact|mesh) volume=\S+ triangles=\d+ time_ms=[\d.]+ process_cpu_ms=([\d.]+)",line):
        key=cur or (target,"?")
        r=rows.setdefault(key,[0,0,0.0,0.0])
        r[0]+=1
        v=float(m.group(2))
        if m.group(1)=="exact": r[1]+=1; r[3]=max(r[3],v)
        r[2]=max(r[2],v)
thr=float(sys.argv[2])
for (t,n),(b,e,mx,mxe) in sorted(rows.items(),key=lambda kv:-kv[1][2]):
    if mx>=thr: print(f"{mx/1000:.3f}\texact_max={mxe/1000:.3f}\tbuilds={b}\texact={e}\t{t}\t{n}")
print("tests with traced builds:",len(rows))
