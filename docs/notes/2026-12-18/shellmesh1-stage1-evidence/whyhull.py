from replay import *
for n,d in cases():
 if n not in ['flat_2K800000T0.055','flat_3K999999T0.05']:continue
 m=d['false'];save('try.in',m['stock'],m['tool'][:1])
 x=next(graph('try.in',['prefix']))[1];pts=m['tool'][0][1]
 print(n,len(x[0]),len(x[1]))
 for j,(a,b,c) in enumerate(tri(x)):
  norm=cross(sub(b,a),sub(c,a));L=math.hypot(*norm)
  dist=max([dot(norm,sub(p,a))/L for p in pts] or [0]) if L else -1
  if dist>1e-8 or dist<0:print(j,dist,a,b,c)
