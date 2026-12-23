from analyze import read,write
from pathlib import Path
import csv
p=Path(__file__).parent
def rows(name):
 return list(csv.DictReader(open(p/(name+'.tsv')),delimiter='\t'))
orig=rows('main')
head=rows('last')
assert len(orig)==len(head)==len({r['id'] for r in head})==630
ad={r['id']:r for r in rows('bounds')}
routes={r['id']:r for r in rows('routes')}
assert len(routes)==47
tests=[]
for old,new in zip(orig,head):
 key=new['id']
 assert key==old['id']
 assert (old['route']!=new['route'])==(key in routes)
 assert (old['route']!='exact' and new['route']=='exact')==(key in ad)
 assert not (old['route']!='refused' and new['route']=='refused')
 if key in ad:assert new['insideV']==new['insideA']=='True'
 tests.append({'id':key,'band':new['band'],'from':old['route'],'to':new['route'],'E_admits':key in ad,'why':routes.get(key,{}).get('why','same route'),**{q:ad.get(key,{}).get(q,'') for q in ['oldLimit','handRemoval','stockMinusBuilt','handSpan','sectionTimesSpan','notes']}})
write('decisions',tests)
print('Width',sum(t['band']=='width' for t in tests),'changed routes',sum(t['band']=='width' and t['from']!=t['to'] for t in tests))
for op in ['C','F']:
 print(op,[(r['id'],r['v'],r['dv'],r['V']) for r in head if r['op']==op and r['route']=='exact' and r['classV']=='exactInside'])
def bad(t):return set(r['id'] for r in t if r['insideV']=='False' or r['insideA']=='False')
assert bad(rows('last'))==bad(rows('outside'))|bad(rows('exact_misses'))
assert sum(1 for row in head if row['pre']=='cylinder' and row['op']=='C')==12
for row in head:
 if row['pre']=='cylinder' and row['op']=='C':
  same=next(r for r in orig if r['id']==row['id'])
  assert same==row
print('All 12 cylinder Chamfers same figures and words.')
print('Exact miss count',len(bad(rows('exact_misses'))))
print('Head versus first tracked rows',sum(r!=s for r,s in zip(rows('head'),head)))
print('Stress mismatches',sum(float(r['removal'])<=40*float(r['size'])**2 for r in rows('outside')))
