import math,json,collections,pathlib
p=pathlib.Path(__file__).parent
def read(s):
 return [(int(l.split(' ')[0]),json.loads(l.split(' ',1)[1])) for l in open(p/(s+'.solid.5'))]
def sub(a,b):return [x-y for x,y in zip(a,b)]
def cross(a,b):return [a[j]*b[k]-a[k]*b[j] for j,k in [(1,2),(2,0),(0,1)]]
def dot(a,b):return sum(x*y for x,y in zip(a,b))
def normal(t):return cross(sub(t[1],t[0]),sub(t[2],t[0]))
def unit(n):return [x/math.hypot(*n) for x in n]
def hits(ts,o,d):
 out=[]
 for fid,t in ts:
  n=normal(t);den=dot(n,d)
  if abs(den)<1e-14:continue
  s=dot(sub(t[0],o),n)/den
  a=[x+s*y for x,y in zip(o,d)]
  if all(dot(n,cross(sub(v,u),sub(a,u)))>=-1e-9*math.hypot(*n) for u,v in zip(t,t[1:]+t[:1])):out.append(round(s,7))
 return sorted(set(out))
def report(name):
 ts=read(name)
 print(name,len(ts),'signed',sum(dot(t[0],normal(t))/6 for _,t in ts))
 if name.startswith('mesh'):
  groups=collections.defaultdict(list)
  for f,t in ts:
   n=normal(t)
   if math.hypot(*n)<1e-10:continue
   u=unit(n);groups[tuple(round(x,4) for x in u+[dot(u,t[0])])].extend(t)
  for k,v in sorted(groups.items(),key=lambda q:-len(q[1]))[:32]:
   print(k,len(v)//3,[(round(min(r),3),round(max(r),3)) for r in zip(*v)])
 for y in [4,8,12,16,20,24,28,32,36,38,39.9]:
  for j,s in [(0,.175),(2,.0875)]:
   if j==2 and 'R' in name:continue
   o=[0,y,0];o[j]=(8 if j==0 else 4)+s*y
   d=[0,s,0];d[j]=-1
   print('wall',y,j,hits(ts,o,unit(d)))
 for x in [-4,0,4]:print('floor',x,hits(ts,[x,0,0],[0,1,0]))
if __name__=='__main__':
 for name in ['mesh/tri/Bshell','tri/F1ashell','tri/R1ashell','tri/F1eshell','tri/R1eshell']:report(name)
