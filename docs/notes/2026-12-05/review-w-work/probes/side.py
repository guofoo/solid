from parts import *
def segment(r,x): # area of portion beyond x (signed distance to centre)
 if x<=-r:return pi*r*r
 if x>=r:return 0.
 return r*r*acos(x/r)-x*sqrt((r-x)*(r+x))
def circle_sk(i,r,at=(0,0),plane='xy',pos=(0,0,0)):
 return item(i,pos=pos,sketch=dict(plane=plane,next_ids=[2,2,1],points=[dict(id=1,at=at)],curves=[dict(id=1,number=1,type='circle',center=1,radius=r)],constraints=[],outlines=[dict(id=1,curves=[1])]))
def poly_sk(i,points,plane='xy',pos=(0,0,0)):
 n=len(points)
 return item(i,pos=pos,sketch=dict(plane=plane,next_ids=[n+1,n+1,1],points=[dict(id=j+1,at=p) for j,p in enumerate(points)],curves=[dict(id=j+1,number=j+1,type='line',a=j+1,b=1+(j+1)%n) for j in range(n)],constraints=[],outlines=[dict(id=1,curves=list(range(1,n+1)))]))
def extr(i,src,h,draft=0):return item(i,extrude=dict(sketch=src,height=h,both=False,draft=draft))
def revolve(i,src,angle):return item(i,revolve=dict(sketch=src,angle=angle))
def fr(R,r,h):return pi*h*(R*R+R*r+r*r)/3
# A coaxial drill passes through the apex region. Material remains below r(y)=2.
save('cone-bore',[cone(1,9,0,18),cyl(2,2,40),comb(3,1,2)],fr(9,2,14)-pi*4*14,'frustum 9→2 over 14 minus 14π2²')
save('ball-bore',[ball(1,12),cyl(2,4,40),comb(3,1,2)],4*pi/3*(144-16)**1.5,'napkin ring 4π(R²−r²)^(3/2)/3')
# revolve XY about Y. Coaxial tool of radius R removes inner half of tube in meridian.
for name,stock,tool,cut in [('torus-bore',[circle_sk(1,3,(12,0)),revolve(2,1,360)],3,4),
 ('primitive-torus-bore',[item(1,shape=dict(type='torus',radius=12,tube=3))],2,3)]:
 save(name,stock+[cyl(tool,12,20),comb(cut,tool-1,tool)],pi*pi*12*9+4*pi*27/3,'Pappus for remaining outer half disc, area πa²/2, centroid R+4a/(3π)')
save('conical-tool',[cyl(1,10,20),cone(2,7,1,30),comb(3,1,2)],2000*pi-fr(6,2,20),'outer cylinder minus frustum 6→2 over 20')
def crossblk(d):
 a,b=4.,3.
 if d==0: inter=eint(a,b)[2]
 elif d>=a+b: inter=0.
 else:
  lo,hi=max(-a,d-b),min(a,d+b)
  def f(t):
   z=(lo+hi)/2+(hi-lo)/2*sin(t)
   return 4*sqrt(max(0,a*a-z*z)*max(0,b*b-(z-d)**2))*(hi-lo)/2*cos(t)
  inter=simpson(f,-pi/2,pi/2,4096)
 return 48000-pi*(16*40+9*30)+inter
for name,d in [('cross-block',1.7),('cross-near-touch',6.99999),('cross-near-axis',.00001)]:
 save(name,[box(1,40,30,40),cyl(2,4,80,rot=(0,0,90)),cyl(3,3,80,pos=(0,0,d)),comb(4,1,2,3)],crossblk(d),'48000−π(16·40+9·30)+∫4√(16−z²)√(9−(z−d)²)dz')
for name,c in [('breakout',19.),('tangent',15.),('wall-near-inside',15.00001),('wall-near-outside',24.99999),('grazing',24.99)]:
 save(name,[box(1,40,20,30),cyl(2,5,60,pos=[c,0,0]),comb(3,1,2)],24000-20*segment(5,c-20),'24000−20·segment(5,c−20)')
def rounded_volume(x,y,z,r):
 a,b,c=x-2*r,y-2*r,z-2*r
 return a*b*c+2*r*(a*b+b*c+c*a)+pi*r*r*(a+b+c)+4*pi*r**3/3
save('shelled-fillet',[box(1,26,22,18),feature(2,'fillet',1,radius=3,edges=[]),feature(3,'shell',2,thickness=1,open=None)],rounded_volume(26,22,18,3)-rounded_volume(24,20,16,2),'outer and inner rounded boxes via slabs, 12 quarter cylinders and 8 spherical octants')
save('round-rim-fillet',[cyl(1,10,20),feature(2,'fillet',1,radius=2,edges=[[10,10,0]])],1800*pi+pi*(2*8**2+8*pi*2+16/3),'18π10² + ∫π(8+√(4−u²))² du over 0..2')
save('round-rim-chamfer',[cyl(1,10,20),feature(2,'chamfer',1,size=2,edges=[[10,10,0]])],1800*pi+fr(10,8,2),'cylinder height 18 plus frustum height 2')
r=2
rem=simpson(lambda t:2*r*r*cos(t)**2*(16+sqrt(max(0,16-(2+r*sin(t))**2))),-pi/2,pi/2)
save('fillet-with-bore',[box(1,40,20,30),feature(2,'fillet',1,radius=4,edges=[[0,10,15]]),cyl(3,r,80,pos=(0,0,13)),comb(4,2,3)],24000-40*16*(1-pi/4)-rem,'round top edge (r4), bore r2; integrate bore chords times stock height 16+√(16−(z−11)²)')
h,R,angle=6,5,7
save('draft-pocket',[box(1,30,30,20),circle_sk(2,R,pos=(0,0,10)),extr(3,2,-h,angle),comb(4,1,3)],18000-fr(R,R-h*tan(radians(angle)),h),'18000 minus circular drafted frustum')
save('quarter-thin',[poly_sk(1,[(0,0),(30,0),(30,.02),(0,.02)]),revolve(2,1,90)],pi*900*.02/4,'quarter disc πR²h/4')
for name,at in [('placed-zero',0),('placed-million',1000000)]:
 save(name,[box(1,40,20,30,pos=(at,0,0)),cyl(2,3,60,pos=(at+5,0,0)),comb(3,1,2)],24000-180*pi,'24000−π3²·20; translated together')
save('tiny',[box(1,.01,.01,.01)],1e-6,'0.01³')
save('hundred-metres',[box(1,100000,4,100000),cyl(2,.5,20),comb(3,1,2)],4e10-pi,'100000²·4−π0.5²·4')
save('two-roots',[box(1,10,12,11),cyl(2,3,10,pos=(25,0,0))],[1320,90*pi],'box and separate cylinder')
save('parted',[box(1,40,20,30),box(2,4,60,60),comb(3,1,2)],21600,'two 18·20·30 halves')
save('mirror-round',[cyl(1,7,18,pos=(20,0,0)),feature(2,'mirror',1,plane='yz',offset=0,keep=True)],2*pi*49*18,'two equal cylinders')
save('pattern-round',[cyl(1,6,15),feature(2,'pattern',1,type='linear',axis='x',whole_body=True,spacing=24,count=3)],3*pi*36*15,'three equal cylinders')
stock=box(1,30,200,30); seed=hole(2,1,10,(0,100,0),(0,1,0))
def pair(d):
 add=2*25*asin(d/10)+d*sqrt(25-d*d/4)
 perim=2*pi*5+4*5*asin(d/10)
 return 180000-200*(25*pi+add),2*(900-(25*pi+add))+4*30*200+perim*200
for d,name in [(3e-5,'3e-5'),(1e-5,'1e-5')]:
 v,a=pair(d)
 save('same-pattern-'+name,[stock,seed,feature(3,'pattern',2,whole_body=False,type='linear',axis='x',spacing=d,count=2)],v,'two overlapping discs exact union area, extruded 200',a)
 save('opposed-'+name,[stock,seed,hole(3,2,10,(d,-100,0),(0,-1,0))],v,'same discs drilled from opposite ends',a)
 save('boolean-'+name,[stock,cyl(2,5,240),cyl(3,5,240,pos=(d,0,0)),comb(4,1,2,3)],v,'same discs as two subtractive cylinder tools',a)
save('concentric',[stock,seed,hole(3,2,10.00002,(0,-100,0),(0,-1,0))],180000-200*pi*5.00001**2,'largest of two concentric bores')
save('step-near',[box(1,30,20,30),box(2,40,10,40,pos=(0,14.99999,0)),comb(3,1,2)],18000-.009,'900·(20−0.00001)')
for eps in [1e-3,1e-5,1e-7]:
 save('shallow-'+str(eps),[cone(1,20,20+eps,40)],fr(20,20+eps,40),'frustum nearly cylindrical')
store()
