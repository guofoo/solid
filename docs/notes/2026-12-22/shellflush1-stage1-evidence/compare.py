from planes import *
from collections import Counter
from math import dist
def read(prefix,start):
 return [line.split('\t')[1:] for line in (D/(prefix+'.out')).read_text().splitlines() if line.startswith(start+'\t')]
results={}
for trial in ('base','K','F'):
 path=D/(trial+'probe.out')
 if not path.exists():continue
 data={name:rest for name,*rest in read(trial+'probe','ROW')}
 if (D/(trial+'small.out')).exists():
  data.update({name:rest for name,*rest in read(trial+'small','ROW')})
 count=Counter()
 with (D/(trial+'.tsv')).open('w') as out:
  writer=csv.writer(out,delimiter='\t',lineterminator='\n')
  writer.writerow('name route planeV planeA rawV rawA writtenV writtenA stepV stepA doubtV doubtA triangleV triangleA missVsteps missAsteps triangleMinusV triangleMinusA expectedEndpoints present absent meshNearSeam reason'.split())
  for i,(name,(v,a,seam)) in enumerate(cases.items()):
   if name not in data:continue
   kind,*rest=data[name]
   if kind in ['exact','tri']:
    rv,ra,wv,wa,sv,sa,ev,ea,tv,ta,ends=rest
    def miss(w,m,s):
     return round((float(w)-m)/float(s),6) if w!='na' else float('inf')
    dv,da=miss(wv,v,sv),miss(wa,a,sa)
    actual=[list(map(float,p.split(','))) for p in ends.split()]
    lost=[p for p in seam.split() if not any(dist(list(map(float,p.split(','))),q)<1e-6 for q in actual)]
    tag=kind+(' good' if max(abs(dv),abs(da))<=1 else ' miss')
    writer.writerow([name,kind,v,a,*rest[:-1],dv,da,float(tv)-v,float(ta)-a,seam,len(seam.split())-len(lost),' '.join(lost),ends,''])
    if tag=='exact miss' or (lost and kind=='exact'):print(name,tag,dv,da,len(lost))
    results[trial,name]=[tag,rv,ra,dv,da,len(lost),float(tv)-v,float(ta)-a]
   else:
    tag=kind
    writer.writerow([name,kind,v,a]+['']*14+[seam,'','','',' '.join(rest)])
    results[trial,name]=[kind]
   count[i<49 or name=="minimum",tag]+=1
 print(trial,len(data),count)
 if (D/(trial+'track.out')).exists():
  tracked=read(trial+'track','TRACK')
  print(trial,len(tracked),Counter((r[2],r[3]) for r in tracked))
  if trial=='base':before=tracked
  elif 'before' in globals():print('changed',sum(x!=y for x,y in zip(tracked,before)))
  with (D/(trial+'-tracked.tsv')).open('w') as f:
   w=csv.writer(f,delimiter='\t',lineterminator='\n')
   w.writerow('path id meshOnly exact rawV rawA_or_error'.split());w.writerows(tracked)
