import csv, sys, collections
r=list(csv.reader(open(sys.argv[1]),delimiter='\t'))[1:]
def st(x):
    if len(x)<8: return "nodoc"
    if x[7]=="refused": return "R" if x[23].startswith("The shell's inner corners") else "R:"+x[23][:40]
    v=(x[17],x[18])
    if "OUT" in v: return "OUT"
    if "withheld" in v: return "wh"
    if "nohand" in v: return "nohand"
    return "in"
ref={}
for x in r:
    if x[2]=="0" and x[3]=="0" and x[4]=="1" and x[5]=="0": ref[(x[0],x[1],x[6])]=st(x)
cnt=collections.Counter(); moved=[]; outs=[]
for x in r:
    s=st(x); u=ref.get((x[0],x[1],x[6]))
    cnt[s]+=1
    if s=="OUT" or s=="wh" or s=="nohand": outs.append(x)
    if u!=s: moved.append((x,u,s))
print(cnt)
print("outside:",len(outs))
for x in outs: print(" ".join(x[:7]), x[8], x[11], x[12], "st", x[13], x[14], "hand", x[15], x[16], x[17], x[18])
print("moved from unturned:",len(moved))
mc=collections.Counter((x[0],x[1],x[6],u,s) for x,u,s in moved)
for k,v in sorted(mc.items()): print(k, v)
if "-m" in sys.argv:
    for x,u,s in moved: print(" ".join(x[:7]), u, "->", s, x[23][:60] if len(x)>23 else "")
