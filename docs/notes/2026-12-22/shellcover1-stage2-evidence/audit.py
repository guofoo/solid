from pathlib import Path
import csv,os,collections
os.chdir(Path(__file__).parent)
def read(f):
 return list(csv.DictReader(open(f+'.tsv'),delimiter='\t'))
def verify(a,b):
 key=lambda r:tuple(r[k] for k in 'stock pick t X Y'.split())
 r,s=read(a),read(b)
 assert [key(t) for t in r]==[key(t) for t in s]
 for t in s:
  if t['state']=='refused': assert t['words'].startswith(('A picked face is still covered.', 'This curved multi-opening shell needs'))
  else:assert t['insideA']==t['insideV']=='True' and t['check']=='clear'
 print(a,len(r),collections.Counter(t['check'] for t in r),'to',collections.Counter(t['check'] for t in s))
verify('original','repaired');verify('edges','fixedEdges')
for name,n,loss in [('new-shell_flat',21953,12),('new-shell_documents',7572,12),('newScan',109,0),('new-chamfer_runs',2199,0),('new-shell_walls',257,0)]:
 r=read(name);assert len(r)==n
 assert all('needhand' not in t['changes'] and 'gain' not in t['changes'] and 'route' not in t['changes'] for t in r)
 lost=[int(t['row'].split()[1]) for t in r if t['changes']=='lost']
 assert len(lost)==loss
 if lost:assert lost==[2176,2177,3525,*range(3533,3550,2)]
 assert all(t['handV'] and t['handA'] for t in r if any(k in t['changes'] for k in ['figure','coarser','lost']))
 steps=[t for t in r if 'step_walls' in t['key']]
 if steps: assert len(steps)==600 and not any(t['changes'] for t in steps)
 print(name,len(r),'coarser rows',sum('coarser' in t['changes'] for t in r),'changed',sum('figure' in t['changes'] for t in r),'both',sum('figure' in t['changes'] and 'coarser' in t['changes'] for t in r))
for f,n in [('other',10),('independent',12)]:
 r=list(csv.reader(open(f+'.log'),delimiter='\t'));assert len(r)==n
 assert all(t[-2]==t[-5]=='true' for t in r)
 print(f,len(r))
