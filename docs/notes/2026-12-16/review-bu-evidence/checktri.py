from pathlib import Path
import os,json,math,collections
for f in Path(os.environ['REVIEW']).glob('parts/*.tri'):
 tris=[json.loads(l) for l in open(f)]
 print(f.name,len(tris))
 for digits in [12,10,8,7]:
  rings=[[tuple(round(x,digits) for x in v) for v in t] for t in tris]
  pts=set(v for t in rings for v in t)
  for split in [False,True]:
   edges=collections.Counter()
   for t in rings:
    for a,b in zip(t,t[1:]+t[:1]):
     if a==b:continue
     path=[a,b]
     if split:
      for q in pts:
       if q in path:continue
       u=[y-x for x,y in zip(a,b)];w=[y-x for x,y in zip(a,q)]
       along=sum(i*j for i,j in zip(u,w))/sum(i*i for i in u)
       if 0<along<1 and math.dist(q,[x+along*i for x,i in zip(a,u)])<2*10**-digits:path.append(q)
      path.sort(key=lambda q:math.dist(a,q))
     edges.update(zip(path,path[1:]))
   bad=[e for e in edges if edges[e]!=edges[e[::-1]]]
   print(digits,split,len(pts),len(bad),max(edges.values()),bad[:1])
