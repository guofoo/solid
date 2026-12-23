from pathlib import Path
from collections import Counter
import math,sys,os,csv
os.chdir(Path(__file__).parent)
def rows(f):return list(csv.DictReader(open(f+'.tsv'),delimiter='\t'))
def step(e):
 return max(.001,10.**math.ceil(math.log10(2*e))) if e>0 else .001
def boxes(name):
 d={}
 for l in open(name+'.log'):
  if '[BOX]\t' in l:
   *key,r,h,m,M=l.strip().split('[BOX]\t')[-1].split('\t')
   d['\t'.join(key)]=tuple(map(float,[r,h,m,M]))
 return d
def pairs(a,b):return [float(a),float(b)]
changes=open('steps.tsv','w')
print('set key row before after area reach lowerError upperError oldError newError handV value'.replace(' ','\t'),file=changes)
def compare(name,k,label,exact,v,a,old,new,hand,meta,count):
 before,after=map(step,(old,new))
 if before==after:return
 assert exact
 reach,h,low,high=meta[k]
 add=4*sys.float_info.epsilon*reach*a
 lo,hi=max(0,old+add-1e-14*high),old+add-1e-14*low
 if step(lo)!=step(hi) or step(lo)!=after: count['ambiguous']+=1
 if not lo-1e-10*max(new,.001)<=new<=hi+1e-10*max(new,.001):count['outside']+=1
 count['coarser' if after>before else 'finer']+=1
 print(name,k.replace('\t',','),label,before,after,a,reach,lo,hi,old,new,hand,v,sep='\t',file=changes)
def grid(name,prev):
 meta=boxes('grid');r=rows(name);s=rows('../s2/'+prev)
 assert len(r)==len(s)
 c=Counter()
 for x,y in zip(s,r):
  key=lambda z:'\t'.join(z[k] for k in 'stock pick t X Y'.split())
  assert key(x)==key(y)
  c[x['state']]+=1
  for k in ['state','rawV','rawA','V','A','dA','words','blocked']:
   if x[k]!=y[k]:c[k]+=1
  if y['state']=='refused':continue
  assert y['insideV']==y['insideA']=='True' and y['check']=='clear'
  compare(name,key(y),'',y['state']=='exact',y['V'],float(y['A']),float(x['dV']),float(y['dV']),y['handV'],meta,c)
 print(name,len(r),c)
for name,prev in [('gridMain','repaired'),('gridEdges','fixedEdges')]:grid(name,prev)
for f,n in [('other',10),('independent',12)]:
 r=list(csv.reader(open(f+'.log'),delimiter='\t'));assert len(r)==n and all(t[-2]==t[-5]=='true' for t in r)
 print(f,n,'identical',open(f+'.log').read()==open('../s2/'+f+'.log').read())
for a,b in [('fees','fees'),('loftprobe','loftC')]:
 x=open(a+'.log').readlines();y=open('../s2/'+b+'.log').readlines()
 print(a,len(x),'identical',x==y)
if 'grid' in sys.argv:sys.exit(0)
for name,n in [('shell_flat',21953),('shell_documents',7572),('scan',109),('chamfer_runs',2199),('shell_walls',257)]:
 r=rows(name);c=Counter()
 meta=boxes(name)
 for t in r:
  if t['oldExact']=='ERR' or t['newExact']=='ERR':c['refusal']+=1;continue
  c['built']+=1
  for k in ('old','new'):
   for a in ('V','A'):
    assert step(float(t[k+'Error'+a]))==float(t[k+'Step'+a])
  compare(name,t['key'],t['row'],t['newExact']=='true',t['newV'],float(t['newA']),float(t['oldErrorV']),float(t['newErrorV']),t['handV'],meta,c)
 print(name,len(r),n,c);assert len(r)==n
changes.close()
r=[l.rstrip().split('\t')[1:] for l in open('shell_flat.log') if l.startswith('EXACT\t')]
with open('landing.tsv','w') as out:
 print('case handV reach area move offset priorError error oldStep newStep'.replace(' ','\t'),file=out)
 for t in r:
  if t[-2]!=t[-1]:print(*t,sep='\t',file=out)
print('landing',len(r),Counter((t[-2],t[-1]) for t in r if t[-2]!=t[-1]))
print('steps',Counter((t['before'],t['after']) for t in rows('steps')))
