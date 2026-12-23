from analyze import read,write
from pathlib import Path
import csv,resource
resource.setrlimit(resource.RLIMIT_CPU,(20,20))
p=Path(__file__).parent
no=read('noCharge')
after=read('merged')
old={r['id']:r for r in csv.DictReader(open(p.parent/'s2'/'last.tsv'),delimiter='\t')}
rows=[]
for k,r in no.items():
 assert all(old[k][f]==x for f,x in r.items())
 diff=[f for f in r if r[f]!=after[k][f]]
 assert diff in [[],['dv','da']]
 amount=lambda f:float(after[k][f])-float(r[f]) if diff else 0
 rows.append(dict(id=k,change=','.join(diff),deltaVdoubt=amount('dv'),deltaAdoubt=amount('da')))
write('charges',rows)
print(len(rows),'match previous head without W,',sum(bool(r['change']) for r in rows),'change with W')
