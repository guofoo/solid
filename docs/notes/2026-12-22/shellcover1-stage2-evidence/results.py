from pathlib import Path
import os,csv,collections
p=Path(__file__).parent
def load(f):
 return {tuple(r[k] for k in ('stock','pick','t','X','Y')):r for r in csv.DictReader(open(p/(f+'.tsv')),delimiter='\t')}
a,b=load('../base'),load('../local')
assert a.keys()==b.keys()
def group(k):
 if a[k]['check']=='clear':return 'clear'
 if b[k]['check']=='clear':return 'far' if a[k]['check']=='shut' else 'recovered'
 return 'covered' if a[k]['check']=='shut' else 'refused'
with open(p/'far','w') as f:
 for k in a:
  if group(k) in ('far','recovered'):print(*k,sep='\t',file=f)
print(collections.Counter(map(group,a)))
if not (p/'repaired.tsv').is_file():quit()
r=load('repaired')
for source in ('original','repaired'):
 c=load(source);assert a.keys()==c.keys()
 print(source,collections.Counter((group(k),v['check'],v['insideV'],v['insideA']) for k,v in c.items()))
for k,v in r.items():
 if (group(k) in ('clear','far','recovered') and (v['check']!='clear' or v['insideV']!='True' or v['insideA']!='True')) or v['check']=='shut': print(k,v['state'],v['words'][:65])
