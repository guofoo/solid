import hand,os,csv,pathlib
D=pathlib.Path(os.environ['D'])
a=list(csv.DictReader(open(D/'base/class.tsv'),delimiter='\t'))+list(csv.DictReader(open(D/'base/below.tsv'),delimiter='\t'))
def vals():
 return [hand.hand(r['case'],r['round']=='true',float(r['s'])) for r in a]
orig=vals()
old=hand.quad
hand.quad=lambda f,a,b,n=128:old(f,a,b,4*n)
hand.hand.cache_clear()
alt=vals()
err=[[abs(x-y) for x,y in zip(p,q)]for p,q in zip(orig,alt)]
print(len(err),'rows, max difference',list(map(max,zip(*err))))
with open(D/'quadrature.tsv','w') as f:
 w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(['case','dV','dA','dX','dY','dZ'])
 for r,e in zip(a,err):w.writerow([r['key'],*e])
