from read import *
ids={}
i=0
for l in [*open('dumpC.log'),*open('remaining.log')]:
 if l.startswith('CASE'):xyz=tuple(l.split()[3:6])
 if l.startswith('DUMP'):
  ids.setdefault((xyz,l.split()[1]),i)
  i+=1
which={}
cases=load('mainCyl')
for r in cases:
 a=r['key'].split()
 xyz=tuple(x.lstrip('-') for x in a[2:5])
 r['ids']=[which.setdefault((ids[xyz,n],a[-1]),len(which)) for n in r['stockN'].split(',')]
with open('unique','w') as f:
 for k,t in which:print(k,t,file=f)
if Path('allCuts.log').exists():
 logs=[l.split() for l in open('allCuts.log') if l.startswith('C') and not l.startswith('CONTACT')]
 assert len(logs)==2*len(which)
 for r in cases:
  for k,ix,j in [('field',0,1),('prism',0,2),('fieldClosed',0,4),('prismClosed',0,5),('union',0,3),('unionClosed',0,6),('nativeOut',1,3),('nativeClosed',1,6)]:
   r[k]=','.join(logs[2*n+ix][j] for n in r['ids'])
  if r['nativeOut']!=r['outN'] or r['nativeClosed']!=r['outClosed']: print('MISMATCH',r['key'],r['outN'],r['nativeOut'])
 write('mainCyl',cases)
 print(len(which),len(logs),len(cases),collections.Counter((r['key'].split()[-1],r['unionClosed'],r['nativeClosed']) for r in cases))
