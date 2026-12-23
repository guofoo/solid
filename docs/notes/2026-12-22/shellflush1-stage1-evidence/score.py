from planes import *
from math import dist
from collections import Counter
def rows(filename):
 return {n:cols for line in (D/(filename+'.out')).read_text().splitlines() if line.startswith('ROW\t') for _,n,*cols in [line.split('\t')]}
def miss(w,h,step):
 if w=='na':return ''
 return round((float(w)-h)/float(step),6)
with (D/'summary.tsv').open('w') as summary,(D/'endpoints.tsv').open('w') as ep:
 S=csv.writer(summary,delimiter='\t',lineterminator='\n'); E=csv.writer(ep,delimiter='\t',lineterminator='\n')
 S.writerow('trial class case result Vsteps Asteps missing'.split())
 E.writerow('trial case route intended nearest distance'.split())
 for trial in ['base','K','F']:
  initial=rows(trial+'probe')|rows(trial+'small')
  if not (D/(trial+'endprobe.out')).exists(): continue
  final=rows(trial+'endprobe')
  if len(final)!=70:continue
  counter=Counter()
  with (D/(trial+'.tsv')).open('w') as out:
   writer=csv.writer(out,delimiter='\t',lineterminator='\n')
   writer.writerow('name route planeV planeA rawV rawA writtenV writtenA stepV stepA doubtV doubtA triangleV triangleA missVsteps missAsteps triangleMinusV triangleMinusA expectedEndpoints present absent nearest reason'.split())
   for i,(name,(v,a,seam)) in enumerate(cases.items()):
    kind,*rest=final[name]
    if final[name][:-1]!=initial[name][:-1]:print('changed',trial,name,final[name][:-1],initial[name][:-1])
    part=1 if i<49 or name=='minimum' else 2
    if kind=='refused':
     writer.writerow([name,kind,v,a]+['']*14+[seam,'','','',' '.join(rest)])
     tag=kind;dv=da=missing=''
    else:
     rv,ra,wv,wa,sv,sa,ev,ea,tv,ta,ends=rest
     dv,da=miss(wv,v,sv),miss(wa,a,sa)
     lost=[]
     assert len(seam.split())==len(ends.split())
     for target,near in zip(seam.split(),ends.split()):
      d=dist(list(map(float,target.split(','))),list(map(float,near.split(','))))
      if d>1e-6:lost.append(target)
      E.writerow([trial,name,kind,target,near,d])
     missing=len(lost)
     tag=kind+(' withheld' if '' in [dv,da] else ' within' if max(abs(dv),abs(da))<=1 else ' miss')
     if kind=='exact' and lost and (trial!='base' or tag=='exact within'):print('missing',trial,name,lost)
     writer.writerow([name,kind,v,a,*rest[:-1],dv,da,float(tv)-v,float(ta)-a,seam,len(seam.split())-len(lost),' '.join(lost),ends,''])
    counter[part,tag]+=1
    S.writerow([trial,part,name,tag,dv,da,missing])
  print(trial,counter)
