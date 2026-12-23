from analyze import *
import ast
result=[]
for name in ['base','E','T','D','linksskip','linkslegacy']:
 for id,w,s,h in [('named',1,4,12),('C-mini-L0.5-a45-b45-h3-s2',.25,2,3)]:
  top=[];cap=[0.,0.];bevel=0.;corners=[False,False];stations=[set(),set()];n=0
  for line in open(p/(('fullT' if name=='T' else name)+'.out')):
   if not line.startswith('TRI\t'+id+'\t'):continue
   pts=ast.literal_eval(line.split('\t')[2])
   def area(t):
    a,b,c=t
    u,v=[[x-y for x,y in zip(d,a)] for d in [b,c]]
    return math.sqrt(sum((u[i]*v[i-1]-u[i-1]*v[i])**2 for i in range(3)))/2
   for j,sign in enumerate([-1,1]):
    if all(abs(x-sign*w)<1e-5 for x,y,z in pts):cap[j]+=area(pts)
    for x,y,z in pts:
     if abs(x-sign*w)<1e-5 and abs(y)<1e-5 and abs(z-h)<1e-5:corners[j]=True
     if abs(x-sign*(w+y))<1e-5 and abs(z-h)<1e-5:stations[j].add(round(y,5))
   if all(abs(z-y-h+s)<1e-5 for x,y,z in pts):
    bevel+=area(pts);n+=1
    top.extend(x for x,y,z in pts if abs(z-h)<1e-5)
  row=dict(trial=name,id=id,expectedLeft=-w-s,expectedRight=w+s,left=min(top,default=None),right=max(top,default=None),leftOldCorner=corners[0],rightOldCorner=corners[1],extraLeftCap=cap[0],extraRightCap=cap[1],bevelSeen=bevel,idealBevel=(2*w+s)*s*math.sqrt(2),bevelTriangles=n,firstTopOnLeft=min(stations[0],default=None),firstTopOnRight=min(stations[1],default=None))
  result.append(row)
write('ends',result)
