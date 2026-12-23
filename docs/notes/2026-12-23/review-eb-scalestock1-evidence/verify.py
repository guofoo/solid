from check import *
from collections import Counter
def count(a,b):
 stats=Counter()
 for key,bb in b.items():
  aa=a[key]
  if aa[1] == bb[1]:stats['same']+=1
  if aa[0]==aa[1]:stats['base']+=1
  if bb[0]==bb[1]:stats['trial']+=1
  if aa[1].split('/')[-1]!=bb[1].split('/')[-1] and bb[1]!=bb[0]:stats['edgeChangesStillWrong']+=1
 return stats
for name in ['scan','slivers','repro']:
 a,b=[data(i+'-'+name)for i in ['base','trial']]
 print(name,count(a,b))
 with open(name+'.tsv','w') as file:
  print('case','hand','base','trial','baseWrittenV','trialWrittenV','baseWrittenA','trialWrittenA',sep='\t',file=file)
  for k,x in a.items():
   y=b[k]
   print(k,x[0],x[1],y[1],x[3],y[3],x[5],y[5],sep='\t',file=file)
   if name=='scan':
    scale=float(k.split('-')[0])
    for j,dim in [(3,188000*scale**3),(5,28800*scale**2)]:
     def bad(v):return v[j]!='NA' and abs(float(v[j])-dim)>1.000001*float(v[j+1])
     if not bad(x) and bad(y):print('new bad digit',k,x[j:j+2],y[j:j+2],dim)
for name in ['base','trial']:
 a=data(name+'-saved-save1')
 b=data(('trial' if name=='base' else 'base')+'-saved-open1')
 for k,x in a.items():
  y=b[k]
  assert x[6]==y[6] and x[17:19]==y[17:19] and x[4:6]==y[4:6]==['true','1']
  assert all(abs(float(t[9])-float(t[0]))<=float(t[10]) for t in [x,y])
 print(name,len(a))
a,b=[data(i+'-side')for i in ['base','trial']]
for k,x in a.items():
 y=b[k];assert x[12:14]==y[12:14] and all(abs(float(t[4])-float(t[1]))<=float(t[5]) for t in [x,y])
print('side',len(a))
