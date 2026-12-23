from pathlib import Path
import csv,sys,collections
from analyze import read,write
p=Path(__file__).parent
def table(n):return list(csv.DictReader(open(p/(n+'.tsv')),delimiter='\t'))
old=table('main');new=table('head')
assert len(old)==len(new)==630
summary=[];changed=[];admitted=[];misses=[];decline=[];classes=[];exact=[]
for name,g in [('grid',slice(522)),('stress',slice(522,None)),('total',slice(None))]:
 for label,t in [('main',old),('head',new)]:
  a=t[g]
  for q in ['V','A']:
   b=old[g]
   for op in ['all','C','F','natural']:
    z=[(r,s) for r,s in zip(a,b) if op=='all' or op==r['op'] or op=='natural' and r['mode']!='mesh']
    if not z:continue
    m=[x for x,y in z]
    ct=collections.Counter(r['class'+q] for r in m)
    summary.append(dict(block=name,build=label,op=op,figure=q,rows=len(m),exact=sum(r['route']=='exact' for r in m),
    triRight=ct['triRight'],triInside=ct['triInside'],triOutside=ct['triOutside'],refused=ct['refused'],
    newlyRight=sum(x['class'+q].endswith('Right') and not y['class'+q].endswith('Right') for x,y in z),
    lostRight=sum(y['class'+q].endswith('Right') and not x['class'+q].endswith('Right') for x,y in z),half=sum(r['half'+q]=='False' for r in m),full=sum(r['full'+q]=='False' for r in m),unreadable=sum(r['written'+q]=='-' and r['route']!='refused' for r in m),exactOutside=sum(r['route']=='exact' and r['inside'+q]=='False' for r in m)))
for i,(x,r,comp) in enumerate(zip(old,new,table('pairs'))):
 assert x['id']==r['id']==comp['id']
 if r['route']!=x['route']:
  why='E: finite plane strips admit the exact cut' if r['route']=='exact' else 'T: extended cut now passes on exact stock' if r['route']=='L2' else 'check route'
  changed.append(dict(**comp,why=why))
  if r['route']=='exact':admitted.append(changed[-1])
  if r['route']=='refused':decline.append(changed[-1])
 if r['insideV']=='False' or r['insideA']=='False':
  if r['route']=='exact':exact.append(dict(**r,why='Existing exact integration discrepancy, unchanged'))
  else:
   assert r['pre']=='cylinder' and r['op']=='F'
   misses.append(dict(**r,why='Square caps reached. A tangent-plane Fillet section misses the circular wall. The old composite guard rejects the analytic section.'))
 if i<522 and r['pre'] in ['hole','cut','bevel','round','mirror','pattern','keep','shell','draft','support','arcHole','cylinder','mini','miniHole','after','none'] and ((r['pre']=='cylinder' and r['size']=='4') or (r['pre'].startswith('mini') and r['size']=='2') or (r['length']=='2' and r['alpha'] in ['45','0'] and r['beta']=='45' and r['height']=='12' and r['size']=='4')):
  classes.append(r)
for title,rows in [('summary',summary),('routes',changed),('admitted',admitted),('outside',misses),('exact_misses',exact),('classes',classes),('new_refusals',decline),('refusals',[r for r in new if r['route']=='refused'])]:
 write(title,rows)
 print(title,len(rows))
if not decline:(p/'new_refusals.tsv').write_text('id\tmainV\tmainA\tV\tA\tsentence\n')
print(collections.Counter((x['fromroute'],x['toroute']) for x in changed))
