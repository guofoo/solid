import csv, sys, collections
def load(p):
    r=list(csv.reader(open(p),delimiter='\t')); return r[1:]
def st(x):
    if len(x)<8: return "nodoc"
    if x[7]=="refused": return "R" if x[23].startswith("The shell's inner corners") else "R:"+x[23][:50]
    v=(x[17],x[18])
    if "OUT" in v: return "OUT"
    if "withheld" in v: return "wh"
    if "nohand" in v: return "built(nohand %s/%s)"%(x[11],x[12])
    return "in"
t=load(sys.argv[1]); b={tuple(x[:7]):x for x in load(sys.argv[2])}
g=collections.OrderedDict()
for x in t:
    k=tuple(x[:6]); y=b.get(tuple(x[:7]))
    g.setdefault(k,[]).append((x[6], st(y) if y else "-", st(x)))
for k,v in g.items():
    s=set((a,c) for _,a,c in v)
    print(" ".join(k), " ; ".join("%s:%s>%s"%(e,a,c) for e,a,c in v) if len(s)>1 else "all3: base %s -> trial %s"%list(s)[0])
