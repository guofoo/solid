from analyze import read,write
from pathlib import Path
import csv,math,collections
p=Path(__file__).parent
def tsv(name):return list(csv.DictReader(open(p/(name+'.tsv')),delimiter='\t'))
def bounds():
 old=tsv('main')
 new=tsv('last')
 alone=tsv('firstT')
 rows=[]
 for i,(x,y,z) in enumerate(zip(old,new,alone)):
  assert x['id']==y['id']==z['id']
  admitted=y['route']=='exact' and x['route']!='exact'
  if not admitted:continue
  assert z['route']!='exact' and y['op']=='C'
  l=float(y['length']);s=float(y['size']);s2=s*s
  if y['pre']=='arcHole':
   width=l+s+math.sqrt(100-(8-s)**2)-6
   note='Arc span at the hand section. Engine adds the sampled chord sagitta in both coordinates.'
  else:
   width=l+s*(float(y['rightSlope'])+float(y['leftSlope']))
   note='Linear trims'
  rows.append(dict(id=y['id'],original=x['route'],now=y['route'],oldLimit=l*s2,handRemoval=y['removal'],stockMinusBuilt=float(y['stock'])-float(y['v']),handSpan=width,sectionTimesSpan=width*s2/2,notes=note,V=y['V'],builtV=y['v'],dV=y['dv'],A=y['A'],builtA=y['a'],dA=y['da']))
 write('bounds',rows)
 assert len(rows)==19
 print('E',len(rows))
 for name,old,new in [('measurements',old,new)]:
  print(name,'all changed except truth',sum(a!=b for a,b in zip(old,new)))
  for q in ('V','A'):
   same=[(a,b) for a,b in zip(old,new) if 'refused' not in [a['route'],b['route']]]
   print(q, 'coarsened',sum(float(a['step'+q])<float(b['step'+q]) for a,b in same),'finer',sum(float(a['step'+q])>float(b['step'+q]) for a,b in same))
  print('stress diff',sum(a!=b for a,b in zip(old[522:],new[522:])))
def tracked():
 a,b=read('baseTracked'),read('lastTracked')
 assert set(a)==set(b) and len(a)==329
 rows=[]
 for id in a:
  x,y=a[id],b[id]
  diffs=[k for k in x if x[k]!=y[k]]
  rows.append({'id':id,'changed':','.join(diffs),**{'main_'+k:v for k,v in x.items() if k!='id'},**{'head_'+k:v for k,v in y.items() if k!='id'}})
 write('roots',rows)
 print('root counts',len(a),collections.Counter(r['head_route'] for r in rows),collections.Counter(r['changed'] for r in rows))
 for r in rows:
  if r['changed']:print(r['id'],r['changed'])
if __name__=='__main__':
 bounds()
 if 'test result: ok.' in (p/'lastTracked.out').read_text():tracked()
