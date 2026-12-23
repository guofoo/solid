import csv, sys, collections, re
def load(p):
    r=list(csv.reader(open(p),delimiter='\t'))[1:]; return {tuple(x[:7]):x for x in r}
def st(x):
    if x is None or len(x)<8: return "none"
    if x[7]=="refused": return "R" if x[23].startswith("The shell's inner corners") else "R:"+x[23][:60]
    v=(x[17],x[18]); return "OUT(%s/%s)"%(x[11],x[12]) if "OUT" in v else ("in" if "nohand" not in v else "built-nohand(%s/%s)"%(x[11],x[12]))
b=load("out/tk-out-.tsv"); t=load(sys.argv[1])
c=collections.Counter()
for k in b:
    s0=st(b[k]); s1=st(t.get(k))
    c[(s0,s1)]+=1
    if s0!=s1: print("  moved:", " ".join(k), s0, "->", s1)
print("  ", dict(c))
log=open(sys.argv[2]).read().splitlines()
for i,l in enumerate(log):
    if "panicked at" in l: print("  PANIC", l.split("panicked at ")[1], "|", log[i+1][:220])
