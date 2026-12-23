from compare import *
rows=lambda p:list(csv.DictReader(open(p+'.tsv'),delimiter='\t'))
for p in ('R','F'):
 g=rows(p+'-recovered')
 print('REC',p,len(g),Counter(r['writtenV'] for r in g) if p=='F' else 'Loft')
 for k in 'VAxyz':
  def diff(r):return abs(float(r[k])-float(r['hand'+k]))
  print(k,max(diff(r) for r in g),max(diff(r)/float(r['d'+(k if k in 'VA' else 'c')]) for r in g))
 print('cost centre',sum(float(r['cpu']) for r in g),sum(float(r['wasCPU']) for r in g))
covered=rows('../s4/pairs')
for p in ('main','R','F'):
 t=load(p+'Covered')
 assert len(t)==251
 for r in t:
  key=r['key']
  if key.startswith('grid '):
   a,k,o,w,x,y=key.split();key=f'grid {k} {o} wall {w} at ({x},{y})'
  matches=[v for v in covered if v['row']==key]
  assert len(matches)==1,key
  matches[0][p]=r['words']
 for r in load(('main' if p=='R' else p)+'Cyl'):
  if r['key'] in ['cyl N 1000000 1000000 1000000 2','cyl N -1000000 1000000 -1000000 2']:
   flag='diagNPN' if '-' in r['key'] else 'diagPPP'
   for e in covered:
    if flag in e['row']:e[p]=r['state']+' '+r['words']
 print(p,len(covered),sum(e[p].startswith("A picked") for e in covered))
write('coverage',covered)
for p in ['RLoft','RExtra','FCyl','FExtra']:
 a={r['key']:r for r in load('main'+p[1:])}
 b=load(p)
 print(p,Counter((a[r['key']]['state'],r['state'],r.get('route')) for r in b))
 if p=='FCyl':
  print('all 110 cpu',sum(a[r['key']]['cpu'] for r in b),sum(r['cpu'] for r in b))
  print('exact changes',Counter(k for r in b if r['state']=='exact' for k in ['rawV','V','A','dV','dA','dc','words'] if r[k]!=a[r['key']][k]))
t=load('mainExtra')
write('sweep-misses',[dict(r,miss=abs(r['V']-r['handV'])-r['dV']) for r in t if r['key'].startswith('sweep') and r.get('outside')])
for r in t:
 if r['key'].endswith('20 18') or r['key']=='draft M 3.0':
  for k in list(r):
   if k.startswith('hand') or k in ['outside','wrongStep']:del r[k]
  r['reason']='rim closes at t=3' if r['key'].startswith('draft') else 'perimeter match, no frustum hand'
write('mainExtra',t)
for mode in ['M','N']:
 for w in ['1','2','3']:
  rs=[r for r in rows('mainCyl') if r['key'].startswith('cyl '+mode) and r['key'].endswith(' '+w)]
  print(mode,w,Counter(r['state'] for r in rs))
print('history',Counter((r['state'],r['check']) for file in ['gridMain','gridEdges'] for r in rows('../s3/'+file)))
