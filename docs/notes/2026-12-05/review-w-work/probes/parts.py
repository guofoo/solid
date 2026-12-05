from pathlib import Path
from math import *
import json
out=Path(__file__).resolve().parents[1]
parts=out/'parts'
rows={}
def item(i,name=None,pos=(0,0,0),rot=(0,0,0),**kw):
 return dict(id=i,name=name or 'Feature '+str(i),position=pos,rotation=rot,color=[204,176,136],visible=True,**kw)
def box(i,x,y,z,**kw):return item(i,shape=dict(type='box',width=x,height=y,depth=z),**kw)
def cyl(i,r,h,**kw):return item(i,shape=dict(type='cylinder',radius=r,height=h),**kw)
def ball(i,r,**kw):return item(i,shape=dict(type='sphere',radius=r),**kw)
def cone(i,r,t,h,**kw):return item(i,shape=dict(type='cone',radius=r,top_radius=t,height=h),**kw)
def comb(i,*ids,mode='cut'):return item(i,combine=dict(mode=mode,inputs=ids))
def hole(i,src,d,p,n,depth=None):return item(i,hole=dict(source=src,diameter=d,depth=depth,at=dict(point=p,normal=n)),suppressed=False)
def feature(i,k,src,**kw):return item(i,**{k:dict(source=src,**kw)},suppressed=False)
def save(name,items,v,formula,area=None,version=26):
 (parts/(name+'.solid')).write_text(json.dumps(dict(format='solid-document',version=version,units='mm',next_id=max(i['id'] for i in items)+1,items=items),indent=2))
 rows[name]=dict(vol=v,formula=formula,area=area)
def eint(R,r):
 # Legendre's hypergeometric power series in m, integrating sin^(2n).
 m=(r/R)**2;w=1.;K=[1];E=[1]
 for n in range(1,70):
  w*=((2*n-1)/(2*n))**2*m;K.append(w);E.append(-w/(2*n-1))
 K=pi/2*fsum(K);E=pi/2*fsum(E)
 return K,E,8*R/3*((R*R+r*r)*E-(R*R-r*r)*K)
def simpson(f,a,b,n=4096):
 h=(b-a)/n
 return h/3*fsum((1 if i in (0,n) else 4 if i%2 else 2)*f(a+i*h) for i in range(n+1))
def chord(R,r,d=0):
 return simpson(lambda t:4*r*r*cos(t)**2*sqrt(max(0,R*R-(d+r*sin(t))**2)),-pi/2,pi/2,8192)
def store(): (out/'truth.json').write_text(json.dumps(rows,indent=2))
K,E,overlap=eint(10,2)
assert abs(overlap-chord(10,2))<1e-10
save('replay-box',[box(1,10,20,30)],6000,'10·20·30',2200)
save('replay-ball',[ball(1,10)],4000*pi/3,'4π10³/3',400*pi)
save('replay-cone',[cone(1,6,2,15)],260*pi,'πh(R²+Rr+r²)/3')
roundbox=[box(1,40,20,30),feature(2,'fillet',1,radius=2,edges=[[0,10,15]])]
save('replay-fillet',roundbox,24000-160+40*pi,'24000−40(4−π)')
save('replay-cross',[cyl(1,10,40),cyl(2,2,40,pos=[0,-10,0],rot=[90,0,0]),comb(3,1,2)],4000*pi-overlap,'4000π−8R[(R²+r²)E−(R²−r²)K]/3')
print('K E intersection by elliptic and slicing',K,E,overlap,chord(10,2))
if __name__=="__main__":store()
