import csv, sys, collections
def load(p):
    r=list(csv.reader(open(p),delimiter='\t'))
    return [x for x in r[1:]], {tuple(x[:7]):x for x in r[1:]}
tl, t = load(sys.argv[1]); bl, b = load(sys.argv[2])
def st(x):
    if len(x)<8: return "nodoc"
    if x[7]=="refused": return "refused"
    if x[7]!="built": return x[7]
    v=(x[17],x[18])
    if "OUT" in v: return "OUT"
    if "withheld" in v: return "withheld"
    if "nohand" in v: return "built-nohand"
    return "in"
cnt=collections.Counter()
for x in tl:
    k=tuple(x[:7]); y=b.get(k)
    a=st(x); c=st(y) if y else "missing"
    cnt[(c,a)]+=1
    bit = y is not None and len(y)>21 and len(x)>21 and x[8:22]==y[8:22] and x[23:]==y[23:]
    flag=""
    if a in("OUT","built-nohand","withheld") or (c in("in",) and a!="in") or (a=="refused" and c!="refused") or (c==a=="in" and not bit and "-v" in sys.argv):
        flag="**"
    if flag or "-a" in sys.argv:
        def show(z):
            if z is None or len(z)<8: return "-"
            if z[7]=="refused": return "refused:"+z[23][:20]
            return f"{z[8]} {z[11]}/{z[12]} st {z[13]}/{z[14]} {z[17]}{z[18]} raw {float(z[9]):.6f}/{float(z[10]):.6f}"
        print(flag," ".join(k), "| base", c, show(y), "| trial", a, show(x), "| hand %s %s"%(x[15],x[16]), "bit" if bit else "")
for k,v in sorted(cnt.items()): print("base",k[0],"-> trial",k[1],":",v)
