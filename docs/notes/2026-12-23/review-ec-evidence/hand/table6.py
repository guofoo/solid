import re,sys
hand={}
for line in open(sys.argv[1]):
    p=line.rstrip("\n").split("\t")
    if len(p)==8 and p[0]!="label": hand[p[0]]=dict(stock=float(p[1]),box=float(p[3]),handV=float(p[4]),ceil=float(p[5]),gV=float(p[6]),gmodel=float(p[7]))
def rows(path):
    d={}
    for line in open(path):
        if not line.startswith("ROW"): continue
        p=line.rstrip("\n").split("\t"); d[(p[1],p[2])]=p[3:]
    return d
m=rows(sys.argv[2]); t=rows(sys.argv[3])
def kv(f):
    return {a.split("=")[0]:a.split("=",1)[1] for a in f if "=" in a}
print("part\tmain route\tmain shown_V±err\thand_V (box-only)\tin doubt?\tmain raw removal\thand box-only removal\thand removal with gouge\tmain ceiling mm2 / hand gouge ceiling\ttrial (normal route)")
for lab,h in hand.items():
    me=m[(lab,"exact")]; ms=kv(m[(lab+"_stock","mesh_only")])
    if me[0]=="OK":
        k=kv(me); sv=float(k["shown_V"]); er=float(k["err"]); raw=float(k["raw_V"])
        route="triangles" if k["exact"]=="false" else "exact"
        stockraw=float(ms["raw_V"])
        ind = abs(sv-h["handV"])<=er
        mcol=f"{route}\t{sv:.3f}±{er:.3f}\t{h['handV']:.3f}\t{'yes' if ind else 'no'}\t{stockraw-raw:.3f}\t{h['box']:.3f}\t{h['box']+h['gV']:.3f}\t{float(k['down_y5ps']):.4f} / {h['ceil']:.4f}"
    else:
        mcol=f"refused: {me[1]}\t-\t{h['handV']:.3f}\t-\t-\t{h['box']:.3f}\t{h['box']+h['gV']:.3f}\t-"
    te=t[(lab,"exact")]
    if te[0]=="OK":
        k=kv(te); tcol=f"builds {('triangles' if k['exact']=='false' else 'exact')} raw_V={float(k['raw_V']):.3f} shown={float(k['shown_V']):.3f}±{float(k['err']):.3f} ceiling={float(k['down_y5ps']):.4f}"
    else: tcol="refused: "+te[1]
    print(f"{lab}\t{mcol}\t{tcol}")
