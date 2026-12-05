from side import *
from gate_truth_util import lens
from copy import deepcopy
def arcsk(i,pts,defs,loop=False,plane='xy'):
 cs=[dict(id=j+1,number=j+1,**v) for j,v in enumerate(defs)]
 return item(i,sketch=dict(plane=plane,next_ids=[len(pts)+1,len(cs)+1,1],points=[dict(id=j+1,at=p) for j,p in enumerate(pts)],curves=cs,constraints=[],outlines=[dict(id=1,curves=list(range(1,len(cs)+1)))] if loop else []))
def arc(c,a,b,cw=False):return dict(type='arc',center=c,start=a,end=b,clockwise=cw)
def L(a,b):return dict(type='line',a=a,b=b)
def holed(items,i,p,n,d):return items+[hole(i,i-1,d,p,n)]
# Alternate exact geometry routes for round faces.
save('frustum-bore',[cone(1,9,1,18),cyl(2,2.5,40),comb(3,1,2)],fr(9,2.5,18*(9-2.5)/8)-pi*2.5**2*18*(9-2.5)/8,'outer truncated cone up to y where radius=2.5, less the bore')
sphere=[arcsk(1,[(0,0),(0,-12),(0,12)],[arc(1,2,3),L(3,2)],True),revolve(2,1,360)]
save('sphere-revolved-bore',sphere+[cyl(3,4,40),comb(4,2,3)],4*pi/3*128**1.5,'napkin ring, meridional semicircle revolved')
ring=[arcsk(1,[(12,0),(12,-3),(12,3)],[arc(1,2,3),arc(1,3,2)],True),revolve(2,1,360)]
save('torus-revolved-arcs',ring,2*pi*pi*12*9,'2π²Rr²; circle in two semicircles')
save('torus-arcs-bore',ring+[cyl(3,12,25),comb(4,2,3)],pi*pi*12*9+4*pi*27/3,'outer half of meridional disc rotated')
save('quarter-1mm',[poly_sk(1,[(0,0),(30,0),(30,1),(0,1)]),revolve(2,1,90)],pi*900/4,'quarter disc thickness 1')
save('fillet-axial-bore',[box(1,40,20,30),feature(2,'fillet',1,radius=4,edges=[[0,10,15]]),cyl(3,2.4,80,pos=(0,7.4,12.5),rot=(0,0,90)),comb(4,2,3)],24000-40*(16*(1-pi/4)+lens(4,2.4,hypot(1.4,1.5))),'40×[rounded section minus overlap of bore and corner arc discs]')
pillow=json.loads(Path('tools/gate/parts/pillow.solid').read_text())
base=50*(160*12+60*33+pi*900/2-pi*17.5**2)+2*9*(1-pi/4)*50
save('rib',pillow['items'][:5],base+(200-9*(1-pi/4))*8,'pillow profile and two concave fillets, plus 8(200−9(1−π/4))',version=pillow['version'])
save('all-corner',[box(1,26,22,18),feature(2,'fillet',1,radius=3,edges=[])],rounded_volume(26,22,18,3),'Steiner parallel body of a rectangular core, includes eight spherical octants')
# A quarter circle path of radius 20, disc normal to tangent at start.
sweep=[arcsk(1,[(0,20),(0,0),(20,20)],[arc(1,2,3)]),circle_sk(2,4,plane='yz'),item(3,sweep=dict(profile=2,path=1))]
V=pi*16*10*pi
save('arc-sweep',sweep,V,'4²π × quarter circumference of R20')
def removed(t):
 z=sin(t);w=cos(t)
 return simpson(lambda u:sqrt((20+sqrt(16-z*z))**2-(20-w*u)**2)*w*w,-1,1,64)
hcut=simpson(removed,-pi/2,pi/2,256)
save('arc-sweep-hole',holed(sweep,4,[0,0,0],[-1,0,0],2),V-hcut,'swept tube minus integral of its x chord over radius-1 drill disc on start cap')
a,R,H=6,4,20
loft=[circle_sk(1,R),poly_sk(2,[(-a,-a),(a,-a),(a,a),(-a,a)],pos=(0,0,H)),item(3,loft=dict(sections=[1,2]))]
mv=H*((pi*R*R+4*a*a)/3+16*sqrt(2)*a*R/(6*pi))
save('circle-square-loft',loft,mv,'equal-perimeter correspondence, mixed section area integrated over height')
save('circle-square-loft-hole',holed(loft,4,[0,0,20],[0,0,1],2),mv-20*pi,'loft minus cylinder h20 r1')
# First drilled from each end, the bores overlap only after the second one reaches the middle.
for label,d,dr in [('opposed-blind',.00001,0),('concentric-blind',0,.00001)]:
 a,b=5,5+dr
 ov=lens(a,b,d) if d else pi*min(a,b)**2
 bs=[stock,hole(2,1,2*a,[0,100,0],[0,1,0],110),hole(3,2,2*b,[d,-100,0],[0,-1,0],110)]
 save(label,bs,180000-110*pi*(a*a+b*b)+20*ov,'two 110-deep blind bores, 20 overlap')
save('concentric-tools',[stock,cyl(2,5,240),cyl(3,5.00001,240),comb(4,1,2,3)],180000-200*pi*5.00001**2,'two coaxial subtractive cylinders')
# Singular saddle of equal cylinders, two radii and an offset from their common plane.
for d in [0,1e-5,.0001,.001,.01,.1,1.]:
 r=4;lo=d-r;hi=r
 def f(t):
  z=(hi+lo)/2+(hi-lo)/2*sin(t)
  return 4*sqrt(max(0,r*r-z*z)*max(0,r*r-(z-d)**2))*(hi-lo)/2*cos(t)
 v=48000-pi*r*r*(40+30)+simpson(f,-pi/2,pi/2,8192)
 save('saddle-'+str(d),[box(1,40,30,40),cyl(2,r,80,rot=(0,0,90)),cyl(3,r,80,pos=(0,0,d)),comb(4,1,2,3)],v,'equal crossed cylinders, intersection via chord product over common z range')
# The explicit 2e-4 threshold is local to Hole: ordinary disjoint/touching transformations.
for d in [1e-3,1e-4,-1e-5,1e-6,.01,.1]:
 save('near-cross-'+str(d),[box(1,40,30,40),cyl(2,4,80,rot=(0,0,90)),cyl(3,3,80,pos=(0,0,d)),comb(4,1,2,3)],crossblk(d),'two unequal crossed bores, shifted centers; direct chord integral')
store()
