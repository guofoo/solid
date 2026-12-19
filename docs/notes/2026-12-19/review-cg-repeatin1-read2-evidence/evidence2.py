from judge2 import *
for phase in ['pause','sweep','measured2','seedhole']:
 a,b=[cells('probe-'+rev+'-'+phase+'.txt') for rev in ('bad73086','8ad485e5')]
 assert a.keys()==b.keys()
 with open('review2-'+phase+'.tsv','w') as f:
  w=csv.writer(f,delimiter='\t');w.writerow(['scenario','hand','main built','main volume','main place','main section','main reason','trial built','trial volume','trial place','trial section','trial reason'])
  for k in a:
   w.writerow([k,a[k][3],*a[k][:3],*a[k][4:],*b[k][:3],*b[k][4:]])
 print(phase,len(a),len(b),sum(v[0] for v in a.values()),sum(v[0] for v in b.values()),max(abs(v[1]-v[3]) for v in b.values() if v[0]))
 compare(a,b)
 if phase=='pause':
  print(collections.Counter((k.split('/')[2],k.split('/')[3]) for k in a if a[k][0] and not b[k][0]))
 if phase=='sweep':print([(k.split('/')[-1],v[1]) for k,v in b.items() if k.startswith('pure/false')])
 if phase=='measured2':
  print(collections.Counter((k.split('/')[0],k.split('/')[2]) for k in b if k.endswith('/start')))
  print('same caps',*[a==b for a,b in zip(*[[t for t in Path('probe-'+r+'-measured2.txt').read_text().splitlines() if t.startswith('CAP')] for r in ['bad73086','8ad485e5']])])
