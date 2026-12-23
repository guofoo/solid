import os,csv
from pathlib import Path
D=Path(os.environ['D'])
with (D/'cases.tsv').open('w') as f:
 def row(name,k=.25,t=.05,g=0,w=20,l=8,h=12,kind='single'):
  print(name,kind,k,t,g,w,l,h,file=f,sep='\t')
 for kind,k in [('loft',.2),('wedge',.25),('single',.25)]:
  for t in (.05,3.95):row(kind+str(t),k,t,kind=kind)
 for label in ['step','half','strip','bare','none','top','both']:row(label,kind=label)
 for g in [.001,.01,.1,1]:
  row('in'+str(g),g=g)
  row('out'+str(g),g=-g)
 for k in [0,.01,.05,.1,.2,.5,.75,1]:row('slope'+str(k),k=k)
 for t in [.01,.1,.5,1,2,3,3.99,3.999]:row('wall'+str(t),t=t)
 for w in [.5,2,8,40]:row('length'+str(w),w=w)
 for l in [.5,2,20,100]:row('width'+str(l),l=l)
 for h in [.1,1,4,30]:row('height'+str(h),h=h)
 for kind in ['rib','pocket','draft','draftcut','two','chamfer','cylinder','mirrorX','mirrorY','reverse']:
  for t in [.05,1]: row(kind+str(t),k=1 if kind=='chamfer' else .25,t=t,kind=kind)
 row('minimum',kind='minimum')
