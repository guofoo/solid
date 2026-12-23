import resource
resource.setrlimit(resource.RLIMIT_CPU,(60,60))
from analyze import write,read,analyze
from pathlib import Path
import csv,collections,sys
p=Path(__file__).parent
def table(f):return list(csv.DictReader(f.open(),delimiter='\t'))
if sys.argv[1]=='roots':
 a,b=map(read,['baseline','mergedRoots'])
 assert len(a)==329 and a.keys()==b.keys()
 rows=[]
 for i in sorted(a):
  cols=[k for k in a[i] if a[i][k]!=b[i][k]]
  rows.append(dict(id=i,changed=','.join(cols),**{rev+'_'+k:v for rev,r in [('base',a[i]),('merged',b[i])] for k,v in r.items() if k!='id'}))
 write('roots',rows)
 print('root',len(rows),collections.Counter(r['merged_route'] for r in rows),collections.Counter(r['changed'] for r in rows))
else:
 old=table(p.parent/'s2'/'last.tsv')
 new=list(analyze('merged').values())
 assert len(old)==len(new)==630
 rows=[]
 for a,b in zip(old,new):
  assert a['id']==b['id']
  keys=[k for k in a if a[k]!=str(b[k])]
  rows.append(dict(id=b['id'],changed=','.join(keys),band=b['band'],**{rev+'_'+k:r[k] for rev,r in [('prior',a),('merged',b)] for k in 'route v dv writtenV stepV a da writtenA stepA rawV rawA sentence insideV insideA'.split()}))
 write('delta',rows)
 write('width',[r for r in rows if r['band']=='width'])
 print('changed',collections.Counter(r['changed'] for r in rows))
 print('width',sum(r['band']=='width' for r in rows))
 summary=[]
 for label,subset in [('grid',new[:522]),('stress',new[522:])]:
  for q in ['V','A']:
   c=collections.Counter(r['class'+q] for r in subset)
   summary.append(dict(block=label,measure=q,exact=sum(r['route']=='exact' for r in subset),triRight=c['triRight'],triInside=c['triInside'],triOutside=c['triOutside'],refused=c['refused'],exactOutside=sum(r['route']=='exact' and r['inside'+q]==False for r in subset)))
 print(summary)
 write('summary',summary)
