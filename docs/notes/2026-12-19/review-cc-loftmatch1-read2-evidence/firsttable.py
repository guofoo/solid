import csv,math
def read(ver):
 return {r[1]:r for r in csv.reader(open(ver+'.log'),delimiter='\t') if r and r[0]=='ROW' and r[2]=='final'}
def integrate(path):
 # Divergence theorem in z. Projected signed area times mean z.
 vs=[]; terms=[]
 for line in open(path):
    k,*q=line.split()
    if k=='v':vs.append(tuple(map(float,q)))
    else:
        a,b,c=[vs[int(i)] for i in q]
        terms.append(((b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]))*(a[2]+b[2]+c[2])/6)
 return abs(math.fsum(terms))
tags=[stem+'-chamfer' for stem in ['broken','slope','tilt']]+['A-'+stem+'-'+mode for stem in ['broken','slope','tilt'] for mode in ['bare','cut']]+['A-control']
out=csv.writer(open('chamfer_end.tsv','w'),delimiter='\t')
out.writerow('part build route mesh value doubt written step base_integral finished_integral hand holds'.split())
for ver in ['main','head']:
 rows=read(ver)
 for n in tags:
    r=rows[n];assert r[3]=='false'
    base=integrate(ver+'-'+n+'-base.tri')
    finished=integrate(ver+'-'+n+'.tri')
    hand=finished if ver=='main' and n!='A-control' else (10000 if n=='A-control' else 15000)-(100 if n.endswith('cut') else 0)-math.sqrt(725)/8
    w=round(float(r[7]),3)
    out.writerow([n,ver,'triangles',*r[4:7],w,r[8],round(base,7),round(finished,7),round(hand,7),abs(w-hand)<=float(r[8])])
