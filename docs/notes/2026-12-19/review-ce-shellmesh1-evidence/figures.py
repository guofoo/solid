from math import *
fig={}
def block(name,size,t,closed):
 inner=[x-t*y for x,y in zip(size,closed)]
 V=prod(size)-prod(inner)
 A=sum(2*prod(size)/x+(2*n-2)*prod(inner)/z for x,n,z in zip(size,closed,inner)) if min(inner)>0 else 0
 fig[name]=(V,A) if min(inner)>0 and V>0 else ('refuse','-')
for n,c in [('plate',[0,1,0]),('tube',[2,0,2]),('corner',[1,1,1]),('rotated',[1,1,1]),('bands2',[1,1,2]),('all',[0,0,0])]:
 block(n,[40,20,30],2,c)
for t in [9.999999,10,10.000001,0.000001]:block('wall'+('%f'%t).rstrip('0').rstrip('.'),[40,20,30],t,[0,2,2])
for n in ['duplicate','bands3']:fig[n]=('refuse','-')
for n in [1,2,3]:
 for name in ['revolve','cylinder','curveLoft']:fig[name+str(n)]=(pi*(2000-64*(16+n*2)),0) if n<3 else ('refuse','-')
 block('spline'+str(n),[20,128,20],2,[2-int(n==3),int(n==1),2])
 for name,f in [('oneFillet',1),('round',4)]:
  outer=40*30-f*(1-pi/4)*16
  inside=36*26-f*(1-pi/4)*4
  if n==3:inside+=2*(22 if f==4 else 26)
  fig[name+str(n)]=(20*outer-(18 if n==1 else 20)*inside,0)
 for sag in [1e-7,1e-5,0.001,0.01]:
  r=(400+sag*sag)/(2*sag)
  def seg(R,x):
   q=asin(x/R)
   return R*R*q**3*(2/3-2*q*q/15+4*q**4/315)
  def half(x):
   return x*(16+sag-x*x/((r-2)+sqrt((r-2)**2-x*x)))+seg(r-2,x)/2
  fig['arc'+('%0.7f'%sag).rstrip('0')+'_'+str(n)]=(10*(800+seg(r,20))-(8 if n==1 else 10)*(half(18)+half(20 if n==3 else 18)),0)
 if n==3:continue
 for name,outer,inner,P,p in [('L',2000,1536,240,224),('U',800,456,180,164),('hole',1100,740,180,180),('neck',820,512,176,128)]:
  height=6+2*n
  fig[name+str(n)]=(10*outer-height*inner,10*P+height*p+2*outer-(2*n-2)*inner)
for deg in [0,1e-13,1e-12,1e-11,1e-9,1e-6,1e-3]:
 a=radians(deg);s=tan(a);q=1/cos(a)
 fig['skew'+('%0.13f'%deg).rstrip('0').rstrip('.')]=(10*(20*(40+10*s)-16*(40+10*s-2-2*q)),0)
 fig['tilt'+('%0.13f'%deg).rstrip('0').rstrip('.')]=(24000-36*26*20,0)
for name in ['sides','curves']:
 def read(who):
  return {tuple(r[:2]):r[2:] for r in [l.rstrip('\n').split('\t') for l in open(who+'.'+name)] if not r[0].startswith('large')}
 a,b=read('main'),read('head')
 if name=='curves':
  for who,table in [('main',a),('head',b)]:
   for line in open(who+'.spline'):
    r=line.rstrip('\n').split('\t'); table[tuple(r[:2])]=r[2:]
 print('case\troute\thandV\thandA (0 unchecked)\tmain route,V,A,triangles,open edges\thead route,V,A,triangles,open edges')
 for key in b:
  print(*key,*fig.get(key[0],['?','?']),*(a[key]+['']*5)[:5],*(b[key]+['']*5)[:5],sep='\t')
