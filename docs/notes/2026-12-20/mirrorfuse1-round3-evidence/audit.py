import csv,collections,math,os,ast
from pathlib import Path
D,S=map(lambda k:Path(os.environ[k]),['D','S'])
def read(p):
 out={}
 for l in open(p):
  if l.startswith(('BYTES','WRITE','MISS','PANIC')):raise ValueError(l)
  if not l.startswith('CELL\t'):continue
  a=l.rstrip('\n').split('\t');k=tuple(a[1:4]);assert k not in out;out[k]=a
 assert len(out)==34760
 return out
for tag in ['main','head']:
 prev=read(D/'r6'/(tag+'.log'))
 a=read(S/('head9-'+tag+'.log'))
 b=read(S/('after-'+tag+'.log')) if (S/('after-'+tag+'.log')).exists() else a
 counts=collections.Counter()
 def grade(x,r):
  if x[-1]:return 'true' if r['surviving_slot']=='false' else 'untrue'
  if r['surviving_slot']=='false':return 'wrong'
  vol,dv,p,exact=x[15].split('/')
  return 'right' if abs(float(dv)-float(r['hand_delta']))<1e-4 and math.dist(ast.literal_eval(p),ast.literal_eval(r['hand_xyz']))<.001 else 'wrong'
 with open(S/('states-'+tag+'.tsv'),'w') as f:
  w=csv.writer(f,delimiter='\t');w.writerow(['case','row','state','old','merge','after','same_body','same_sentence'])
  for r in csv.DictReader(open(D/'stage1_gone.tsv'),delimiter='\t'):
   if r['build']!=tag:continue
   k=tuple(r[s] for s in ('spec','row','state'))
   gs=[grade(z[k],r) for z in [prev,a,b]]
   for i,x in enumerate(gs):counts[i,x]+=1
   for i,v in enumerate([prev,a]):
    for j in [15,-1]:
     if v[k][j]!=b[k][j]:counts[i,'diff'+str(j)]+=1
   w.writerow([*k,*gs,a[k][15]==b[k][15],a[k][-1]==b[k][-1]])
 print(tag,counts)
