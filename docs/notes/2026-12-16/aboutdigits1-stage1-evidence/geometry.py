from walls import *
def ts(f):
 return [json.loads(l.split(' ',1)[1]) for l in open(p/f)]
def truth(name):
 U=ts(name);pts=set(tuple(v) for t in U for v in t)
 if 'side' in name:
  # intersect triangles with midplane y=20 to locate bevel limits
  cuts=[]
  for t in U:
   for a,b in zip(t,t[1:]+t[:1]):
    if min(a[1],b[1])<=20<=max(a[1],b[1]) and abs(a[1]-b[1])>1e-12:
     q=[x+(y-x)*(20-a[1])/(b[1]-a[1]) for x,y in zip(a,b)]
     if q[0]>9.5 and q[2]>3.75:cuts.append(q)
  if cuts:print(name,'midslice limits',min(cuts,key=lambda v:abs(v[0]-10.5)),min(cuts,key=lambda v:abs(v[2]-4.76)))
  print(name,'low end',sorted({tuple(round(x,6) for x in v) for v in pts if v[1]<1e-5 and v[0]>6 and v[2]>2})[:4])
 else:
  print(name,'Z max',max(v[2] for v in pts),'top Z max',max(v[2] for v in pts if abs(v[1]-40)<1e-6))
for f in ['mesh/tri/Bchamfer-side.solid.5','tri/Bchamfer-side.solid.5','tri/setF1aside.solid.6','tri/F1achamfer.solid.6','tri/F1echamfer.solid.6','tri/R1achamfer.solid.6','tri/R1echamfer.solid.6']:truth(f)
for f in ['tri/R1ashell','tri/R1eshell','tri/R2ashell','tri/R2eshell','mesh/tri/Bshell','tri/F1ashell']:
 U=read(f);v=[a for _,t in U for a in t];k=2 if 'R2' in f else 1
 print(f,'rim',(min(math.hypot(x,z) for x,y,z in v if abs(y-40*k)<1e-5) if 'R'in f else 'flat'),'flux',[sum(normal(t)[j] for _,t in U)/2 for j in range(3)])
 if 'R' in f:
  for y in [8,20,32,38,39.5]:
   x=(8+.175*y)*k;o=[x,y*k,0];d=unit([-1,.175,0])
   print(y,'axis',hits(U,[0,y*k,0],[1,0,0]),'normal',hits(U,o,d))
